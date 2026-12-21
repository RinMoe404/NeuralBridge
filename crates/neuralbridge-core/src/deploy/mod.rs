//! Deployment planning and safety. Nothing in this module writes to a game;
//! writes happen only through `transactions`, which records backups first.

mod service;
#[cfg(test)]
mod tests;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::config::{DataPaths, NeuralBridgeConfig};
use crate::error::{NbError, Result, codes};
use crate::games::{self, GameInfo, GameKind};
use crate::util::path_guard::{ensure_safe_deployment_target, is_windows_system_path};

pub use service::DeploymentService;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FileOperationKind {
    Write,
    Replace,
    Delete,
}

impl FileOperationKind {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Write => "deploy.plan.op.write",
            Self::Replace => "deploy.plan.op.replace",
            Self::Delete => "deploy.plan.op.delete",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedOperation {
    pub kind: FileOperationKind,
    pub relative_target: String,
    pub source_file: Option<PathBuf>,
    pub inline_content: Option<String>,
    pub expected_existing_sha256: Option<String>,
    pub description: String,
}

impl PlannedOperation {
    pub fn has_payload(&self) -> bool {
        self.source_file.is_some() ^ self.inline_content.is_some()
    }

    pub fn payload_size_hint(&self) -> Option<u64> {
        if let Some(source) = &self.source_file {
            return source.metadata().ok().map(|metadata| metadata.len());
        }
        self.inline_content
            .as_ref()
            .map(|content| content.len() as u64)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentRequest {
    pub proxy_dll: Option<String>,
    pub settings: BTreeMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentPlan {
    pub game_id: String,
    pub game_name: String,
    pub game_root: PathBuf,
    pub provider_id: String,
    pub provider_version: String,
    pub injection_method: String,
    pub proxy_dll: Option<String>,
    pub operations: Vec<PlannedOperation>,
    pub conflicts: Vec<String>,
    pub warnings: Vec<String>,
}

impl DeploymentPlan {
    pub fn backup_count(&self) -> usize {
        self.operations
            .iter()
            .filter(|operation| {
                operation.kind != FileOperationKind::Write
                    || operation.expected_existing_sha256.is_some()
            })
            .count()
    }

    pub fn write_count(&self) -> usize {
        self.operations.len()
    }

    pub fn validate(&self) -> Result<()> {
        if self.operations.is_empty() {
            return Err(NbError::new(
                codes::DEPLOY_NO_FILES,
                "deployment plan contains no file operations",
            ));
        }
        if !self.conflicts.is_empty() {
            return Err(NbError::new(
                codes::DEPLOY_TARGET_MODIFIED,
                format!(
                    "deployment plan has conflicts: {}",
                    self.conflicts.join("; ")
                ),
            )
            .with_detail("path", self.conflicts.first().cloned().unwrap_or_default()));
        }
        let root = &self.game_root;
        if !root.is_dir() {
            return Err(NbError::new(
                codes::DEPLOY_UNSAFE_PATH,
                format!("game root does not exist: {}", root.display()),
            )
            .with_detail("path", root.display().to_string()));
        }
        let mut seen = std::collections::BTreeSet::new();
        for operation in &self.operations {
            if !seen.insert(operation.relative_target.to_ascii_lowercase()) {
                return Err(NbError::new(
                    codes::DEPLOY_UNSAFE_PATH,
                    format!("duplicate deployment target: {}", operation.relative_target),
                )
                .with_detail("path", operation.relative_target.clone()));
            }
            if operation.kind != FileOperationKind::Delete && !operation.has_payload() {
                return Err(NbError::new(
                    codes::IO_FAILURE,
                    format!("operation has no payload: {}", operation.relative_target),
                ));
            }
            ensure_safe_deployment_target(root, Path::new(&operation.relative_target))?;
            if let Some(source) = &operation.source_file
                && !source.is_file()
            {
                return Err(NbError::new(
                    codes::IO_FAILURE,
                    format!("operation source is missing: {}", source.display()),
                ));
            }
        }
        Ok(())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeployedFile {
    pub relative_path: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentRecord {
    pub transaction_id: String,
    pub game_id: String,
    pub game_name: String,
    pub game_root: PathBuf,
    pub provider_id: String,
    pub provider_version: String,
    pub applied_at: DateTime<Utc>,
    pub files: Vec<DeployedFile>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentState {
    pub schema_version: String,
    pub deployments: Vec<DeploymentRecord>,
}

impl DeploymentState {
    pub fn empty() -> Self {
        Self {
            schema_version: "1".to_string(),
            deployments: Vec::new(),
        }
    }

    pub fn load(paths: &DataPaths) -> Result<Self> {
        let file = paths.deployments_file();
        if !file.exists() {
            return Ok(Self::empty());
        }
        crate::util::read_json(&file)
    }

    pub fn save(&self, paths: &DataPaths) -> Result<()> {
        crate::util::atomic_write_json(&paths.deployments_file(), self)
    }

    pub fn find_for_game(&self, game_id: &str) -> Option<&DeploymentRecord> {
        self.deployments
            .iter()
            .rev()
            .find(|record| record.game_id.eq_ignore_ascii_case(game_id))
    }
}

/// Safety checks that must pass before any plan is applied. They cannot be
/// bypassed by `--force`.
pub fn validate_game_target(game: &GameInfo, config: &NeuralBridgeConfig) -> Result<()> {
    if game.kind != GameKind::Game {
        return Err(NbError::new(
            codes::DEPLOY_TARGET_KIND,
            format!("deployment target is not a game: {}", game.name),
        )
        .with_detail("game", game.name.clone()));
    }
    if let Some(anticheat) = &game.anticheat {
        return Err(NbError::new(
            codes::DEPLOY_ANTICHEAT_BLOCKED,
            format!("{} is protected by {}", game.name, anticheat.name),
        )
        .with_detail("game", game.name.clone())
        .with_detail("anticheat", anticheat.name.clone()));
    }
    if !config.allow_game_modification {
        return Err(NbError::new(
            codes::DEPLOY_MODIFICATION_DISABLED,
            "game modification is disabled in configuration",
        ));
    }
    if !game.install_dir.is_dir() {
        return Err(NbError::new(
            codes::DEPLOY_UNSAFE_PATH,
            format!("game directory is missing: {}", game.install_dir.display()),
        )
        .with_detail("path", game.install_dir.display().to_string()));
    }
    if is_windows_system_path(&game.install_dir) {
        return Err(NbError::new(
            codes::DEPLOY_UNSAFE_PATH,
            "refusing to modify a Windows-owned directory",
        )
        .with_detail("path", game.install_dir.display().to_string()));
    }
    if let Some((process, pid)) = games::is_process_running(game.executable.as_deref()) {
        return Err(NbError::new(
            codes::DEPLOY_GAME_RUNNING,
            format!("game process is running: {process} (pid {pid})"),
        )
        .with_detail("game", game.name.clone())
        .with_detail("process", process)
        .with_detail("pid", pid.to_string()));
    }
    Ok(())
}

pub fn validate_confirmation(confirmed: bool) -> Result<()> {
    if confirmed {
        Ok(())
    } else {
        Err(NbError::new(
            codes::DEPLOY_CONFIRMATION_REQUIRED,
            "deployment requires explicit confirmation",
        ))
    }
}
