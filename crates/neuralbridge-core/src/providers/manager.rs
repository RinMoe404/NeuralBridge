use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use chrono::Utc;
use tokio_util::sync::CancellationToken;

use crate::config::DataPaths;
use crate::deploy::{DeploymentPlan, DeploymentRequest, validate_game_target};
use crate::error::{NbError, Result, codes};
use crate::games::GameInfo;
use crate::hardware;
use crate::providers::{
    ProviderCapability, ProviderCompatibility, ProviderHealth, ProviderInstallation,
    ProviderManifest, ProviderResourceRef, ProviderState, ProviderStatus, adapter_for,
    manifest_error,
};
use crate::resources::{InstallOptions, Progress, ResourceCatalog, ResourceStore, no_progress};

pub struct ProviderInstallRequest {
    pub source_overrides: BTreeMap<String, String>,
    pub progress: Progress,
    pub cancellation: CancellationToken,
    pub reinstall: bool,
}

impl Default for ProviderInstallRequest {
    fn default() -> Self {
        Self {
            source_overrides: BTreeMap::new(),
            progress: no_progress(),
            cancellation: CancellationToken::new(),
            reinstall: false,
        }
    }
}

pub struct ProviderListOutcome {
    pub providers: Vec<ProviderStatus>,
    pub warnings: Vec<String>,
}

pub struct ProviderManager {
    paths: DataPaths,
}

impl ProviderManager {
    pub fn new(paths: DataPaths) -> Self {
        Self { paths }
    }

    pub fn paths(&self) -> &DataPaths {
        &self.paths
    }

    pub fn manifests(&self) -> Result<ProviderListOutcome> {
        let catalog = ResourceCatalog::embedded()?;
        let mut manifests = ProviderManifest::embedded()?;
        let mut warnings = Vec::new();
        let external_dir = self.paths.providers_dir();
        if external_dir.is_dir() {
            for entry in std::fs::read_dir(&external_dir)
                .map_err(|e| NbError::io(format!("read {}", external_dir.display()), e))?
                .flatten()
            {
                let path = entry.path();
                if path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                match crate::util::read_json::<ProviderManifest>(&path) {
                    Ok(manifest) => match manifest.validate(&catalog) {
                        Ok(()) => {
                            if manifests.iter().any(|existing| existing.id == manifest.id) {
                                warnings.push(format!(
                                    "external provider {} is shadowed by a built-in provider",
                                    manifest.id
                                ));
                            } else {
                                manifests.push(manifest);
                            }
                        }
                        Err(error) => {
                            warnings.push(format!("{}: {}", path.display(), error.message()))
                        }
                    },
                    Err(error) => warnings.push(format!("{}: {}", path.display(), error.message())),
                }
            }
        }
        manifests.sort_by(|a, b| a.id.cmp(&b.id));

        let state = ProviderState::load(&self.paths)?;
        let snapshot = hardware::load_snapshot(&self.paths)?;
        let providers = manifests
            .into_iter()
            .map(|manifest| {
                let installed = state.find(&manifest.id).cloned();
                let adapter_available = adapter_for(&manifest.id).is_some();
                let compatibility = match &snapshot {
                    Some(snapshot) => manifest.compatibility(snapshot),
                    None => ProviderCompatibility {
                        compatible: manifest.supported_architectures.is_empty(),
                        reasons: vec![
                            "no hardware snapshot; run 'neuralbridge hw detect'".to_string(),
                        ],
                    },
                };
                ProviderStatus {
                    manifest,
                    installed,
                    adapter_available,
                    compatibility,
                }
            })
            .collect();
        Ok(ProviderListOutcome {
            providers,
            warnings,
        })
    }

    pub fn manifest(&self, id: &str) -> Result<ProviderManifest> {
        let outcome = self.manifests()?;
        outcome
            .providers
            .into_iter()
            .find(|status| status.manifest.id.eq_ignore_ascii_case(id))
            .map(|status| status.manifest)
            .ok_or_else(|| NbError::not_found(codes::PROVIDER_NOT_FOUND, "provider", id))
    }

    pub fn find_installation(&self, id: &str) -> Result<Option<ProviderInstallation>> {
        Ok(ProviderState::load(&self.paths)?.find(id).cloned())
    }

    pub async fn install(
        &self,
        id: &str,
        request: &ProviderInstallRequest,
    ) -> Result<ProviderInstallation> {
        let manifest = self.manifest(id)?;
        manifest.validate(&ResourceCatalog::embedded()?)?;
        let adapter = adapter_for(&manifest.id).ok_or_else(|| {
            NbError::new(
                codes::PROVIDER_MANIFEST_INVALID,
                format!("provider {} has no compiled adapter", manifest.id),
            )
            .with_detail("id", manifest.id.as_str())
            .with_detail(
                "detail",
                "external manifests cannot be installed without an adapter",
            )
        })?;
        self.ensure_compatible(&manifest)?;

        let state = ProviderState::load(&self.paths)?;
        if let Some(existing) = state.find(&manifest.id)
            && existing.version == manifest.version
            && !request.reinstall
        {
            return Ok(existing.clone());
        }

        let catalog = ResourceCatalog::embedded()?;
        let store = ResourceStore::new(self.paths.clone());
        let mut installed_resources = Vec::new();
        for reference in &manifest.resources {
            let entry = catalog.get(&reference.id)?;
            if entry.version != reference.version {
                return Err(manifest_error(
                    &manifest.id,
                    &format!("resource version drift for {}", reference.id),
                ));
            }
            if let Some(existing) = store.find(&reference.id)?
                && existing.version == reference.version
            {
                installed_resources.push(existing);
                continue;
            }
            let options = InstallOptions {
                local_file: None,
                expected_sha256: None,
                source_override: request.source_overrides.get(&reference.id).cloned(),
                progress: request.progress.clone(),
                cancellation: request.cancellation.clone(),
            };
            installed_resources.push(store.install(entry, &options).await?);
        }

        let install_dir = self
            .paths
            .provider_install_root()
            .join(&manifest.id)
            .join(&manifest.version);
        if install_dir.exists() {
            std::fs::remove_dir_all(&install_dir)
                .map_err(|e| NbError::io(format!("remove {}", install_dir.display()), e))?;
        }
        std::fs::create_dir_all(&install_dir)
            .map_err(|e| NbError::io(format!("create {}", install_dir.display()), e))?;

        if let Err(error) = adapter.install(&install_dir, &installed_resources) {
            let _ = std::fs::remove_dir_all(&install_dir);
            return Err(error);
        }

        let installation = ProviderInstallation {
            id: manifest.id.clone(),
            name: manifest.name.clone(),
            version: manifest.version.clone(),
            install_dir,
            installed_at: Utc::now(),
            manifest_sha256: manifest.manifest_sha256()?,
            resources: manifest
                .resources
                .iter()
                .map(|reference| ProviderResourceRef {
                    id: reference.id.clone(),
                    version: reference.version.clone(),
                })
                .collect(),
        };

        let mut state = ProviderState::load(&self.paths)?;
        state
            .providers
            .retain(|existing| !existing.id.eq_ignore_ascii_case(&manifest.id));
        state.providers.push(installation.clone());
        state.save(&self.paths)?;
        Ok(installation)
    }

    fn ensure_compatible(&self, manifest: &ProviderManifest) -> Result<()> {
        let Some(snapshot) = hardware::load_snapshot(&self.paths)? else {
            if manifest.supported_architectures.is_empty() {
                return Ok(());
            }
            return Err(NbError::new(
                codes::PROVIDER_UNSUPPORTED_HOST,
                "no hardware snapshot is available",
            )
            .with_detail("id", manifest.id.as_str())
            .with_detail("detail", "run 'neuralbridge hw detect' first"));
        };
        let compatibility = manifest.compatibility(&snapshot);
        if compatibility.compatible {
            return Ok(());
        }
        Err(NbError::new(
            codes::PROVIDER_UNSUPPORTED_HOST,
            format!("provider {} is not compatible with this host", manifest.id),
        )
        .with_detail("id", manifest.id.as_str())
        .with_detail("detail", compatibility.reasons.join("; ")))
    }

    pub fn health(&self, id: &str) -> Result<ProviderHealth> {
        let manifest = self.manifest(id)?;
        let installation = self.find_installation(id)?.ok_or_else(|| {
            NbError::new(
                codes::PROVIDER_NOT_INSTALLED,
                format!("provider {id} is not installed"),
            )
            .with_detail("id", id)
        })?;
        let Some(adapter) = adapter_for(&installation.id) else {
            return Ok(ProviderHealth {
                provider_id: installation.id,
                version: installation.version,
                ok: false,
                checks: vec![crate::providers::HealthCheck {
                    name: "adapter".to_string(),
                    ok: false,
                    detail: "no compiled adapter for this manifest".to_string(),
                }],
            });
        };
        let mut health = adapter.health(&installation);
        let manifest_hash = manifest.manifest_sha256()?;
        let drift = manifest_hash != installation.manifest_sha256;
        health.checks.push(crate::providers::HealthCheck {
            name: "manifest".to_string(),
            ok: !drift,
            detail: if drift {
                "installed manifest differs from the catalog manifest; reinstall the provider"
                    .to_string()
            } else {
                "manifest hash matches".to_string()
            },
        });
        health.ok = health.checks.iter().all(|check| check.ok);
        Ok(health)
    }

    pub fn plan_deployment(
        &self,
        id: &str,
        game: &GameInfo,
        request: &DeploymentRequest,
    ) -> Result<DeploymentPlan> {
        let manifest = self.manifest(id)?;
        if !manifest.supports_capability(ProviderCapability::Deploy) {
            return Err(NbError::new(
                codes::PROVIDER_HEALTH_FAILED,
                format!("provider {} does not support deployment", manifest.id),
            )
            .with_detail("id", manifest.id.as_str())
            .with_detail("detail", "capability not declared"));
        }
        let installation = self.find_installation(id)?.ok_or_else(|| {
            NbError::new(
                codes::PROVIDER_NOT_INSTALLED,
                format!("provider {id} is not installed"),
            )
            .with_detail("id", id)
        })?;
        let adapter = adapter_for(&installation.id).ok_or_else(|| {
            NbError::new(
                codes::PROVIDER_HEALTH_FAILED,
                format!("provider {} has no compiled adapter", installation.id),
            )
            .with_detail("id", installation.id.as_str())
            .with_detail("detail", "adapter is unavailable")
        })?;
        adapter.plan(&installation, game, request)
    }

    pub fn remove(&self, id: &str) -> Result<Option<ProviderInstallation>> {
        let mut state = ProviderState::load(&self.paths)?;
        let Some(installation) = state.find(id).cloned() else {
            return Ok(None);
        };
        let provider_root = self.paths.provider_install_root().join(&installation.id);
        if provider_root.exists() {
            std::fs::remove_dir_all(&provider_root)
                .map_err(|e| NbError::io(format!("remove {}", provider_root.display()), e))?;
        }
        state
            .providers
            .retain(|existing| !existing.id.eq_ignore_ascii_case(id));
        state.save(&self.paths)?;
        Ok(Some(installation))
    }

    pub fn resource_referenced(&self, resource_id: &str) -> Result<Option<String>> {
        let state = ProviderState::load(&self.paths)?;
        for installation in state.providers {
            if installation
                .resources
                .iter()
                .any(|resource| resource.id.eq_ignore_ascii_case(resource_id))
            {
                return Ok(Some(installation.id));
            }
        }
        Ok(None)
    }

    pub fn install_dir(&self, id: &str, version: &str) -> PathBuf {
        self.paths.provider_install_root().join(id).join(version)
    }

    pub fn validate_game(
        &self,
        game: &GameInfo,
        config: &crate::config::NeuralBridgeConfig,
    ) -> Result<()> {
        validate_game_target(game, config)
    }

    #[allow(dead_code)]
    fn install_dir_hint(&self, path: &Path) -> String {
        path.display().to_string()
    }
}
