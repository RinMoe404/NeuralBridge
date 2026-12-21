use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::resources::{LocalizedText, Progress, ResourceKind, no_progress};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledFile {
    pub relative_path: String,
    pub sha256: String,
    pub size: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledResource {
    pub id: String,
    pub name: String,
    pub version: String,
    pub kind: ResourceKind,
    pub sha256: String,
    pub content_dir: PathBuf,
    pub files: Vec<InstalledFile>,
    pub license_spdx: String,
    pub license_name: String,
    pub license_notes: LocalizedText,
    pub redistributable: bool,
    pub source_url: Option<String>,
    pub installed_at: DateTime<Utc>,
    /// `download` or `local`.
    pub provenance: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InstalledIndex {
    pub schema_version: String,
    pub resources: Vec<InstalledResource>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Clone)]
pub struct InstallOptions {
    pub local_file: Option<PathBuf>,
    pub expected_sha256: Option<String>,
    pub source_override: Option<String>,
    pub progress: Progress,
    pub cancellation: CancellationToken,
}

impl Default for InstallOptions {
    fn default() -> Self {
        Self {
            local_file: None,
            expected_sha256: None,
            source_override: None,
            progress: no_progress(),
            cancellation: CancellationToken::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VerifyReport {
    pub id: String,
    pub version: String,
    pub checked: usize,
    pub failures: Vec<String>,
}

impl VerifyReport {
    pub fn ok(&self) -> bool {
        self.failures.is_empty()
    }
}
