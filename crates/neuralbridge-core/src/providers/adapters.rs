use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::deploy::{DeploymentPlan, DeploymentRequest, FileOperationKind, PlannedOperation};
use crate::error::{NbError, Result, codes};
use crate::games::GameInfo;
use crate::providers::{ProviderHealth, ProviderInstallation};
use crate::resources::InstalledResource;
use crate::util::sha256_file;

use super::fs_util::{
    binary_health, check, cleanup_optiscaler_log, copy_tree, file_name, find_named, not_a_deployer,
    render_ini,
};

pub trait ProviderAdapter: Send + Sync {
    fn install(&self, install_dir: &Path, resources: &[InstalledResource]) -> Result<()>;
    fn health(&self, installation: &ProviderInstallation) -> ProviderHealth;
    fn plan(
        &self,
        installation: &ProviderInstallation,
        game: &GameInfo,
        request: &DeploymentRequest,
    ) -> Result<DeploymentPlan>;

    /// Remove Provider-owned diagnostic artifacts after a successful rollback.
    fn cleanup_after_rollback(&self, _game_root: &Path) -> Vec<String> {
        Vec::new()
    }
}

pub fn adapter_for(id: &str) -> Option<&'static dyn ProviderAdapter> {
    match id {
        "optiscaler" => Some(&OPTISCALER),
        "optiscaler-dlssnr" => Some(&super::dlssnr_adapter::OPTISCALER_DLSSNR),
        "presentmon" => Some(&PRESENTMON),
        "reshade" => Some(&RESHADE),
        _ => None,
    }
}

static OPTISCALER: OptiScalerAdapter = OptiScalerAdapter;
static PRESENTMON: PresentMonAdapter = PresentMonAdapter;
static RESHADE: ReShadeAdapter = ReShadeAdapter;

struct OptiScalerAdapter;
struct PresentMonAdapter;
struct ReShadeAdapter;

impl ProviderAdapter for PresentMonAdapter {
    fn install(&self, install_dir: &Path, resources: &[InstalledResource]) -> Result<()> {
        install_resources(install_dir, resources)
    }

    fn health(&self, installation: &ProviderInstallation) -> ProviderHealth {
        binary_health(
            &installation.id,
            &installation.version,
            &installation.install_dir,
            "presentmonBinary",
            |path| {
                let name = file_name(path).to_ascii_lowercase();
                name.starts_with("presentmon") && name.ends_with(".exe")
            },
        )
    }

    fn plan(
        &self,
        installation: &ProviderInstallation,
        _game: &GameInfo,
        _request: &DeploymentRequest,
    ) -> Result<DeploymentPlan> {
        Err(not_a_deployer(&installation.id))
    }
}

impl ProviderAdapter for ReShadeAdapter {
    fn install(&self, install_dir: &Path, resources: &[InstalledResource]) -> Result<()> {
        install_resources(install_dir, resources)
    }

    fn health(&self, installation: &ProviderInstallation) -> ProviderHealth {
        binary_health(
            &installation.id,
            &installation.version,
            &installation.install_dir,
            "reshadeSetup",
            |path| {
                let name = file_name(path).to_ascii_lowercase();
                name.starts_with("reshade_setup") && name.ends_with(".exe")
            },
        )
    }

    fn plan(
        &self,
        installation: &ProviderInstallation,
        _game: &GameInfo,
        _request: &DeploymentRequest,
    ) -> Result<DeploymentPlan> {
        Err(not_a_deployer(&installation.id))
    }
}

impl ProviderAdapter for OptiScalerAdapter {
    fn install(&self, install_dir: &Path, resources: &[InstalledResource]) -> Result<()> {
        install_resources(install_dir, resources)?;
        let required = find_named(install_dir, |name| {
            name.eq_ignore_ascii_case("OptiScaler.dll")
        });
        if required.is_none() {
            return Err(NbError::new(
                codes::PROVIDER_HEALTH_FAILED,
                "OptiScaler archive does not contain OptiScaler.dll",
            )
            .with_detail("id", "optiscaler")
            .with_detail(
                "detail",
                "OptiScaler.dll is missing from the installed archive",
            ));
        }
        Ok(())
    }

    fn health(&self, installation: &ProviderInstallation) -> ProviderHealth {
        let library = find_named(&installation.install_dir, |name| {
            name.eq_ignore_ascii_case("OptiScaler.dll")
        });
        let config = find_named(&installation.install_dir, |name| {
            name.eq_ignore_ascii_case("OptiScaler.ini")
        });
        let checks = vec![
            check("mainLibrary", library.as_deref(), "OptiScaler.dll"),
            check("baseConfig", config.as_deref(), "OptiScaler.ini"),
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
        let library = find_named(&installation.install_dir, |name| {
            name.eq_ignore_ascii_case("OptiScaler.dll")
        })
        .ok_or_else(|| {
            NbError::new(
                codes::PROVIDER_HEALTH_FAILED,
                "OptiScaler.dll is missing from the provider installation",
            )
            .with_detail("id", installation.id.as_str())
            .with_detail("detail", "run 'neuralbridge providers health optiscaler'")
        })?;

        let mut warnings = Vec::new();
        let mut conflicts = Vec::new();
        let deployment_root = game
            .executable
            .as_deref()
            .and_then(|path| path.parent())
            .map(PathBuf::from)
            .unwrap_or_else(|| game.install_dir.clone());
        if game.executable.is_none() {
            warnings
                .push("game executable is unknown; deploying next to the install root".to_string());
        }
        let supported_apis = ["dx11", "dx12", "vulkan"];
        let known_apis: Vec<&str> = game
            .render_apis
            .iter()
            .map(|api| match api {
                crate::games::RenderApi::Dx11 => "dx11",
                crate::games::RenderApi::Dx12 => "dx12",
                crate::games::RenderApi::Vulkan => "vulkan",
                crate::games::RenderApi::Dx9 => "dx9",
                crate::games::RenderApi::OpenGl => "opengl",
                crate::games::RenderApi::Unknown => "unknown",
            })
            .collect();
        if known_apis.iter().all(|api| *api == "unknown") {
            warnings.push(
                "render API could not be determined; deployment continues but is unverified"
                    .to_string(),
            );
        } else if !known_apis.iter().any(|api| supported_apis.contains(api)) {
            conflicts.push(format!("unsupported render API: {}", known_apis.join(", ")));
        }
        if game.anticheat.is_some() {
            warnings.push("target is anti-cheat protected; apply will refuse".to_string());
        }

        const CANDIDATES: [&str; 6] = [
            "dxgi.dll",
            "winmm.dll",
            "dbghelp.dll",
            "winhttp.dll",
            "wininet.dll",
            "version.dll",
        ];
        let proxy = match request.proxy_dll.as_deref() {
            Some(explicit) => {
                if !CANDIDATES.contains(&explicit) {
                    conflicts.push(format!("unsupported proxy name: {explicit}"));
                }
                if deployment_root.join(explicit).exists() {
                    conflicts.push(format!("proxy target already exists: {explicit}"));
                }
                Some(explicit.to_string())
            }
            None => {
                let free = CANDIDATES
                    .iter()
                    .find(|candidate| !deployment_root.join(candidate).exists())
                    .map(|candidate| candidate.to_string());
                if free.is_none() {
                    conflicts.push("no free proxy DLL name is available".to_string());
                }
                free
            }
        };

        let mut settings: BTreeMap<String, String> = BTreeMap::new();
        settings.insert("Upscalers.Dx11Upscaler".into(), "dlss".into());
        settings.insert("Upscalers.Dx12Upscaler".into(), "dlss".into());
        settings.insert("Upscalers.VulkanUpscaler".into(), "dlss".into());
        settings.insert("Log.LogToFile".into(), "true".into());
        for (key, value) in &request.settings {
            if key.contains(['\n', '\r']) || value.contains(['\n', '\r']) {
                conflicts.push(format!("invalid INI setting: {key}"));
                continue;
            }
            settings.insert(key.clone(), value.clone());
        }
        let ini = render_ini(&settings);

        let ini_path = deployment_root.join("OptiScaler.ini");
        let ini_operation = if ini_path.exists() {
            PlannedOperation {
                kind: FileOperationKind::Replace,
                relative_target: "OptiScaler.ini".to_string(),
                source_file: None,
                inline_content: Some(ini),
                expected_existing_sha256: Some(sha256_file(&ini_path)?),
                description: "replace OptiScaler configuration".to_string(),
            }
        } else {
            PlannedOperation {
                kind: FileOperationKind::Write,
                relative_target: "OptiScaler.ini".to_string(),
                source_file: None,
                inline_content: Some(ini),
                expected_existing_sha256: None,
                description: "write OptiScaler configuration".to_string(),
            }
        };

        let mut operations = Vec::new();
        if let Some(proxy) = &proxy {
            operations.push(PlannedOperation {
                kind: FileOperationKind::Write,
                relative_target: proxy.clone(),
                source_file: Some(library),
                inline_content: None,
                expected_existing_sha256: None,
                description: format!("install proxy DLL as {proxy}"),
            });
        }
        operations.push(ini_operation);

        Ok(DeploymentPlan {
            game_id: game.id.clone(),
            game_name: game.name.clone(),
            game_root: deployment_root,
            provider_id: installation.id.clone(),
            provider_version: installation.version.clone(),
            injection_method: "proxy-dll".to_string(),
            proxy_dll: proxy,
            operations,
            conflicts,
            warnings,
        })
    }
    fn cleanup_after_rollback(&self, game_root: &Path) -> Vec<String> {
        cleanup_optiscaler_log(game_root)
    }
}

fn install_resources(install_dir: &Path, resources: &[InstalledResource]) -> Result<()> {
    for resource in resources {
        let target = install_dir.join("resources").join(&resource.id);
        copy_tree(&resource.content_dir, &target)?;
    }
    Ok(())
}
