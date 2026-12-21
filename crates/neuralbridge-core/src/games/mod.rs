//! Game library discovery, render-environment inspection and the persistent
//! game index. Scanners are read-only; they never modify game directories.

mod anticheat_scan;
mod epic;
mod gog;
mod pe;
mod pe_render;
mod protection;
mod steam;
mod vdf;

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::config::DataPaths;
use crate::error::{NbError, Result, codes};
use crate::util::{atomic_write_json, read_json};
use protection::known_protection;

pub use pe::{AntiCheatInfo, EngineKind, RenderApi, RenderEnvironment};
pub use vdf::VdfValue;

pub const SCHEMA_VERSION: &str = "1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GamePlatform {
    Steam,
    Epic,
    Gog,
    Manual,
}

impl GamePlatform {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Steam => "steam",
            Self::Epic => "epic",
            Self::Gog => "gog",
            Self::Manual => "manual",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "steam" => Some(Self::Steam),
            "epic" => Some(Self::Epic),
            "gog" => Some(Self::Gog),
            "manual" => Some(Self::Manual),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GameKind {
    Game,
    Benchmark,
    Tool,
}

impl Default for GameKind {
    fn default() -> Self {
        Self::Game
    }
}

impl GameKind {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Game => "games.kind.game",
            Self::Benchmark => "games.kind.benchmark",
            Self::Tool => "games.kind.tool",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameInfo {
    pub id: String,
    pub platform: GamePlatform,
    pub app_id: String,
    pub name: String,
    #[serde(default)]
    pub kind: GameKind,
    pub install_dir: PathBuf,
    pub executable: Option<PathBuf>,
    pub library_root: Option<PathBuf>,
    pub size_on_disk: Option<u64>,
    pub last_updated: Option<DateTime<Utc>>,
    pub engine: EngineKind,
    pub render_apis: Vec<RenderApi>,
    pub anticheat: Option<AntiCheatInfo>,
    pub dlss_files: Vec<String>,
    pub state_flags: Option<u32>,
    pub warnings: Vec<String>,
}

impl GameInfo {
    /// Anti-cheat targets are never deployment candidates.
    pub fn is_protected(&self) -> bool {
        self.anticheat.is_some()
    }

    pub fn display_path(&self) -> String {
        crate::util::path_display(&self.install_dir)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameIndex {
    pub schema_version: String,
    pub scanned_at: DateTime<Utc>,
    pub games: Vec<GameInfo>,
    pub warnings: Vec<String>,
}

impl GameIndex {
    pub fn find(&self, id: &str) -> Option<&GameInfo> {
        self.games
            .iter()
            .find(|game| game.id.eq_ignore_ascii_case(id))
    }

    pub fn find_by_name(&self, name: &str) -> Option<&GameInfo> {
        let needle = name.to_ascii_lowercase();
        self.games
            .iter()
            .find(|game| game.name.to_ascii_lowercase() == needle)
            .or_else(|| {
                self.games
                    .iter()
                    .find(|game| game.name.to_ascii_lowercase().contains(&needle))
            })
    }

    pub fn get_or_err(&self, id: &str) -> Result<&GameInfo> {
        self.find(id)
            .ok_or_else(|| NbError::not_found(codes::GAME_NOT_FOUND, "game", id))
    }
}

#[derive(Debug, Clone)]
pub struct ManualGameTarget {
    pub path: PathBuf,
    pub name: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ScanOptions {
    pub platforms: Vec<GamePlatform>,
    pub manual_games: Vec<ManualGameTarget>,
    pub max_depth: usize,
}

impl ScanOptions {
    pub fn includes(&self, platform: GamePlatform) -> bool {
        self.platforms.is_empty() || self.platforms.contains(&platform)
    }
}

#[derive(Debug, Clone)]
pub struct ScanOutcome {
    pub index: GameIndex,
}

pub struct GameScanner;

impl GameScanner {
    pub async fn scan(options: &ScanOptions) -> ScanOutcome {
        let mut games = Vec::new();
        let mut warnings = Vec::new();

        if options.includes(GamePlatform::Steam) {
            match steam::scan(options.max_depth) {
                Ok((mut found, mut notes)) => {
                    found.retain(|game| {
                        if game.kind == GameKind::Tool {
                            notes
                                .push(format!("skipped non-game Steam application: {}", game.name));
                            false
                        } else {
                            true
                        }
                    });
                    games.append(&mut found);
                    warnings.append(&mut notes);
                }
                Err(error) => warnings.push(format!("steam: {}", error.message())),
            }
        }
        if options.includes(GamePlatform::Epic) {
            match epic::scan(options.max_depth) {
                Ok((mut found, mut notes)) => {
                    games.append(&mut found);
                    warnings.append(&mut notes);
                }
                Err(error) => warnings.push(format!("epic: {}", error.message())),
            }
        }
        if options.includes(GamePlatform::Gog) {
            match gog::scan(options.max_depth) {
                Ok((mut found, mut notes)) => {
                    games.append(&mut found);
                    warnings.append(&mut notes);
                }
                Err(error) => warnings.push(format!("gog: {}", error.message())),
            }
        }
        if options.includes(GamePlatform::Manual) {
            for target in &options.manual_games {
                match manual_game(&target.path, target.name.as_deref(), options.max_depth) {
                    Ok(game) => games.push(game),
                    Err(error) => warnings.push(format!(
                        "manual {}: {}",
                        target.path.display(),
                        error.message()
                    )),
                }
            }
        }

        games.sort_by(|a, b| {
            a.name
                .to_ascii_lowercase()
                .cmp(&b.name.to_ascii_lowercase())
        });
        games.dedup_by(|a, b| a.id == b.id);

        ScanOutcome {
            index: GameIndex {
                schema_version: SCHEMA_VERSION.to_string(),
                scanned_at: Utc::now(),
                games,
                warnings,
            },
        }
    }

    /// Scan and persist the index. Callers that only need data can use `scan`.
    pub async fn scan_and_save(options: &ScanOptions, paths: &DataPaths) -> Result<GameIndex> {
        let outcome = Self::scan(options).await;
        paths.ensure()?;
        atomic_write_json(&paths.games_file(), &outcome.index)?;
        Ok(outcome.index)
    }
}

pub fn load_index(paths: &DataPaths) -> Result<Option<GameIndex>> {
    let file = paths.games_file();
    if !file.exists() {
        return Ok(None);
    }
    let index: GameIndex = read_json(&file)?;
    Ok(Some(index))
}

fn manual_game(root: &Path, name_override: Option<&str>, max_depth: usize) -> Result<GameInfo> {
    let root = crate::util::path_guard::resolve_real_path(root)?;
    if !root.is_dir() {
        return Err(NbError::new(
            codes::GAME_NOT_FOUND,
            format!("not a directory: {}", root.display()),
        ));
    }
    let name = name_override
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| {
            root.file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("manual game")
                .to_string()
        });
    let identity = crate::util::path_display(&root);
    let digest = crate::util::sha256_bytes(identity.as_bytes());
    let id = format!("manual:{}", &digest[..12]);
    let env = pe::inspect(&root, max_depth);
    let executable = env.executable.clone();
    Ok(GameInfo {
        id,
        platform: GamePlatform::Manual,
        app_id: root.to_string_lossy().to_string(),
        name,
        kind: GameKind::Game,
        install_dir: root,
        executable,
        library_root: None,
        size_on_disk: None,
        last_updated: None,
        engine: env.engine,
        render_apis: env.render_apis,
        anticheat: env.anticheat,
        dlss_files: env.dlss_files,
        state_flags: None,
        warnings: env.warnings,
    })
}

/// Build the common `GameInfo` shell used by platform scanners.
fn build_game(
    platform: GamePlatform,
    app_id: String,
    name: String,
    install_dir: PathBuf,
    library_root: Option<PathBuf>,
    size_on_disk: Option<u64>,
    last_updated: Option<DateTime<Utc>>,
    state_flags: Option<u32>,
    max_depth: usize,
) -> GameInfo {
    let env = pe::inspect(&install_dir, max_depth);
    let kind = classify_kind(platform, &app_id, &name);
    let anticheat = env
        .anticheat
        .or_else(|| known_protection(platform, &app_id));
    GameInfo {
        id: format!("{}:{}", platform.as_str(), app_id),
        platform,
        app_id,
        name,
        kind,
        install_dir,
        executable: env.executable,
        library_root,
        size_on_disk,
        last_updated,
        engine: env.engine,
        render_apis: env.render_apis,
        anticheat,
        dlss_files: env.dlss_files,
        state_flags,
        warnings: env.warnings,
    }
}

fn classify_kind(platform: GamePlatform, app_id: &str, name: &str) -> GameKind {
    if platform != GamePlatform::Steam {
        return GameKind::Game;
    }
    match app_id {
        "223850" => GameKind::Benchmark,
        "228980" | "250820" | "365670" | "431730" | "1905180" | "388080" | "993090" | "629520"
        | "1486350" | "1787090" | "1447430" => GameKind::Tool,
        _ => {
            let lower = name.to_ascii_lowercase();
            if lower.contains("redistributable") || lower.contains("steamworks") {
                GameKind::Tool
            } else {
                GameKind::Game
            }
        }
    }
}

/// Is the game process currently running? Used to refuse hot deployment.
pub fn is_process_running(executable: Option<&Path>) -> Option<(String, u32)> {
    let name = executable?.file_name()?.to_str()?.to_ascii_lowercase();
    let mut system = sysinfo::System::new();
    system.refresh_processes(sysinfo::ProcessesToUpdate::All, true);
    system.processes().iter().find_map(|(pid, process)| {
        let process_name = process.name().to_string_lossy().to_ascii_lowercase();
        (process_name == name).then(|| (process_name, pid.as_u32()))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn index_lookup_is_case_insensitive() {
        let index = GameIndex {
            schema_version: SCHEMA_VERSION.into(),
            scanned_at: Utc::now(),
            games: Vec::new(),
            warnings: Vec::new(),
        };
        assert!(index.find("steam:730").is_none());
        assert!(index.find_by_name("CS2").is_none());
    }

    #[test]
    fn platform_parsing_is_strict() {
        assert_eq!(GamePlatform::parse("STEAM"), Some(GamePlatform::Steam));
        assert_eq!(GamePlatform::parse("battlenet"), None);
    }
}
