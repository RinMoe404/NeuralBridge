//! NVIDIA hardware discovery and persisted snapshots.
//!
//! Only detection runs on the CPU; no GPU work is performed here.

mod arch;
mod host;
mod nvidia;

use std::time::Duration;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::config::DataPaths;
use crate::error::{NbError, Result, codes};
use crate::util::{atomic_write_json, read_json};

pub use arch::GpuArchitecture;
pub use host::HostInfo;

pub const SCHEMA_VERSION: &str = "1";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub index: u32,
    pub name: String,
    pub vendor: String,
    pub architecture: GpuArchitecture,
    pub compute_capability: Option<String>,
    pub sm: Option<String>,
    pub vram_mib: u64,
    pub driver_version: String,
    pub cuda_version: Option<String>,
    pub pci_bus_id: Option<String>,
    pub uuid: Option<String>,
    pub source: String,
}

impl GpuInfo {
    pub fn is_nvidia(&self) -> bool {
        self.vendor.eq_ignore_ascii_case("NVIDIA")
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HardwareSnapshot {
    pub schema_version: String,
    pub detected_at: DateTime<Utc>,
    pub host: HostInfo,
    pub gpus: Vec<GpuInfo>,
    pub warnings: Vec<String>,
}

impl HardwareSnapshot {
    pub fn primary_gpu(&self) -> Option<&GpuInfo> {
        self.gpus
            .iter()
            .max_by_key(|gpu| if gpu.is_nvidia() { gpu.vram_mib } else { 0 })
            .or_else(|| self.gpus.first())
    }

    pub fn total_vram_mib(&self) -> u64 {
        self.gpus.iter().map(|gpu| gpu.vram_mib).sum()
    }
}

#[derive(Debug, Clone)]
pub struct HardwareDetector {
    timeout: Duration,
}

impl Default for HardwareDetector {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(25),
        }
    }
}

impl HardwareDetector {
    pub fn with_timeout(timeout: Duration) -> Self {
        Self { timeout }
    }

    /// Detect NVIDIA GPUs through nvidia-smi and persist the snapshot.
    pub async fn detect_and_save(&self, paths: &DataPaths) -> Result<HardwareSnapshot> {
        let snapshot = self.detect().await?;
        paths.ensure()?;
        atomic_write_json(&paths.hardware_file(), &snapshot)?;
        Ok(snapshot)
    }

    pub async fn detect(&self) -> Result<HardwareSnapshot> {
        let host = host::collect();

        let Some(smi) = nvidia::locate_smi() else {
            return Err(NbError::new(
                codes::HARDWARE_NVIDIA_SMI_UNAVAILABLE,
                "nvidia-smi was not found on PATH or in the standard driver locations",
            )
            .with_detail("hintKey", "doctor.hint.nvidiaSmi"));
        };

        let query = nvidia::query_gpus(&smi, self.timeout).await?;
        if query.is_empty() {
            return Err(NbError::new(
                codes::HARDWARE_NO_NVIDIA_GPU,
                "nvidia-smi returned no GPUs",
            ));
        }

        let (architectures, cuda_version, warnings) =
            nvidia::query_details(&smi, self.timeout).await;

        let mut gpus = Vec::with_capacity(query.len());
        for (position, row) in query.iter().enumerate() {
            let architecture = architectures
                .get(position)
                .and_then(|value| GpuArchitecture::from_vendor_string(value))
                .unwrap_or_else(|| GpuArchitecture::infer_from_name(&row.name));
            let (compute_capability, sm) =
                GpuArchitecture::compute_capability(architecture, &row.name);
            gpus.push(GpuInfo {
                index: row.index,
                name: row.name.clone(),
                vendor: "NVIDIA".to_string(),
                architecture,
                compute_capability,
                sm,
                vram_mib: row.vram_mib,
                driver_version: row.driver_version.clone(),
                cuda_version: cuda_version.clone(),
                pci_bus_id: row.pci_bus_id.clone(),
                uuid: row.uuid.clone(),
                source: "nvidia-smi".to_string(),
            });
        }

        Ok(HardwareSnapshot {
            schema_version: SCHEMA_VERSION.to_string(),
            detected_at: Utc::now(),
            host,
            gpus,
            warnings,
        })
    }
}

pub fn load_snapshot(paths: &DataPaths) -> Result<Option<HardwareSnapshot>> {
    let file = paths.hardware_file();
    if !file.exists() {
        return Ok(None);
    }
    let snapshot: HardwareSnapshot = read_json(&file)?;
    Ok(Some(snapshot))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arch_keys_are_stable() {
        assert_eq!(GpuArchitecture::Ada.i18n_key(), "arch.ada");
        assert_eq!(GpuArchitecture::Blackwell.as_str(), "blackwell");
    }

    #[test]
    fn ada_4090_maps_to_sm89() {
        let (cc, sm) =
            GpuArchitecture::compute_capability(GpuArchitecture::Ada, "NVIDIA GeForce RTX 4090 D");
        assert_eq!(cc.as_deref(), Some("8.9"));
        assert_eq!(sm.as_deref(), Some("sm_89"));
    }
}
