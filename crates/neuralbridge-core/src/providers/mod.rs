//! Provider manifests, isolated installations and adapter dispatch.
//!
//! Capabilities are declared per provider and only exposed when an adapter
//! actually implements them. External manifests can be discovered, but they
//! never gain executable capabilities without a compiled adapter.

mod adapters;
mod dlssnr_adapter;
mod dlssnr_support;
mod fs_util;
mod manager;
#[cfg(test)]
mod tests;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::error::{NbError, Result, codes};
use crate::hardware::{GpuArchitecture, HardwareSnapshot};
use crate::resources::{
    BundlePolicy, LocalizedText, ResourceCatalog, SCHEMA_VERSION as RES_SCHEMA,
};
use crate::util::sha256_bytes;

pub use adapters::{ProviderAdapter, adapter_for};
pub use manager::{ProviderInstallRequest, ProviderListOutcome, ProviderManager};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderResourceRef {
    pub id: String,
    pub version: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderKind {
    Injector,
    AddonHost,
    Tool,
    Runtime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ProviderCapability {
    Install,
    Configure,
    Deploy,
    Health,
    Diagnose,
    Rollback,
    Benchmark,
    Capture,
    ModelInference,
    ModelTraining,
}

impl ProviderCapability {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Install => "providers.capability.install",
            Self::Configure => "providers.capability.configure",
            Self::Deploy => "providers.capability.deploy",
            Self::Health => "providers.capability.health",
            Self::Diagnose => "providers.capability.diagnose",
            Self::Rollback => "providers.capability.rollback",
            Self::Benchmark => "providers.capability.benchmark",
            Self::Capture => "providers.capability.capture",
            Self::ModelInference => "providers.capability.modelInference",
            Self::ModelTraining => "providers.capability.modelTraining",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderLicense {
    pub spdx: String,
    pub url: String,
    pub bundle_policy: BundlePolicy,
    pub notes: LocalizedText,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderManifest {
    pub schema_version: String,
    pub id: String,
    pub name: String,
    pub version: String,
    pub kind: ProviderKind,
    pub homepage: Option<String>,
    pub description: LocalizedText,
    pub license: ProviderLicense,
    pub capabilities: Vec<ProviderCapability>,
    pub supported_apis: Vec<String>,
    pub supported_architectures: Vec<GpuArchitecture>,
    pub requires_nvidia_runtime: bool,
    pub resources: Vec<ProviderResourceRef>,
    pub notes: LocalizedText,
}

impl ProviderManifest {
    pub fn validate(&self, catalog: &ResourceCatalog) -> Result<()> {
        if self.id.is_empty()
            || !self
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(manifest_error(&self.id, "id is not a stable slug"));
        }
        if self.version.trim().is_empty() {
            return Err(manifest_error(&self.id, "version is empty"));
        }
        if self.description.en.trim().is_empty() || self.description.zh_cn.trim().is_empty() {
            return Err(manifest_error(&self.id, "description must be bilingual"));
        }
        if self.license.notes.en.trim().is_empty() || self.license.notes.zh_cn.trim().is_empty() {
            return Err(manifest_error(&self.id, "license notes must be bilingual"));
        }
        if self.capabilities.is_empty() {
            return Err(manifest_error(&self.id, "no capabilities declared"));
        }
        if self.capabilities.contains(&ProviderCapability::Install) && self.resources.is_empty() {
            return Err(manifest_error(
                &self.id,
                "install capability requires resources",
            ));
        }
        for reference in &self.resources {
            let entry = catalog.get(&reference.id)?;
            if entry.version != reference.version {
                return Err(manifest_error(
                    &self.id,
                    &format!(
                        "resource {} version {} does not match catalog version {}",
                        reference.id, reference.version, entry.version
                    ),
                ));
            }
        }
        Ok(())
    }

    pub fn manifest_sha256(&self) -> Result<String> {
        let bytes = serde_json::to_vec(self)
            .map_err(|e| NbError::json("serialize provider manifest", e))?;
        Ok(sha256_bytes(&bytes))
    }

    pub fn supports_capability(&self, capability: ProviderCapability) -> bool {
        self.capabilities.contains(&capability)
    }

    pub fn compatibility(&self, snapshot: &HardwareSnapshot) -> ProviderCompatibility {
        let mut reasons = Vec::new();
        if !snapshot.host.os.starts_with("Windows") {
            reasons.push(format!(
                "unsupported operating system: {}",
                snapshot.host.os
            ));
        }
        if !self.supported_architectures.is_empty() {
            match snapshot.primary_gpu().map(|gpu| gpu.architecture) {
                Some(arch) => {
                    if !self.supported_architectures.contains(&arch) {
                        reasons.push(format!(
                            "GPU architecture {} is not in the provider's support list",
                            arch.as_str()
                        ));
                    }
                }
                None => reasons.push("no NVIDIA GPU was detected".to_string()),
            }
        }
        if self.requires_nvidia_runtime
            && !snapshot
                .primary_gpu()
                .map(|gpu| gpu.is_nvidia())
                .unwrap_or(false)
        {
            reasons.push("provider requires an NVIDIA runtime".to_string());
        }
        ProviderCompatibility {
            compatible: reasons.is_empty(),
            reasons,
        }
    }

    /// Built-in manifests shipped with the binary.
    pub fn embedded() -> Result<Vec<Self>> {
        let raw = [
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../providers/optiscaler.json"
            )),
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../providers/optiscaler-dlssnr.json"
            )),
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../providers/presentmon.json"
            )),
            include_str!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../providers/reshade.json"
            )),
        ];
        let mut manifests = Vec::new();
        for text in raw {
            let manifest: Self = serde_json::from_str(text)
                .map_err(|e| NbError::json("parse embedded provider manifest", e))?;
            manifests.push(manifest);
        }
        manifests.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(manifests)
    }
}

fn manifest_error(id: &str, detail: &str) -> NbError {
    NbError::new(
        codes::PROVIDER_MANIFEST_INVALID,
        format!("invalid provider manifest {id}: {detail}"),
    )
    .with_detail("id", id)
    .with_detail("detail", detail)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderCompatibility {
    pub compatible: bool,
    pub reasons: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderInstallation {
    pub id: String,
    pub name: String,
    pub version: String,
    pub install_dir: std::path::PathBuf,
    pub installed_at: DateTime<Utc>,
    pub manifest_sha256: String,
    pub resources: Vec<ProviderResourceRef>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderState {
    pub schema_version: String,
    pub providers: Vec<ProviderInstallation>,
}

impl ProviderState {
    pub fn empty() -> Self {
        Self {
            schema_version: RES_SCHEMA.to_string(),
            providers: Vec::new(),
        }
    }

    pub fn load(paths: &crate::config::DataPaths) -> Result<Self> {
        let file = paths.providers_file();
        if !file.exists() {
            return Ok(Self::empty());
        }
        crate::util::read_json(&file)
    }

    pub fn save(&self, paths: &crate::config::DataPaths) -> Result<()> {
        crate::util::atomic_write_json(&paths.providers_file(), self)
    }

    pub fn find(&self, id: &str) -> Option<&ProviderInstallation> {
        self.providers
            .iter()
            .rev()
            .find(|installed| installed.id.eq_ignore_ascii_case(id))
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HealthCheck {
    /// Stable machine identifier, for example `mainLibrary`.
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderHealth {
    pub provider_id: String,
    pub version: String,
    pub ok: bool,
    pub checks: Vec<HealthCheck>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ProviderStatus {
    pub manifest: ProviderManifest,
    pub installed: Option<ProviderInstallation>,
    pub adapter_available: bool,
    pub compatibility: ProviderCompatibility,
}
