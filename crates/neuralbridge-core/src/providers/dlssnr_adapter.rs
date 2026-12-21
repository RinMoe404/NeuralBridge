use std::path::{Path, PathBuf};

use super::dlssnr_support::{
    check, find_runtime, push_checked_file, set_ini_value, write_operation,
};
use crate::deploy::{DeploymentPlan, DeploymentRequest, FileOperationKind, PlannedOperation};
use crate::error::{NbError, Result, codes};
use crate::games::GameInfo;
use crate::providers::{HealthCheck, ProviderAdapter, ProviderHealth, ProviderInstallation};
use crate::resources::InstalledResource;
use crate::util::sha256_file;

pub(super) struct OptiScalerDlssNrAdapter;
pub(super) static OPTISCALER_DLSSNR: OptiScalerDlssNrAdapter = OptiScalerDlssNrAdapter;

const TOOL_RESOURCE: &str = "optiscaler-dlssnr";
const RUNTIME_RESOURCE: &str = "community-dlssnr-runtime-310916";
const PROXY_CANDIDATES: [&str; 6] = [
    "dxgi.dll",
    "winmm.dll",
    "dbghelp.dll",
    "winhttp.dll",
    "wininet.dll",
    "version.dll",
];

impl ProviderAdapter for OptiScalerDlssNrAdapter {
    fn install(&self, install_dir: &Path, resources: &[InstalledResource]) -> Result<()> {
        for resource in resources {
            let target = install_dir.join("resources").join(&resource.id);
            super::fs_util::copy_tree(&resource.content_dir, &target)?;
        }
        let base = install_dir.join("resources").join(TOOL_RESOURCE);
        let runtime = install_dir.join("resources").join(RUNTIME_RESOURCE);
        for required in ["OptiScaler.dll", "OptiScaler.ini", "nvngx.dll_dlssnr.dll"] {
            if !base.join(required).is_file() {
                return Err(NbError::new(
                    codes::PROVIDER_HEALTH_FAILED,
                    format!("OptiScaler-DLSSNR archive does not contain {required}"),
                )
                .with_detail("id", "optiscaler-dlssnr")
                .with_detail("detail", required));
            }
        }
        if find_runtime(&runtime).is_none() {
            return Err(NbError::new(
                codes::PROVIDER_HEALTH_FAILED,
                "user-supplied nvngx_dlssnr.dll is missing from the runtime resource",
            )
            .with_detail("id", "optiscaler-dlssnr")
            .with_detail("detail", "nvngx_dlssnr.dll"));
        }
        Ok(())
    }

    fn health(&self, installation: &ProviderInstallation) -> ProviderHealth {
        let base = installation
            .install_dir
            .join("resources")
            .join(TOOL_RESOURCE);
        let runtime = installation
            .install_dir
            .join("resources")
            .join(RUNTIME_RESOURCE);
        let checks = vec![
            check(
                "mainLibrary",
                &base.join("OptiScaler.dll"),
                "OptiScaler.dll",
            ),
            check(
                "forwarder",
                &base.join("nvngx.dll_dlssnr.dll"),
                "nvngx.dll_dlssnr.dll",
            ),
            check("baseConfig", &base.join("OptiScaler.ini"), "OptiScaler.ini"),
            HealthCheck {
                name: "userRuntime".to_string(),
                ok: find_runtime(&runtime).is_some(),
                detail: find_runtime(&runtime)
                    .map(|path| path.display().to_string())
                    .unwrap_or_else(|| "nvngx_dlssnr.dll was not supplied".to_string()),
            },
        ];
        let ok = checks.iter().all(|item| item.ok);
        ProviderHealth {
            provider_id: installation.id.clone(),
            version: installation.version.clone(),
            ok,
            checks,
        }
    }

    fn plan(
        &self,
        installation: &ProviderInstallation,
        game: &GameInfo,
        request: &DeploymentRequest,
    ) -> Result<DeploymentPlan> {
        let base = installation
            .install_dir
            .join("resources")
            .join(TOOL_RESOURCE);
        let runtime_dir = installation
            .install_dir
            .join("resources")
            .join(RUNTIME_RESOURCE);
        let runtime = find_runtime(&runtime_dir).ok_or_else(|| {
            NbError::new(
                codes::PROVIDER_HEALTH_FAILED,
                "user-supplied nvngx_dlssnr.dll is missing from the provider installation",
            )
            .with_detail("id", installation.id.as_str())
            .with_detail(
                "detail",
                "install community-dlssnr-runtime-310916 with --local-file",
            )
        })?;

        let deployment_root = game
            .executable
            .as_deref()
            .and_then(|path| path.parent())
            .map(PathBuf::from)
            .unwrap_or_else(|| game.install_dir.clone());
        let mut warnings = vec![
            "community-patched nvngx_dlssnr.dll is unsigned and unofficial on RTX 20/30/40; NVIDIA's SDK license restricts modification and NeuralBridge does not distribute it".to_string(),
            "DLSS 5 Neural Rendering is not an NVIDIA-supported feature on Ada; offline single-player only".to_string(),
        ];
        let mut conflicts = Vec::new();

        if game.executable.is_none() {
            warnings
                .push("game executable is unknown; deploying next to the install root".to_string());
        }
        if game
            .render_apis
            .iter()
            .all(|api| format!("{api:?}").eq_ignore_ascii_case("unknown"))
        {
            warnings.push("render API could not be determined".to_string());
        }
        if game.dlss_files.is_empty() {
            warnings.push("game does not expose DLSS files; DLSS-NR needs an existing DLSS path for depth and motion".to_string());
        }
        if game.anticheat.is_some() {
            warnings.push("target is anti-cheat protected; apply will refuse".to_string());
        }

        let proxy = match request.proxy_dll.as_deref() {
            Some(explicit) => {
                if !PROXY_CANDIDATES.contains(&explicit) {
                    conflicts.push(format!("unsupported proxy name: {explicit}"));
                }
                if deployment_root.join(explicit).exists() {
                    conflicts.push(format!("proxy target already exists: {explicit}"));
                }
                Some(explicit.to_string())
            }
            None => {
                let free = PROXY_CANDIDATES
                    .iter()
                    .find(|candidate| !deployment_root.join(candidate).exists())
                    .map(|candidate| candidate.to_string());
                if free.is_none() {
                    conflicts.push("no free proxy DLL name is available".to_string());
                }
                free
            }
        };

        let mut settings: std::collections::BTreeMap<String, String> = Default::default();
        settings.insert("DlssNr.Enabled".into(), "true".into());
        settings.insert("Upscalers.Dx12Upscaler".into(), "dlss".into());
        settings.insert("Upscalers.Dx11Upscaler".into(), "dlss".into());
        settings.insert("Log.LogToFile".into(), "true".into());
        for (key, value) in &request.settings {
            if key.contains(['\n', '\r']) || value.contains(['\n', '\r']) {
                conflicts.push(format!("invalid INI setting: {key}"));
                continue;
            }
            settings.insert(key.clone(), value.clone());
        }
        let base_ini = std::fs::read_to_string(base.join("OptiScaler.ini")).map_err(|e| {
            NbError::io(format!("read {}", base.join("OptiScaler.ini").display()), e)
        })?;
        let mut ini = base_ini;
        for (key, value) in &settings {
            let (section, name) = key.split_once('.').unwrap_or(("OptiScaler", key));
            ini = set_ini_value(&ini, section, name, value);
        }

        let mut operations = Vec::new();
        if let Some(proxy) = &proxy {
            operations.push(write_operation(
                proxy,
                &base.join("OptiScaler.dll"),
                format!("install OptiScaler DLSS-NR proxy as {proxy}"),
            ));
        }

        for relative in ["nvngx.dll_dlssnr.dll"] {
            push_checked_file(
                &mut operations,
                &mut conflicts,
                &deployment_root,
                relative,
                &base.join(relative),
                "install DLSS-NR forwarder",
            )?;
        }
        push_checked_file(
            &mut operations,
            &mut conflicts,
            &deployment_root,
            "nvngx_dlssnr.dll",
            &runtime,
            "install user-supplied DLSS-NR runtime",
        )?;

        for directory in ["OptiScaler", "D3D12_OptiScaler", "Licenses"] {
            let source_dir = base.join(directory);
            if !source_dir.is_dir() {
                continue;
            }
            for entry in walkdir::WalkDir::new(&source_dir)
                .follow_links(false)
                .into_iter()
                .flatten()
            {
                if !entry.file_type().is_file() {
                    continue;
                }
                let relative = entry
                    .path()
                    .strip_prefix(&base)
                    .unwrap_or(entry.path())
                    .to_string_lossy()
                    .replace('\\', "/");
                push_checked_file(
                    &mut operations,
                    &mut conflicts,
                    &deployment_root,
                    &relative,
                    entry.path(),
                    "install DLSS-NR runtime component",
                )?;
            }
        }

        let ini_path = deployment_root.join("OptiScaler.ini");
        let ini_operation = if ini_path.exists() {
            PlannedOperation {
                kind: FileOperationKind::Replace,
                relative_target: "OptiScaler.ini".to_string(),
                source_file: None,
                inline_content: Some(ini),
                expected_existing_sha256: Some(sha256_file(&ini_path)?),
                description: "replace OptiScaler DLSS-NR configuration".to_string(),
            }
        } else {
            PlannedOperation {
                kind: FileOperationKind::Write,
                relative_target: "OptiScaler.ini".to_string(),
                source_file: None,
                inline_content: Some(ini),
                expected_existing_sha256: None,
                description: "write OptiScaler DLSS-NR configuration".to_string(),
            }
        };
        operations.push(ini_operation);

        Ok(DeploymentPlan {
            game_id: game.id.clone(),
            game_name: game.name.clone(),
            game_root: deployment_root,
            provider_id: installation.id.clone(),
            provider_version: installation.version.clone(),
            injection_method: "proxy-dll+dlssnr-runtime".to_string(),
            proxy_dll: proxy,
            operations,
            conflicts,
            warnings,
        })
    }

    fn cleanup_after_rollback(&self, game_root: &Path) -> Vec<String> {
        super::fs_util::cleanup_optiscaler_log(game_root)
    }
}
