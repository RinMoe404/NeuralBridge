use serde_json::json;

use neuralbridge_core::deploy::{DeploymentRequest, DeploymentService};
use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::games;
use neuralbridge_core::jobs::{JobManager, JobState};
use neuralbridge_core::providers::{ProviderManager, ProviderState};
use neuralbridge_core::resources::ResourceStore;
use neuralbridge_core::transactions::TransactionService;
use rmcp::model::CallToolResponse;

use super::{McpContext, require_confirm, response};
use crate::tools::args::{
    ConfirmArgs, DeploymentArgs, JobIdArgs, ProviderHealthArgs, ProviderInstallArgs,
    ProviderRemoveArgs, ResourceInstallArgs, ResourceRemoveArgs, RollbackArgs, TransactionIdArgs,
};

fn started_job(
    ctx: &McpContext,
    tool: &str,
    kind: &str,
    params: serde_json::Value,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let manager = JobManager::new(ctx.paths.clone());
    match manager.start(kind, params) {
        Ok(job) => Ok(response(
            tool,
            Ok(json!({"jobId": job.id, "kind": kind, "state": job.state})),
            Vec::new(),
        )),
        Err(error) => Ok(response(tool, Err(error), Vec::new())),
    }
}

pub fn resources_install(
    ctx: &McpContext,
    args: ResourceInstallArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    if let Err(error) = require_confirm("resources_install", args.confirm) {
        return Ok(response("resources_install", Err(error), Vec::new()));
    }
    let source_override = ctx.config.source_overrides.get(&args.resource_id);
    let params = json!({
        "resourceId": args.resource_id,
        "localFile": args.local_file,
        "sha256": args.sha256,
        "sourceOverride": source_override,
    });
    started_job(ctx, "resources_install", "resource_install", params)
}

pub fn resources_remove(
    ctx: &McpContext,
    args: ResourceRemoveArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        require_confirm("resources_remove", args.confirm)?;
        let providers = ProviderManager::new(ctx.paths.clone());
        if let Some(provider) = providers.resource_referenced(&args.resource_id)? {
            return Err(NbError::new(
                codes::RESOURCE_LICENSE_BLOCKED,
                format!(
                    "resource {} is referenced by provider {provider}",
                    args.resource_id
                ),
            )
            .with_detail("id", args.resource_id.as_str())
            .with_detail("detail", format!("referenced by provider {provider}")));
        }
        let removed = ResourceStore::new(ctx.paths.clone())
            .remove(&args.resource_id, false)?
            .ok_or_else(|| {
                NbError::not_found(
                    codes::RESOURCE_NOT_FOUND,
                    "installed resource",
                    &args.resource_id,
                )
            })?;
        Ok(json!({"removed": removed}))
    })();
    Ok(response("resources_remove", result, Vec::new()))
}

pub fn providers_list(ctx: &McpContext) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let outcome = ProviderManager::new(ctx.paths.clone()).manifests()?;
        Ok((
            serde_json::to_value(&outcome.providers)
                .map_err(|e| NbError::json("serialize providers", e))?,
            outcome.warnings,
        ))
    })();
    match result {
        Ok((data, warnings)) => Ok(response("providers_list", Ok(data), warnings)),
        Err(error) => Ok(response("providers_list", Err(error), Vec::new())),
    }
}

pub fn providers_install(
    ctx: &McpContext,
    args: ProviderInstallArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    if let Err(error) = require_confirm("providers_install", args.confirm) {
        return Ok(response("providers_install", Err(error), Vec::new()));
    }
    let params = json!({
        "providerId": args.provider_id,
        "reinstall": args.reinstall,
    });
    started_job(ctx, "providers_install", "provider_install", params)
}

pub fn providers_health(
    ctx: &McpContext,
    args: ProviderHealthArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let manager = ProviderManager::new(ctx.paths.clone());
        let ids: Vec<String> = match args.provider_id {
            Some(id) => vec![id],
            None => ProviderState::load(&ctx.paths)?
                .providers
                .iter()
                .map(|record| record.id.clone())
                .collect(),
        };
        let mut reports = Vec::new();
        for id in &ids {
            reports.push(manager.health(id)?);
        }
        Ok(json!({"reports": reports}))
    })();
    Ok(response("providers_health", result, Vec::new()))
}

pub fn providers_remove(
    ctx: &McpContext,
    args: ProviderRemoveArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        require_confirm("providers_remove", args.confirm)?;
        let removed = ProviderManager::new(ctx.paths.clone())
            .remove(&args.provider_id)?
            .ok_or_else(|| {
                NbError::not_found(codes::PROVIDER_NOT_FOUND, "provider", &args.provider_id)
            })?;
        Ok(json!({"removed": removed}))
    })();
    Ok(response("providers_remove", result, Vec::new()))
}

pub fn deployment_plan(
    ctx: &McpContext,
    args: DeploymentArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let index = games::load_index(&ctx.paths)?
            .ok_or_else(|| NbError::new(codes::GAME_NOT_FOUND, "no game index; run games_scan"))?;
        let game = index.get_or_err(&args.game_id)?;
        let manager = ProviderManager::new(ctx.paths.clone());
        let plan = manager.plan_deployment(
            &args.provider_id,
            game,
            &DeploymentRequest {
                proxy_dll: args.proxy_dll,
                settings: Default::default(),
            },
        )?;
        let warnings = plan.warnings.clone();
        Ok((
            serde_json::to_value(json!({
                "applicable": plan.conflicts.is_empty() && !plan.operations.is_empty(),
                "plan": plan,
            }))
            .map_err(|e| NbError::json("serialize deployment plan", e))?,
            warnings,
        ))
    })();
    match result {
        Ok((data, warnings)) => Ok(response("deployment_plan", Ok(data), warnings)),
        Err(error) => Ok(response("deployment_plan", Err(error), Vec::new())),
    }
}

pub fn deployment_apply(
    ctx: &McpContext,
    args: DeploymentArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    if let Err(error) = require_confirm("deployment_apply", args.confirm.unwrap_or(false)) {
        return Ok(response("deployment_apply", Err(error), Vec::new()));
    }
    let params = json!({
        "gameId": args.game_id,
        "providerId": args.provider_id,
        "proxy": args.proxy_dll,
        "confirmed": true,
    });
    started_job(ctx, "deployment_apply", "deployment_apply", params)
}

pub fn deployment_status(ctx: &McpContext) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let reports = DeploymentService::new(ctx.paths.clone()).status()?;
        Ok(json!({"deployments": reports}))
    })();
    Ok(response("deployment_status", result, Vec::new()))
}

pub fn deployment_rollback(
    ctx: &McpContext,
    args: RollbackArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        require_confirm("deployment_rollback", args.confirm)?;
        let transaction =
            DeploymentService::new(ctx.paths.clone()).rollback(&args.transaction_id)?;
        Ok(json!({"transaction": transaction}))
    })();
    Ok(response("deployment_rollback", result, Vec::new()))
}

pub fn transactions_list(ctx: &McpContext) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let summaries = TransactionService::new(ctx.paths.clone()).list()?;
        Ok(json!({"transactions": summaries}))
    })();
    Ok(response("transactions_list", result, Vec::new()))
}

pub fn transactions_show(
    ctx: &McpContext,
    args: TransactionIdArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let service = TransactionService::new(ctx.paths.clone());
        let transaction = service.load(&args.transaction_id)?;
        let failures = service.verify(&args.transaction_id)?;
        Ok(json!({"transaction": transaction, "verificationFailures": failures}))
    })();
    Ok(response("transactions_show", result, Vec::new()))
}

pub fn transactions_recover(
    ctx: &McpContext,
    args: ConfirmArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        require_confirm("transactions_recover", args.confirm)?;
        let recovered = TransactionService::new(ctx.paths.clone()).recover_all()?;
        Ok(json!({"recovered": recovered}))
    })();
    Ok(response("transactions_recover", result, Vec::new()))
}

pub fn jobs_list(ctx: &McpContext) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let jobs = JobManager::new(ctx.paths.clone()).list()?;
        Ok(json!({"jobs": jobs}))
    })();
    Ok(response("jobs_list", result, Vec::new()))
}

pub fn jobs_status(ctx: &McpContext, args: JobIdArgs) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let job = JobManager::new(ctx.paths.clone()).status(&args.job_id)?;
        Ok(serde_json::to_value(job).map_err(|e| NbError::json("serialize job", e))?)
    })();
    Ok(response("jobs_status", result, Vec::new()))
}

pub fn jobs_cancel(ctx: &McpContext, args: JobIdArgs) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let job = JobManager::new(ctx.paths.clone()).cancel(&args.job_id)?;
        let message = if job.state == JobState::Cancelled {
            "cancelled"
        } else if job.state.is_finished() {
            "already finished"
        } else {
            "cancellation requested"
        };
        Ok(json!({"job": job, "message": message}))
    })();
    Ok(response("jobs_cancel", result, Vec::new()))
}
