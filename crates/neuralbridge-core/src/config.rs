use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{NbError, Result};
use crate::util::atomic_write_json;

pub const CONFIG_ENV_HOME: &str = "NEURALBRIDGE_HOME";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManualGameEntry {
    pub path: String,
    #[serde(default)]
    pub name: Option<String>,
}

/// User configuration. Machine keys are camelCase English identifiers and are
/// shared with the CLI and MCP server.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NeuralBridgeConfig {
    pub language: String,
    pub log_level: String,
    pub color: Option<bool>,
    pub extra_game_roots: Vec<String>,
    pub manual_games: Vec<ManualGameEntry>,
    pub source_overrides: std::collections::BTreeMap<String, String>,
    pub allow_game_modification: bool,
    pub allow_local_fixture_deployment: bool,
    pub preferred_game_id: Option<String>,
}

impl Default for NeuralBridgeConfig {
    fn default() -> Self {
        Self {
            language: "auto".to_string(),
            log_level: "info".to_string(),
            color: None,
            extra_game_roots: Vec::new(),
            manual_games: Vec::new(),
            source_overrides: Default::default(),
            allow_game_modification: false,
            allow_local_fixture_deployment: false,
            preferred_game_id: None,
        }
    }
}

impl NeuralBridgeConfig {
    pub fn validate(&self) -> Result<()> {
        let language = self.language.trim();
        if !language.eq_ignore_ascii_case("auto")
            && !crate::i18n::resolve_locale(language).is_some()
        {
            return Err(NbError::new(
                crate::error::codes::USAGE_INVALID_OPTION,
                format!("unsupported language: {language}"),
            )
            .with_detail("option", "language")
            .with_detail("value", language));
        }
        const LEVELS: [&str; 6] = ["trace", "debug", "info", "warn", "error", "off"];
        if !LEVELS.contains(&self.log_level.to_ascii_lowercase().as_str()) {
            return Err(NbError::new(
                crate::error::codes::USAGE_INVALID_OPTION,
                format!("unsupported log level: {}", self.log_level),
            )
            .with_detail("option", "logLevel")
            .with_detail("value", self.log_level.clone()));
        }
        Ok(())
    }
}

/// Well-known locations under the NeuralBridge data root.
#[derive(Debug, Clone)]
pub struct DataPaths {
    root: PathBuf,
}

impl DataPaths {
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Precedence: explicit CLI option, `NEURALBRIDGE_HOME`, `%LOCALAPPDATA%`,
    /// then a temp directory.
    pub fn resolve(explicit: Option<&Path>) -> Result<Self> {
        let mut candidates: Vec<PathBuf> = Vec::new();
        if let Some(path) = explicit {
            candidates.push(path.to_path_buf());
        }
        if let Ok(value) = std::env::var(CONFIG_ENV_HOME) {
            if !value.trim().is_empty() {
                candidates.push(PathBuf::from(value));
            }
        }
        if let Ok(local) = std::env::var("LOCALAPPDATA") {
            if !local.trim().is_empty() {
                candidates.push(PathBuf::from(local).join("NeuralBridge"));
            }
        }
        candidates.push(std::env::temp_dir().join("neuralbridge"));

        let mut last_error = None;
        for candidate in candidates {
            let root = absolute_path(&candidate);
            match std::fs::create_dir_all(&root) {
                Ok(()) => return Ok(Self { root }),
                Err(error) => last_error = Some(error),
            }
        }
        Err(NbError::io(
            "cannot create the NeuralBridge data directory",
            last_error.unwrap_or_else(|| std::io::Error::other("no candidate path")),
        ))
    }

    pub fn config_file(&self) -> PathBuf {
        self.root.join("config.json")
    }

    pub fn state_dir(&self) -> PathBuf {
        self.root.join("state")
    }

    pub fn cache_dir(&self) -> PathBuf {
        self.root.join("cache")
    }

    pub fn resource_cache_dir(&self) -> PathBuf {
        self.cache_dir().join("resources")
    }

    pub fn quarantine_dir(&self) -> PathBuf {
        self.cache_dir().join("quarantine")
    }

    pub fn providers_dir(&self) -> PathBuf {
        self.root.join("providers")
    }

    pub fn provider_install_root(&self) -> PathBuf {
        self.root.join("provider-installs")
    }

    pub fn transactions_dir(&self) -> PathBuf {
        self.root.join("transactions")
    }

    pub fn backups_dir(&self) -> PathBuf {
        self.root.join("backups")
    }

    pub fn logs_dir(&self) -> PathBuf {
        self.root.join("logs")
    }

    pub fn jobs_dir(&self) -> PathBuf {
        self.root.join("jobs")
    }

    pub fn captures_dir(&self) -> PathBuf {
        self.root.join("captures")
    }

    pub fn reports_dir(&self) -> PathBuf {
        self.root.join("reports")
    }

    pub fn games_file(&self) -> PathBuf {
        self.state_dir().join("games.json")
    }

    pub fn hardware_file(&self) -> PathBuf {
        self.state_dir().join("hardware.json")
    }

    pub fn resources_file(&self) -> PathBuf {
        self.state_dir().join("resources.json")
    }

    pub fn providers_file(&self) -> PathBuf {
        self.state_dir().join("providers.json")
    }

    pub fn deployments_file(&self) -> PathBuf {
        self.state_dir().join("deployments.json")
    }

    pub fn lock_file(&self) -> PathBuf {
        self.root.join(".neuralbridge.lock")
    }

    pub fn ensure(&self) -> Result<()> {
        for directory in [
            self.state_dir(),
            self.resource_cache_dir(),
            self.quarantine_dir(),
            self.providers_dir(),
            self.provider_install_root(),
            self.transactions_dir(),
            self.backups_dir(),
            self.logs_dir(),
            self.jobs_dir(),
            self.captures_dir(),
            self.reports_dir(),
        ] {
            std::fs::create_dir_all(&directory)
                .map_err(|e| NbError::io(format!("create directory {}", directory.display()), e))?;
        }
        Ok(())
    }
}

pub fn absolute_path(path: &Path) -> PathBuf {
    if path.is_absolute() {
        normalize_dots(path)
    } else {
        normalize_dots(
            &std::env::current_dir()
                .unwrap_or_else(|_| PathBuf::from("."))
                .join(path),
        )
    }
}

/// Remove `.` and `..` components lexically without touching the filesystem.
pub fn normalize_dots(path: &Path) -> PathBuf {
    let mut result = PathBuf::new();
    for component in path.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                result.pop();
            }
            other => result.push(other.as_os_str()),
        }
    }
    result
}

#[derive(Debug, Clone)]
pub struct ConfigStore {
    paths: DataPaths,
}

impl ConfigStore {
    pub fn new(paths: DataPaths) -> Self {
        Self { paths }
    }

    pub fn paths(&self) -> &DataPaths {
        &self.paths
    }

    pub fn load(&self) -> Result<NeuralBridgeConfig> {
        let file = self.paths.config_file();
        if !file.exists() {
            return Ok(NeuralBridgeConfig::default());
        }
        let text = std::fs::read_to_string(&file)
            .map_err(|e| NbError::io(format!("read config {}", file.display()), e))?;
        let config: NeuralBridgeConfig = serde_json::from_str(&text)
            .map_err(|e| NbError::json(format!("parse config {}", file.display()), e))?;
        config.validate()?;
        Ok(config)
    }

    pub fn save(&self, config: &NeuralBridgeConfig) -> Result<()> {
        config.validate()?;
        atomic_write_json(&self.paths.config_file(), config)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dots_are_normalized() {
        let path = Path::new("C:/a/b/../c/./d");
        assert_eq!(
            normalize_dots(path).to_string_lossy().replace('\\', "/"),
            "C:/a/c/d"
        );
    }

    #[test]
    fn default_config_is_valid() {
        NeuralBridgeConfig::default().validate().unwrap();
    }
}
