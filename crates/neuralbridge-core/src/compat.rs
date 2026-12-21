//! Hardware feature compatibility.
//!
//! Every verdict is derived from documented platform requirements, not from
//! marketing. When the evidence is insufficient the verdict is `unknown`
//! rather than an optimistic guess. Evidence URLs are included in results so
//! agents can audit the decision.

use serde::{Deserialize, Serialize};

use crate::hardware::{GpuArchitecture, HardwareSnapshot};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SupportStatus {
    Supported,
    Unsupported,
    Unknown,
    NotApplicable,
}

impl SupportStatus {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Supported => "compat.status.supported",
            Self::Unsupported => "compat.status.unsupported",
            Self::Unknown => "compat.status.unknown",
            Self::NotApplicable => "compat.status.notApplicable",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CompatibilityResult {
    pub feature: String,
    pub status: SupportStatus,
    pub gpu: String,
    pub architecture: GpuArchitecture,
    pub driver_version: Option<String>,
    pub requirements: Vec<String>,
    pub reasons: Vec<String>,
    pub evidence: Vec<String>,
}

impl CompatibilityResult {
    pub fn is_supported(&self) -> bool {
        self.status == SupportStatus::Supported
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ArchFloor {
    Turing,
    Ada,
}

impl ArchFloor {
    fn meets(self, actual: GpuArchitecture) -> Option<bool> {
        let rank = |arch: GpuArchitecture| match arch {
            GpuArchitecture::Blackwell => Some(5),
            GpuArchitecture::Ada | GpuArchitecture::Hopper => Some(4),
            GpuArchitecture::Ampere => Some(3),
            GpuArchitecture::Turing | GpuArchitecture::Volta => Some(2),
            GpuArchitecture::Pascal | GpuArchitecture::Maxwell | GpuArchitecture::Kepler => Some(1),
            GpuArchitecture::Unknown => None,
        };
        let required = match self {
            Self::Turing => 2,
            Self::Ada => 4,
        };
        rank(actual).map(|value| value >= required)
    }
}

struct FeatureSpec {
    id: &'static str,
    arch_floor: Option<ArchFloor>,
    exact_arch: Option<GpuArchitecture>,
    min_driver: Option<&'static str>,
    requirements: &'static [&'static str],
    evidence: &'static [&'static str],
}

const DLSS5_EVIDENCE: &[&str] = &[
    "https://nvidia.com/en-us/geforce/news/dlss-5-3d-guided-neural-rendering",
    "https://techpowerup.com/352223/dlss-5-officially-goes-live-september-3-with-nba-2k27-exclusive-to-rtx-50-series-blackwell-gpus",
    "https://raw.githubusercontent.com/NVIDIA/DLSS/main/LICENSE.txt",
];

const DLSS5_REQUIREMENTS: &[&str] = &[
    "Official support: GeForce RTX 50 Series (Blackwell) and RTX Spark",
    "Minimum GeForce Game Ready driver 616.64 (September 3, 2026)",
    "Windows 10 64-bit or Windows 11",
    "Streamline plugin sl.dlss_nr; DLSS 5 SDK is partner-only",
    "NVIDIA proprietary license; standalone redistribution is prohibited",
];

const SPECS: &[FeatureSpec] = &[
    FeatureSpec {
        id: "dlss5_nr",
        arch_floor: None,
        exact_arch: Some(GpuArchitecture::Blackwell),
        min_driver: Some("616.64"),
        requirements: DLSS5_REQUIREMENTS,
        evidence: DLSS5_EVIDENCE,
    },
    FeatureSpec {
        id: "dlss4_sr",
        arch_floor: Some(ArchFloor::Turing),
        exact_arch: None,
        min_driver: None,
        requirements: &["GeForce RTX 20 Series or newer (Turing+)"],
        evidence: &["https://developer.nvidia.com/dlss"],
    },
    FeatureSpec {
        id: "dlss3_fg",
        arch_floor: Some(ArchFloor::Ada),
        exact_arch: None,
        min_driver: Some("537.42"),
        requirements: &[
            "GeForce RTX 40 Series or newer",
            "Minimum driver 537.42 (Frame Generation launch driver)",
        ],
        evidence: &["https://www.nvidia.com/en-us/geforce/news/dlss3-ai-frame-generation/"],
    },
    FeatureSpec {
        id: "dlaa",
        arch_floor: Some(ArchFloor::Turing),
        exact_arch: None,
        min_driver: None,
        requirements: &["GeForce RTX 20 Series or newer (Turing+)"],
        evidence: &["https://developer.nvidia.com/dlss"],
    },
    FeatureSpec {
        id: "reflex",
        arch_floor: None,
        exact_arch: None,
        min_driver: None,
        requirements: &["GeForce GTX 900 Series or newer (Maxwell+)"],
        evidence: &["https://www.nvidia.com/en-us/geforce/technologies/reflex/"],
    },
    FeatureSpec {
        id: "mfg",
        arch_floor: None,
        exact_arch: Some(GpuArchitecture::Blackwell),
        min_driver: Some("571.96"),
        requirements: &[
            "GeForce RTX 50 Series (Blackwell)",
            "Driver with DLSS 4 Multi Frame Generation support",
        ],
        evidence: &["https://developer.nvidia.com/dlss"],
    },
    FeatureSpec {
        id: "vsr",
        arch_floor: Some(ArchFloor::Turing),
        exact_arch: None,
        min_driver: None,
        requirements: &["GeForce RTX 20 Series or newer for RTX Video Super Resolution"],
        evidence: &["https://nvidia.custhelp.com/app/answers/detail/a_id/5448"],
    },
];

pub fn feature_ids() -> Vec<&'static str> {
    SPECS.iter().map(|spec| spec.id).collect()
}

/// Evaluate all known features against the primary GPU in a snapshot.
pub fn evaluate_all(snapshot: &HardwareSnapshot) -> Vec<CompatibilityResult> {
    let gpu = snapshot.primary_gpu();
    SPECS
        .iter()
        .map(|spec| evaluate_spec(spec, snapshot, gpu))
        .collect()
}

pub fn evaluate_feature(snapshot: &HardwareSnapshot, feature: &str) -> Option<CompatibilityResult> {
    let spec = SPECS
        .iter()
        .find(|spec| spec.id.eq_ignore_ascii_case(feature))?;
    Some(evaluate_spec(spec, snapshot, snapshot.primary_gpu()))
}

fn evaluate_spec(
    spec: &FeatureSpec,
    snapshot: &HardwareSnapshot,
    gpu: Option<&crate::hardware::GpuInfo>,
) -> CompatibilityResult {
    let gpu_name = gpu
        .map(|gpu| gpu.name.clone())
        .unwrap_or_else(|| "no NVIDIA GPU".to_string());
    let architecture = gpu
        .map(|gpu| gpu.architecture)
        .unwrap_or(GpuArchitecture::Unknown);
    let driver = gpu.map(|gpu| gpu.driver_version.clone());
    let mut reasons = Vec::new();

    let mut status = SupportStatus::Supported;

    if let Some(exact) = spec.exact_arch {
        if architecture == GpuArchitecture::Unknown {
            status = SupportStatus::Unknown;
            reasons.push("GPU architecture could not be identified".to_string());
        } else if architecture != exact {
            status = SupportStatus::Unsupported;
            reasons.push(format!(
                "official support requires {}, detected {}",
                exact.as_str(),
                architecture.as_str()
            ));
            if spec.id == "dlss5_nr" && architecture == GpuArchitecture::Ada {
                reasons.push(
                    "NVIDIA states GeForce RTX 40 Series support is planned but no release exists as of 2026-12-21; community-patched runtimes are unofficial, reverse-engineer NVIDIA binaries and are not redistributed by NeuralBridge"
                        .to_string(),
                );
            }
        }
    }

    if let Some(floor) = spec.arch_floor {
        match floor.meets(architecture) {
            Some(true) => {}
            Some(false) => {
                status = SupportStatus::Unsupported;
                reasons.push(format!(
                    "requires a newer architecture than {}",
                    architecture.as_str()
                ));
            }
            None => {
                if status == SupportStatus::Supported {
                    status = SupportStatus::Unknown;
                }
                reasons.push("GPU architecture could not be identified".to_string());
            }
        }
    }

    if let Some(minimum) = spec.min_driver {
        match driver.as_deref() {
            Some(value) if driver_at_least(value, minimum) => {}
            Some(value) => {
                status = SupportStatus::Unsupported;
                reasons.push(format!(
                    "driver {value} is older than the required {minimum}"
                ));
            }
            None => {
                if status == SupportStatus::Supported {
                    status = SupportStatus::Unknown;
                }
                reasons.push("driver version is unavailable".to_string());
            }
        }
    }

    if status == SupportStatus::Supported && !snapshot.host.os.starts_with("Windows") {
        status = SupportStatus::Unsupported;
        reasons.push(format!(
            "unsupported operating system: {}",
            snapshot.host.os
        ));
    }

    if status == SupportStatus::Supported && reasons.is_empty() {
        reasons.push("all documented platform requirements are satisfied".to_string());
    }

    CompatibilityResult {
        feature: spec.id.to_string(),
        status,
        gpu: gpu_name,
        architecture,
        driver_version: driver,
        requirements: spec
            .requirements
            .iter()
            .map(|value| value.to_string())
            .collect(),
        reasons,
        evidence: spec
            .evidence
            .iter()
            .map(|value| value.to_string())
            .collect(),
    }
}

/// Compare dot-separated driver versions numerically (621.47 > 616.64).
pub fn driver_at_least(actual: &str, minimum: &str) -> bool {
    fn parts(value: &str) -> Vec<u64> {
        value
            .split(|c: char| !c.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .filter_map(|part| part.parse().ok())
            .collect()
    }
    let left = parts(actual);
    let right = parts(minimum);
    if left.is_empty() {
        return false;
    }
    for index in 0..left.len().max(right.len()) {
        let a = left.get(index).copied().unwrap_or(0);
        let b = right.get(index).copied().unwrap_or(0);
        if a != b {
            return a > b;
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hardware::{GpuInfo, HostInfo};

    fn snapshot(arch: GpuArchitecture, name: &str, driver: &str) -> HardwareSnapshot {
        HardwareSnapshot {
            schema_version: "1".into(),
            detected_at: chrono::Utc::now(),
            host: HostInfo {
                hostname: "test".into(),
                os: "Windows 11".into(),
                os_version: Some("24H2".into()),
                os_build: Some("26100".into()),
                architecture: "x86_64".into(),
                cpu_model: None,
                physical_memory_mib: 32768,
            },
            gpus: vec![GpuInfo {
                index: 0,
                name: name.into(),
                vendor: "NVIDIA".into(),
                architecture: arch,
                compute_capability: None,
                sm: None,
                vram_mib: 49140,
                driver_version: driver.into(),
                cuda_version: None,
                pci_bus_id: None,
                uuid: None,
                source: "test".into(),
            }],
            warnings: Vec::new(),
        }
    }

    #[test]
    fn rtx_4090_is_not_officially_dlss5_capable() {
        let snap = snapshot(GpuArchitecture::Ada, "NVIDIA GeForce RTX 4090 D", "621.47");
        let result = evaluate_feature(&snap, "dlss5_nr").unwrap();
        assert_eq!(result.status, SupportStatus::Unsupported);
        assert!(result.reasons.iter().any(|r| r.contains("planned")));
        let sr = evaluate_feature(&snap, "dlss4_sr").unwrap();
        assert_eq!(sr.status, SupportStatus::Supported);
    }

    #[test]
    fn blackwell_with_old_driver_is_unsupported_for_dlss5() {
        let snap = snapshot(
            GpuArchitecture::Blackwell,
            "NVIDIA GeForce RTX 5090",
            "610.10",
        );
        let result = evaluate_feature(&snap, "dlss5_nr").unwrap();
        assert_eq!(result.status, SupportStatus::Unsupported);
        assert!(result.reasons.iter().any(|r| r.contains("616.64")));
    }

    #[test]
    fn driver_comparison_is_numeric() {
        assert!(driver_at_least("621.47", "616.64"));
        assert!(!driver_at_least("616.64", "621.47"));
        assert!(driver_at_least("616.64", "616.64"));
    }
}
