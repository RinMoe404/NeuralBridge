use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use serde_json::Value;
use tokio_util::sync::CancellationToken;

use crate::config::{ConfigStore, DataPaths};
use crate::error::{NbError, Result, codes};
use crate::jobs::{JobFailure, JobState, JobStore};
use crate::resources::{InstallOptions, Progress, ResourceCatalog, ResourceStore};

/// Worker entry used by the hidden `__job-worker` command.
pub async fn run_worker(id: &str, paths: DataPaths) -> Result<()> {
    let store = JobStore::new(paths.clone());
    let mut record = store.load(id)?;
    if record.state == JobState::Cancelled || record.state.is_finished() {
        return Ok(());
    }

    record.state = JobState::Running;
    record.started_at = Some(chrono::Utc::now());
    record.worker_pid = Some(std::process::id());
    if store.is_cancel_requested(id) {
        record.cancel_requested = true;
    }
    store.save(&record)?;

    let cancellation = CancellationToken::new();
    let monitor = {
        let store = store.clone();
        let id = id.to_string();
        let token = cancellation.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
                if store.is_cancel_requested(&id) {
                    token.cancel();
                    break;
                }
            }
        })
    };

    let result = execute(
        &store,
        id,
        &record.kind,
        &record.params,
        paths,
        cancellation.clone(),
    )
    .await;
    monitor.abort();
    store.clear_cancel(id);

    match result {
        Ok(value) => {
            store.update(id, |job| {
                job.state = JobState::Completed;
                job.finished_at = Some(chrono::Utc::now());
                job.result = Some(value);
                job.error = None;
                job.progress.downloaded = job.progress.total.unwrap_or(job.progress.downloaded);
            })?;
            Ok(())
        }
        Err(error) => {
            let cancelled = cancellation.is_cancelled() || error.code() == codes::JOB_CANCELLED;
            store.update(id, |job| {
                job.state = if cancelled {
                    JobState::Cancelled
                } else {
                    JobState::Failed
                };
                job.finished_at = Some(chrono::Utc::now());
                job.error = Some(JobFailure {
                    code: error.code().to_string(),
                    message: error.message().to_string(),
                    details: Value::Object(error.details().clone()),
                });
            })?;
            Err(error)
        }
    }
}

async fn execute(
    store: &JobStore,
    id: &str,
    kind: &str,
    params: &Value,
    paths: DataPaths,
    cancellation: CancellationToken,
) -> Result<Value> {
    match kind {
        "resource_install" => resource_install(store, id, params, paths, cancellation).await,
        "provider_install" => provider_install(store, id, params, paths, cancellation).await,
        "deployment_apply" => deployment_apply(params, paths, cancellation).await,
        other => Err(
            NbError::new(codes::JOB_FAILED, format!("unsupported job kind: {other}"))
                .with_detail("kind", other),
        ),
    }
}

async fn resource_install(
    store: &JobStore,
    id: &str,
    params: &Value,
    paths: DataPaths,
    cancellation: CancellationToken,
) -> Result<Value> {
    let resource_id = params
        .get("resourceId")
        .and_then(Value::as_str)
        .ok_or_else(|| NbError::missing_argument("resourceId"))?;
    let catalog = ResourceCatalog::embedded()?;
    let entry = catalog.get(resource_id)?;
    let local_file = params
        .get("localFile")
        .and_then(Value::as_str)
        .map(std::path::PathBuf::from);
    let expected_sha256 = params
        .get("sha256")
        .and_then(Value::as_str)
        .map(str::to_string);
    let source_override = params
        .get("sourceOverride")
        .and_then(Value::as_str)
        .map(str::to_string);
    let options = InstallOptions {
        local_file,
        expected_sha256,
        source_override,
        progress: job_progress(store, id),
        cancellation,
    };
    let store_resources = ResourceStore::new(paths);
    let record = store_resources.install(entry, &options).await?;
    serde_json::to_value(record).map_err(|e| NbError::json("serialize installed resource", e))
}

async fn provider_install(
    store: &JobStore,
    id: &str,
    params: &Value,
    paths: DataPaths,
    cancellation: CancellationToken,
) -> Result<Value> {
    let provider_id = params
        .get("providerId")
        .and_then(Value::as_str)
        .ok_or_else(|| NbError::missing_argument("providerId"))?;
    let reinstall = params
        .get("reinstall")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let config = ConfigStore::new(paths.clone()).load()?;
    let manager = crate::providers::ProviderManager::new(paths);
    let request = crate::providers::ProviderInstallRequest {
        source_overrides: config.source_overrides,
        progress: job_progress(store, id),
        cancellation,
        reinstall,
    };
    let installation = manager.install(provider_id, &request).await?;
    serde_json::to_value(installation)
        .map_err(|e| NbError::json("serialize provider installation", e))
}

async fn deployment_apply(
    params: &Value,
    paths: DataPaths,
    cancellation: CancellationToken,
) -> Result<Value> {
    if cancellation.is_cancelled() {
        return Err(NbError::new(codes::JOB_CANCELLED, "job cancelled"));
    }
    let game_id = params
        .get("gameId")
        .and_then(Value::as_str)
        .ok_or_else(|| NbError::missing_argument("gameId"))?;
    let provider_id = params
        .get("providerId")
        .and_then(Value::as_str)
        .ok_or_else(|| NbError::missing_argument("providerId"))?;
    let confirmed = params
        .get("confirmed")
        .and_then(Value::as_bool)
        .unwrap_or(false);
    let proxy = params
        .get("proxy")
        .and_then(Value::as_str)
        .map(str::to_string);
    let config = ConfigStore::new(paths.clone()).load()?;
    let index = crate::games::load_index(&paths)?
        .ok_or_else(|| NbError::new(codes::GAME_NOT_FOUND, "no game index; run games scan"))?;
    let game = index.get_or_err(game_id)?.clone();
    let manager = crate::providers::ProviderManager::new(paths.clone());
    let plan = manager.plan_deployment(
        provider_id,
        &game,
        &crate::deploy::DeploymentRequest {
            proxy_dll: proxy,
            settings: Default::default(),
        },
    )?;
    let service = crate::deploy::DeploymentService::new(paths);
    let record = service.apply(&plan, &game, &config, confirmed)?;
    serde_json::to_value(record).map_err(|e| NbError::json("serialize deployment", e))
}

fn job_progress(store: &JobStore, id: &str) -> Progress {
    let store = store.clone();
    let id = id.to_string();
    let last = Arc::new(AtomicU64::new(u64::MAX));
    Arc::new(move |downloaded, total| {
        let percent = total
            .filter(|total| *total > 0)
            .map(|total| downloaded.saturating_mul(100) / total)
            .unwrap_or(0);
        let bucket = percent / 5;
        if last.swap(bucket, Ordering::Relaxed) == bucket {
            return;
        }
        let _ = store.update(&id, |job| {
            job.progress.downloaded = downloaded;
            job.progress.total = total;
        });
    })
}
