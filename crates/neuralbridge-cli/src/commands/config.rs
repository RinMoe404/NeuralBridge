use std::collections::BTreeMap;

use neuralbridge_core::Result;
use neuralbridge_core::config::{ManualGameEntry, NeuralBridgeConfig};
use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::i18n::resolve_locale;
use neuralbridge_core::util::parse_bool;
use serde_json::{Value, json};

use crate::context::CliContext;
use crate::output::CommandOutput;

const KEYS: &[&str] = &[
    "language",
    "logLevel",
    "color",
    "extraGameRoots",
    "manualGames",
    "sourceOverrides",
    "allowGameModification",
    "allowLocalFixtureDeployment",
    "preferredGameId",
];

pub fn get(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let key = matches.require_positional(0)?;
    let value = read_value(&ctx.config, key)?;
    let human = format!("{}: {}", key, display_value(ctx, &value));
    Ok(CommandOutput::new(
        json!({"key": key, "value": value}),
        human,
    ))
}

pub fn set(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let key = matches.require_positional(0)?;
    let raw_value = matches.require_positional(1)?;
    let mut config = ctx.config.clone();
    write_value(&mut config, key, raw_value)?;
    config.validate()?;
    ctx.config_store.save(&config)?;
    let value = read_value(&config, key)?;
    let human = ctx.localizer.t_args(
        "config.set.done",
        &[key, display_value(ctx, &value).as_str()],
    );
    Ok(CommandOutput::new(
        json!({"key": key, "value": value}),
        human,
    ))
}

pub fn list(ctx: &CliContext) -> Result<CommandOutput> {
    let value = serde_json::to_value(&ctx.config)
        .map_err(|e| NbError::json("serialize configuration", e))?;
    let t = &ctx.localizer;
    let mut lines = vec![
        format!(
            "{}: {}",
            t.t("config.file"),
            ctx.paths.config_file().display()
        ),
        format!("{}: {}", t.t("config.resolvedLanguage"), t.locale()),
    ];
    for (key, label_key) in [
        ("language", "config.language"),
        ("logLevel", "config.logLevel"),
        ("color", "config.color"),
        ("extraGameRoots", "config.extraGameRoots"),
        ("manualGames", "config.extraGameRoots"),
        ("sourceOverrides", "config.sourceOverrides"),
        ("allowGameModification", "config.allowGameModification"),
        (
            "allowLocalFixtureDeployment",
            "config.allowLocalFixtureDeployment",
        ),
        ("preferredGameId", "config.preferredGameId"),
    ] {
        let item = read_value(&ctx.config, key)?;
        lines.push(format!(
            "  {} ({}): {}",
            t.t(label_key),
            key,
            display_value(ctx, &item)
        ));
    }
    let data = json!({
        "config": value,
        "configFile": ctx.paths.config_file().display().to_string(),
        "resolvedLanguage": t.locale(),
    });
    Ok(CommandOutput::new(data, lines.join("\n")))
}

fn ensure_key(key: &str) -> Result<()> {
    if KEYS.iter().any(|known| known.eq_ignore_ascii_case(key)) {
        return Ok(());
    }
    Err(NbError::new(
        codes::USAGE_INVALID_OPTION,
        format!("unknown configuration key: {key}"),
    )
    .with_detail("option", "key")
    .with_detail("value", key))
}

fn read_value(config: &NeuralBridgeConfig, key: &str) -> Result<Value> {
    ensure_key(key)?;
    let value = match key {
        "language" => json!(config.language),
        "logLevel" => json!(config.log_level),
        "color" => match config.color {
            Some(value) => json!(value),
            None => Value::Null,
        },
        "extraGameRoots" => json!(config.extra_game_roots),
        "manualGames" => json!(config.manual_games),
        "sourceOverrides" => json!(config.source_overrides),
        "allowGameModification" => json!(config.allow_game_modification),
        "allowLocalFixtureDeployment" => json!(config.allow_local_fixture_deployment),
        "preferredGameId" => match &config.preferred_game_id {
            Some(value) => json!(value),
            None => Value::Null,
        },
        _ => unreachable!(),
    };
    Ok(value)
}

fn write_value(config: &mut NeuralBridgeConfig, key: &str, raw: &str) -> Result<()> {
    ensure_key(key)?;
    match key {
        "language" => {
            let value = raw.trim();
            if !value.eq_ignore_ascii_case("auto") && resolve_locale(value).is_none() {
                return Err(NbError::invalid_option("language", value));
            }
            config.language = value.to_string();
        }
        "logLevel" => {
            let value = raw.trim().to_ascii_lowercase();
            config.log_level = value;
        }
        "color" => {
            config.color = if raw.trim().eq_ignore_ascii_case("auto") {
                None
            } else {
                Some(parse_bool(raw)?)
            };
        }
        "extraGameRoots" => {
            config.extra_game_roots = parse_string_list(raw)?;
        }
        "manualGames" => {
            let entries: Vec<ManualGameEntry> =
                serde_json::from_str(raw).map_err(|e| NbError::json("parse manualGames", e))?;
            config.manual_games = entries;
        }
        "sourceOverrides" => {
            let overrides: BTreeMap<String, String> =
                serde_json::from_str(raw).map_err(|e| NbError::json("parse sourceOverrides", e))?;
            config.source_overrides = overrides;
        }
        "allowGameModification" => config.allow_game_modification = parse_bool(raw)?,
        "allowLocalFixtureDeployment" => config.allow_local_fixture_deployment = parse_bool(raw)?,
        "preferredGameId" => {
            let value = raw.trim();
            config.preferred_game_id = (!value.is_empty()).then(|| value.to_string());
        }
        _ => unreachable!(),
    }
    Ok(())
}

fn parse_string_list(raw: &str) -> Result<Vec<String>> {
    let trimmed = raw.trim();
    if trimmed.starts_with('[') {
        return serde_json::from_str(trimmed).map_err(|e| NbError::json("parse string list", e));
    }
    Ok(trimmed
        .split(';')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
        .collect())
}

fn display_value(ctx: &CliContext, value: &Value) -> String {
    let t = &ctx.localizer;
    match value {
        Value::Null => t.t("out.none"),
        Value::Bool(value) => {
            if *value {
                t.t("out.yes")
            } else {
                t.t("out.no")
            }
        }
        Value::String(value) => value.clone(),
        Value::Number(value) => value.to_string(),
        Value::Array(items) => {
            if items.is_empty() {
                t.t("out.none")
            } else {
                items
                    .iter()
                    .map(|item| display_value(ctx, item))
                    .collect::<Vec<_>>()
                    .join(", ")
            }
        }
        Value::Object(_) => serde_json::to_string(value).unwrap_or_default(),
    }
}
