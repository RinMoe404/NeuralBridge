use std::path::Path;

use chrono::{DateTime, Utc};
use neuralbridge_core::Result;
use neuralbridge_core::config::{ManualGameEntry, NeuralBridgeConfig};
use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::games::{
    self, GameInfo, GamePlatform, GameScanner, ManualGameTarget, ScanOptions,
};
use neuralbridge_core::util::path_guard::resolve_real_path;
use serde_json::json;

use crate::context::CliContext;
use crate::output::CommandOutput;

fn parse_platforms(matches: &crate::args::Matches) -> Result<Vec<GamePlatform>> {
    let Some(value) = matches.option("platform") else {
        return Ok(Vec::new());
    };
    if value.eq_ignore_ascii_case("all") {
        return Ok(Vec::new());
    }
    let mut platforms = Vec::new();
    for part in value.split(',') {
        let platform = GamePlatform::parse(part).ok_or_else(|| {
            NbError::new(
                codes::USAGE_INVALID_OPTION,
                format!("unknown platform: {part}"),
            )
            .with_detail("option", "platform")
            .with_detail("value", part.trim())
        })?;
        platforms.push(platform);
    }
    Ok(platforms)
}

fn scan_options(config: &NeuralBridgeConfig, platforms: Vec<GamePlatform>) -> ScanOptions {
    let mut manual_games = Vec::new();
    for entry in &config.manual_games {
        manual_games.push(ManualGameTarget {
            path: std::path::PathBuf::from(&entry.path),
            name: entry.name.clone(),
        });
    }
    for root in &config.extra_game_roots {
        manual_games.push(ManualGameTarget {
            path: std::path::PathBuf::from(root),
            name: None,
        });
    }
    ScanOptions {
        platforms,
        manual_games,
        max_depth: 4,
    }
}

pub async fn scan(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let platforms = parse_platforms(matches)?;
    let options = scan_options(&ctx.config, platforms);
    let index = GameScanner::scan_and_save(&options, &ctx.paths).await?;
    let human = render_index(ctx, &index);
    let data =
        serde_json::to_value(&index).map_err(|e| NbError::json("serialize game index", e))?;
    Ok(CommandOutput::new(data, human).with_warnings(index.warnings.clone()))
}

pub fn list(ctx: &CliContext) -> Result<CommandOutput> {
    let index = games::load_index(&ctx.paths)?;
    match index {
        Some(index) => {
            let human = render_index(ctx, &index);
            let data = serde_json::to_value(&index)
                .map_err(|e| NbError::json("serialize game index", e))?;
            Ok(CommandOutput::new(data, human).with_warnings(index.warnings.clone()))
        }
        None => Ok(CommandOutput::new(
            json!({"scannedAt": null, "games": []}),
            ctx.localizer.t("games.none"),
        )),
    }
}

pub fn show(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let index = games::load_index(&ctx.paths)?.ok_or_else(|| {
        NbError::missing_argument("game index (run 'neuralbridge games scan' first)")
    })?;
    let game = index.get_or_err(id)?;
    let human = render_game(ctx, game);
    let data = serde_json::to_value(game).map_err(|e| NbError::json("serialize game", e))?;
    Ok(CommandOutput::new(data, human).with_warnings(game.warnings.clone()))
}

pub async fn add(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let path = matches.require_positional(0)?;
    let name = matches.option("name").map(str::to_string);
    let real = resolve_real_path(Path::new(path))?;
    if !real.is_dir() {
        return Err(NbError::new(
            codes::GAME_NOT_FOUND,
            format!("not a directory: {}", real.display()),
        ));
    }

    let already = ctx.config.manual_games.iter().any(|entry| {
        resolve_real_path(Path::new(&entry.path))
            .map(|existing| existing == real)
            .unwrap_or(false)
    });
    if already {
        return Ok(CommandOutput::new(
            json!({"added": false, "path": real.display().to_string()}),
            ctx.localizer.t1("games.add.exists", real.display()),
        ));
    }

    let mut config = ctx.config.clone();
    config.manual_games.push(ManualGameEntry {
        path: real.display().to_string(),
        name,
    });
    ctx.config_store.save(&config)?;
    let index = GameScanner::scan_and_save(&scan_options(&config, Vec::new()), &ctx.paths).await?;
    let game = index
        .games
        .iter()
        .find(|game| {
            resolve_real_path(&game.install_dir)
                .map(|existing| existing == real)
                .unwrap_or(false)
        })
        .cloned();

    let human = match &game {
        Some(game) => ctx
            .localizer
            .t1("games.add.added", format!("{} ({})", game.name, game.id)),
        None => ctx.localizer.t1("games.add.added", real.display()),
    };
    let data = json!({
        "added": true,
        "path": real.display().to_string(),
        "game": game,
    });
    Ok(CommandOutput::new(data, human))
}

fn render_index(ctx: &CliContext, index: &games::GameIndex) -> String {
    if index.games.is_empty() {
        return ctx.localizer.t("games.none").to_string();
    }
    let t = &ctx.localizer;
    let mut lines = vec![
        t.t1("games.scan.found", index.games.len()),
        format!(
            "{}: {}",
            t.t("out.detectedAt"),
            t.format_datetime(index.scanned_at)
        ),
        String::new(),
    ];
    for game in &index.games {
        let apis = api_list(ctx, game);
        let protection = if let Some(anticheat) = &game.anticheat {
            t.t1("games.protection.detected", &anticheat.name)
        } else {
            t.t("games.protection.none")
        };
        lines.push(format!(
            "{}  [{}]  {}  ({})  {}",
            game.name,
            game.id,
            game.platform.as_str(),
            apis,
            protection
        ));
    }
    lines.join("\n")
}

fn kind_display(kind: games::EngineKind, ctx: &CliContext) -> String {
    ctx.localizer.t(kind.i18n_key())
}

fn api_list(ctx: &CliContext, game: &GameInfo) -> String {
    game.render_apis
        .iter()
        .map(|api| ctx.localizer.t(api.i18n_key()).to_string())
        .collect::<Vec<_>>()
        .join(", ")
}

fn render_game(ctx: &CliContext, game: &GameInfo) -> String {
    let t = &ctx.localizer;
    let mut lines = vec![
        t.t_args("games.show.title", &[game.name.as_str(), game.id.as_str()]),
        format!("{}: {}", t.t("out.platform"), game.platform.as_str()),
        format!("{}: {}", t.t("games.target"), game.display_path()),
        format!("{}: {}", t.t("out.engine"), kind_display(game.engine, ctx)),
        format!("{}: {}", t.t("out.kind"), t.t(game.kind.i18n_key())),
        format!("{}: {}", t.t("out.apis"), api_list(ctx, game)),
    ];
    if let Some(exe) = &game.executable {
        lines.push(format!("{}: {}", t.t("games.executable"), exe.display()));
    }
    if let Some(size) = game.size_on_disk {
        lines.push(format!(
            "{}: {}",
            t.t("games.sizeOnDisk"),
            t.format_bytes(size)
        ));
    }
    if let Some(updated) = game.last_updated {
        lines.push(format!(
            "{}: {}",
            t.t("games.lastUpdated"),
            format_optional_date(t, updated)
        ));
    }
    if let Some(anticheat) = &game.anticheat {
        lines.push(format!(
            "{}: {}",
            t.t("games.protection"),
            t.t1("games.protection.detected", &anticheat.name)
        ));
        lines.push(format!("  {}", t.t("games.anticheat.blocked")));
    } else {
        lines.push(format!(
            "{}: {}",
            t.t("games.protection"),
            t.t("games.protection.none")
        ));
    }
    if !game.dlss_files.is_empty() {
        lines.push(format!("{}:", t.t("games.dlssFiles")));
        for file in &game.dlss_files {
            lines.push(format!("  - {file}"));
        }
    }
    lines.join("\n")
}

fn format_optional_date(t: &neuralbridge_core::i18n::Localizer, value: DateTime<Utc>) -> String {
    t.format_datetime(value)
}
