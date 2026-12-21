//! Environment health checks. Each check is read-only and reports a stable id,
//! a severity and a machine English detail; the CLI localizes the labels.

use serde::{Deserialize, Serialize};

use crate::compat::{self, SupportStatus};
use crate::config::DataPaths;
use crate::error::Result;
use crate::hardware;
use crate::perf;
use crate::providers::{ProviderManager, ProviderState};
use crate::resources::ResourceCatalog;
use crate::transactions::TransactionService;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum CheckStatus {
    Ok,
    Warn,
    Fail,
}

impl CheckStatus {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Ok => "doctor.status.ok",
            Self::Warn => "doctor.status.warn",
            Self::Fail => "doctor.status.fail",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorCheck {
    pub id: String,
    pub label_key: String,
    pub status: CheckStatus,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DoctorReport {
    pub checks: Vec<DoctorCheck>,
    pub ok: usize,
    pub warnings: usize,
    pub failures: usize,
}

pub fn run(paths: &DataPaths) -> Result<DoctorReport> {
    let mut checks = Vec::new();

    checks.push(runtime_check(paths));
    let snapshot = hardware::load_snapshot(paths)?;
    checks.push(gpu_check(snapshot.as_ref()));
    checks.push(dlss5_check(snapshot.as_ref()));
    checks.push(community_runtime_check(paths));
    checks.push(catalog_check());
    checks.push(providers_check(paths));
    checks.push(transaction_check(paths));
    checks.push(presentmon_check(paths));

    let ok = checks
        .iter()
        .filter(|check| check.status == CheckStatus::Ok)
        .count();
    let warnings = checks
        .iter()
        .filter(|check| check.status == CheckStatus::Warn)
        .count();
    let failures = checks
        .iter()
        .filter(|check| check.status == CheckStatus::Fail)
        .count();
    Ok(DoctorReport {
        checks,
        ok,
        warnings,
        failures,
    })
}

fn runtime_check(paths: &DataPaths) -> DoctorCheck {
    let probe = paths.root().join(".write-probe");
    let writeable = std::fs::write(&probe, b"probe").is_ok();
    let _ = std::fs::remove_file(&probe);
    let status = if cfg!(windows) && writeable {
        CheckStatus::Ok
    } else {
        CheckStatus::Fail
    };
    DoctorCheck {
        id: "runtime".into(),
        label_key: "doctor.check.runtime".into(),
        status,
        detail: format!(
            "{}; data directory {} is {}",
            std::env::consts::OS,
            paths.root().display(),
            if writeable {
                "writable"
            } else {
                "not writable"
            }
        ),
    }
}

fn gpu_check(snapshot: Option<&hardware::HardwareSnapshot>) -> DoctorCheck {
    let Some(snapshot) = snapshot else {
        return DoctorCheck {
            id: "gpu".into(),
            label_key: "doctor.check.gpu".into(),
            status: CheckStatus::Warn,
            detail: "no hardware snapshot; run 'neuralbridge hw detect'".into(),
        };
    };
    let Some(gpu) = snapshot.primary_gpu() else {
        return DoctorCheck {
            id: "gpu".into(),
            label_key: "doctor.check.gpu".into(),
            status: CheckStatus::Fail,
            detail: "no NVIDIA GPU in the snapshot".into(),
        };
    };
    DoctorCheck {
        id: "gpu".into(),
        label_key: "doctor.check.gpu".into(),
        status: CheckStatus::Ok,
        detail: format!(
            "{} ({}, driver {})",
            gpu.name,
            gpu.sm.as_deref().unwrap_or("unknown SM"),
            gpu.driver_version
        ),
    }
}

fn dlss5_check(snapshot: Option<&hardware::HardwareSnapshot>) -> DoctorCheck {
    let Some(snapshot) = snapshot else {
        return DoctorCheck {
            id: "dlss5".into(),
            label_key: "doctor.check.dlss5".into(),
            status: CheckStatus::Warn,
            detail: "hardware snapshot required for a compatibility verdict".into(),
        };
    };
    match compat::evaluate_feature(snapshot, "dlss5_nr") {
        Some(result) if result.status == SupportStatus::Supported => DoctorCheck {
            id: "dlss5".into(),
            label_key: "doctor.check.dlss5".into(),
            status: CheckStatus::Ok,
            detail: "official DLSS 5 NR requirements are satisfied".into(),
        },
        Some(result) => DoctorCheck {
            id: "dlss5".into(),
            label_key: "doctor.check.dlss5".into(),
            status: CheckStatus::Warn,
            detail: result.reasons.join("; "),
        },
        None => DoctorCheck {
            id: "dlss5".into(),
            label_key: "doctor.check.dlss5".into(),
            status: CheckStatus::Warn,
            detail: "compatibility rule missing".into(),
        },
    }
}

fn catalog_check() -> DoctorCheck {
    match ResourceCatalog::embedded() {
        Ok(catalog) => DoctorCheck {
            id: "catalog".into(),
            label_key: "doctor.check.catalog".into(),
            status: CheckStatus::Ok,
            detail: format!(
                "{} resources; all entries validated and pinned where downloadable",
                catalog.resources.len()
            ),
        },
        Err(error) => DoctorCheck {
            id: "catalog".into(),
            label_key: "doctor.check.catalog".into(),
            status: CheckStatus::Fail,
            detail: error.message().to_string(),
        },
    }
}

fn providers_check(paths: &DataPaths) -> DoctorCheck {
    let state = match ProviderState::load(paths) {
        Ok(state) => state,
        Err(error) => {
            return DoctorCheck {
                id: "providers".into(),
                label_key: "doctor.check.providers".into(),
                status: CheckStatus::Fail,
                detail: error.message().to_string(),
            };
        }
    };
    if state.providers.is_empty() {
        return DoctorCheck {
            id: "providers".into(),
            label_key: "doctor.check.providers".into(),
            status: CheckStatus::Warn,
            detail: "no Providers installed; run 'neuralbridge providers install <id>'".into(),
        };
    }
    let manager = ProviderManager::new(paths.clone());
    let mut failures = Vec::new();
    for installed in &state.providers {
        match manager.health(&installed.id) {
            Ok(health) if health.ok => {}
            Ok(health) => failures.push(format!(
                "{}: failed checks {}",
                installed.id,
                health
                    .checks
                    .iter()
                    .filter(|check| !check.ok)
                    .map(|check| check.name.as_str())
                    .collect::<Vec<_>>()
                    .join(", ")
            )),
            Err(error) => failures.push(format!("{}: {}", installed.id, error.message())),
        }
    }
    DoctorCheck {
        id: "providers".into(),
        label_key: "doctor.check.providers".into(),
        status: if failures.is_empty() {
            CheckStatus::Ok
        } else {
            CheckStatus::Fail
        },
        detail: if failures.is_empty() {
            format!("{} installed Provider(s) healthy", state.providers.len())
        } else {
            failures.join("; ")
        },
    }
}

fn transaction_check(paths: &DataPaths) -> DoctorCheck {
    let service = TransactionService::new(paths.clone());
    match service.recoverable() {
        Ok(pending) if pending.is_empty() => DoctorCheck {
            id: "transactions".into(),
            label_key: "doctor.check.transactions".into(),
            status: CheckStatus::Ok,
            detail: "no interrupted transactions".into(),
        },
        Ok(pending) => DoctorCheck {
            id: "transactions".into(),
            label_key: "doctor.check.transactions".into(),
            status: CheckStatus::Fail,
            detail: format!(
                "{} transaction(s) require recovery; run 'neuralbridge transactions recover'",
                pending.len()
            ),
        },
        Err(error) => DoctorCheck {
            id: "transactions".into(),
            label_key: "doctor.check.transactions".into(),
            status: CheckStatus::Fail,
            detail: error.message().to_string(),
        },
    }
}

fn presentmon_check(paths: &DataPaths) -> DoctorCheck {
    match perf::find_presentmon(paths) {
        Some(path) => DoctorCheck {
            id: "presentmon".into(),
            label_key: "doctor.check.presentmon".into(),
            status: CheckStatus::Ok,
            detail: path.display().to_string(),
        },
        None => DoctorCheck {
            id: "presentmon".into(),
            label_key: "doctor.check.presentmon".into(),
            status: CheckStatus::Warn,
            detail: "PresentMon not installed; run 'neuralbridge providers install presentmon'"
                .into(),
        },
    }
}

fn community_runtime_check(paths: &DataPaths) -> DoctorCheck {
    let state = ProviderState::load(paths).unwrap_or_else(|_| ProviderState::empty());
    let Some(installed) = state.find("optiscaler-dlssnr") else {
        return DoctorCheck {
            id: "community_nr".into(),
            label_key: "doctor.check.communityNr".into(),
            status: CheckStatus::Ok,
            detail: "no community DLSS-NR runtime installed".into(),
        };
    };
    let healthy = ProviderManager::new(paths.clone())
        .health("optiscaler-dlssnr")
        .map(|health| health.ok)
        .unwrap_or(false);
    DoctorCheck {
        id: "community_nr".into(),
        label_key: "doctor.check.communityNr".into(),
        status: if healthy {
            CheckStatus::Warn
        } else {
            CheckStatus::Fail
        },
        detail: if healthy {
            format!(
                "OptiScaler DLSS-NR {} with user-supplied runtime is healthy; unofficial community path, NVIDIA license restricts modification and redistribution",
                installed.version
            )
        } else {
            "OptiScaler DLSS-NR is installed but health checks failed".to_string()
        },
    }
}
