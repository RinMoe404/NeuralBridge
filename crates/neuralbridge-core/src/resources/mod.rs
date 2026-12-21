//! Resource catalog and content store.
//!
//! Licensing is enforced at the model layer: an entry either has a verified
//! pinned download, requires a user-supplied file, or is metadata-only. NVIDIA
//! proprietary runtimes are never downloaded, patched or redistributed.

mod archive;
mod download;
mod records;
mod store;
mod store_helpers;
#[cfg(test)]
mod tests;

use serde::{Deserialize, Serialize};

use crate::error::{NbError, Result, codes};
use crate::hardware::GpuArchitecture;
use crate::util::is_sha256;

pub use download::{Progress, download_to, no_progress};
pub use records::{InstallOptions, InstalledFile, InstalledIndex, InstalledResource, VerifyReport};
pub use store::ResourceStore;

pub const SCHEMA_VERSION: &str = "1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalizedText {
    pub en: String,
    #[serde(rename = "zhCN")]
    pub zh_cn: String,
}

impl LocalizedText {
    pub fn for_locale(&self, locale: &str) -> &str {
        if locale.to_ascii_lowercase().starts_with("zh") {
            if self.zh_cn.is_empty() {
                &self.en
            } else {
                &self.zh_cn
            }
        } else {
            &self.en
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ResourceKind {
    Runtime,
    Dll,
    Sdk,
    Preset,
    Model,
    Weights,
    Lora,
    Tool,
    Catalog,
    Addon,
}

impl InstallPolicy {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Download => "resources.policy.download",
            Self::UserSupplied => "resources.policy.userSupplied",
            Self::MetadataOnly => "resources.policy.metadataOnly",
        }
    }
}

impl SourceKind {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::GithubRelease => "source.kind.githubRelease",
            Self::Url => "source.kind.url",
            Self::Repository | Self::Local => "source.kind.local",
            Self::None => "out.none",
        }
    }
}

impl ResourceKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Runtime => "runtime",
            Self::Dll => "dll",
            Self::Sdk => "sdk",
            Self::Preset => "preset",
            Self::Model => "model",
            Self::Weights => "weights",
            Self::Lora => "lora",
            Self::Tool => "tool",
            Self::Catalog => "catalog",
            Self::Addon => "addon",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "runtime" => Some(Self::Runtime),
            "dll" => Some(Self::Dll),
            "sdk" => Some(Self::Sdk),
            "preset" => Some(Self::Preset),
            "model" => Some(Self::Model),
            "weights" => Some(Self::Weights),
            "lora" => Some(Self::Lora),
            "tool" => Some(Self::Tool),
            "catalog" => Some(Self::Catalog),
            "addon" => Some(Self::Addon),
            _ => None,
        }
    }

    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Runtime => "resources.kind.runtime",
            Self::Dll => "resources.kind.dll",
            Self::Sdk => "resources.kind.sdk",
            Self::Preset => "resources.kind.preset",
            Self::Model => "resources.kind.model",
            Self::Weights => "resources.kind.weights",
            Self::Lora => "resources.kind.lora",
            Self::Tool => "resources.kind.tool",
            Self::Catalog => "resources.kind.catalog",
            Self::Addon => "resources.kind.addon",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum BundlePolicy {
    Bundled,
    ExternalTool,
    DoNotBundle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum InstallPolicy {
    Download,
    UserSupplied,
    MetadataOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SourceKind {
    GithubRelease,
    Url,
    Repository,
    Local,
    None,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LicenseInfo {
    pub spdx: String,
    pub name: String,
    pub url: Option<String>,
    pub redistributable: bool,
    pub automatic_download: bool,
    pub bundle_policy: BundlePolicy,
    pub notes: LocalizedText,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceSource {
    pub kind: SourceKind,
    pub url: Option<String>,
    pub sha256: Option<String>,
    pub size: Option<u64>,
    pub asset_name: Option<String>,
    pub repository: Option<String>,
    pub release_tag: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilityInfo {
    pub architectures: Vec<GpuArchitecture>,
    pub min_driver: Option<String>,
    pub apis: Vec<String>,
    pub requires_nvidia_runtime: bool,
    pub notes: LocalizedText,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceEntry {
    pub id: String,
    pub name: String,
    pub kind: ResourceKind,
    pub version: String,
    pub provider_id: Option<String>,
    pub homepage: Option<String>,
    pub description: LocalizedText,
    pub license: LicenseInfo,
    pub source: ResourceSource,
    pub compatibility: CompatibilityInfo,
    pub dependencies: Vec<String>,
    pub tags: Vec<String>,
    pub install_policy: InstallPolicy,
    pub requirements: Vec<String>,
}

impl ResourceEntry {
    pub fn validate(&self) -> Result<()> {
        if self.id.is_empty()
            || !self
                .id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        {
            return Err(invalid(&self.id, "resource id is not a stable slug"));
        }
        if self.version.trim().is_empty() {
            return Err(invalid(&self.id, "resource version is empty"));
        }
        if self.description.en.trim().is_empty() || self.description.zh_cn.trim().is_empty() {
            return Err(invalid(&self.id, "resource description must be bilingual"));
        }
        if self.license.notes.en.trim().is_empty() || self.license.notes.zh_cn.trim().is_empty() {
            return Err(invalid(&self.id, "license notes must be bilingual"));
        }
        match self.install_policy {
            InstallPolicy::Download => {
                if !self.license.automatic_download {
                    return Err(invalid(&self.id, "download policy conflicts with license"));
                }
                if self.source.url.as_deref().unwrap_or_default().is_empty() {
                    return Err(invalid(&self.id, "download resource has no URL"));
                }
                match self.source.sha256.as_deref() {
                    Some(hash) if is_sha256(hash) => {}
                    _ => return Err(invalid(&self.id, "download resource has no pinned SHA-256")),
                }
            }
            InstallPolicy::UserSupplied => {
                if self.license.automatic_download || self.source.url.is_some() {
                    return Err(invalid(
                        &self.id,
                        "user-supplied resource must not expose an automatic download",
                    ));
                }
            }
            InstallPolicy::MetadataOnly => {
                if self.license.automatic_download || self.source.url.is_some() {
                    return Err(invalid(
                        &self.id,
                        "metadata-only resource must not expose a download URL",
                    ));
                }
            }
        }
        Ok(())
    }

    pub fn requires_pinned_hash(&self) -> bool {
        self.install_policy == InstallPolicy::Download
    }
}

fn invalid(id: &str, reason: &str) -> NbError {
    NbError::new(
        codes::PROVIDER_MANIFEST_INVALID,
        format!("invalid resource catalog entry {id}: {reason}"),
    )
    .with_detail("id", id)
    .with_detail("detail", reason)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceCatalog {
    pub schema_version: String,
    pub updated_at: Option<String>,
    pub resources: Vec<ResourceEntry>,
}

impl ResourceCatalog {
    pub fn embedded() -> Result<Self> {
        let text = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../catalog/resources.json"
        ));
        let catalog: Self = serde_json::from_str(text)
            .map_err(|e| NbError::json("parse embedded resource catalog", e))?;
        for entry in &catalog.resources {
            entry.validate()?;
        }
        Ok(catalog)
    }

    pub fn find(&self, id: &str) -> Option<&ResourceEntry> {
        self.resources
            .iter()
            .find(|entry| entry.id.eq_ignore_ascii_case(id))
    }

    pub fn get(&self, id: &str) -> Result<&ResourceEntry> {
        self.find(id)
            .ok_or_else(|| NbError::not_found(codes::RESOURCE_NOT_FOUND, "resource", id))
    }

    pub fn models(&self) -> Vec<&ResourceEntry> {
        self.resources
            .iter()
            .filter(|entry| {
                matches!(
                    entry.kind,
                    ResourceKind::Model | ResourceKind::Weights | ResourceKind::Lora
                )
            })
            .collect()
    }
}

pub fn catalog_path_note() -> &'static str {
    "catalog/resources.json"
}
