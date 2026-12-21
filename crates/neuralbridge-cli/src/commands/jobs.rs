use neuralbridge_core::Result;
use neuralbridge_core::config::DataPaths;
use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::jobs::{JobManager, JobRecord, JobState};
use serde_json::json;

use crate::context::CliContext;
use crate::output::CommandOutput;

pub fn list(ctx: &CliContext) -> Result<CommandOutput> {
    let manager = JobManager::new(ctx.paths.clone());
    let summaries = manager.list()?;
    let t = &ctx.localizer;
    let mut lines = vec![format!(
        "{:<38} {:<22} {:<12} {}",
        t.t("out.jobId"),
        t.t("jobs.type"),
        t.t("out.status"),
        t.t("out.progress")
    )];
    for summary in &summaries {
        let progress = match summary.progress.percent() {
            Some(percent) => format!("{percent}%"),
            None => t.t("out.none"),
        };
        lines.push(format!(
            "{:<38} {:<22} {:<12} {}",
            summary.id,
            summary.kind,
            t.t(summary.state.i18n_key()),
            progress
        ));
    }
    if summaries.is_empty() {
        lines.push(t.t("jobs.none"));
    }
    let data = serde_json::to_value(&summaries).map_err(|e| NbError::json("serialize jobs", e))?;
    Ok(CommandOutput::new(json!({"jobs": data}), lines.join("\n")))
}

pub fn status(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let record = JobManager::new(ctx.paths.clone()).status(id)?;
    let human = render_record(ctx, &record);
    let data = serde_json::to_value(&record).map_err(|e| NbError::json("serialize job", e))?;
    Ok(CommandOutput::new(data, human))
}

pub fn cancel(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let record = JobManager::new(ctx.paths.clone()).cancel(id)?;
    let human = if record.state.is_finished() && record.state != JobState::Cancelled {
        ctx.localizer.t1("jobs.cancel.finished", &record.id)
    } else {
        ctx.localizer.t1("jobs.cancel.requested", &record.id)
    };
    Ok(CommandOutput::new(json!({"job": record}), human))
}

fn render_record(ctx: &CliContext, record: &JobRecord) -> String {
    let t = &ctx.localizer;
    let mut lines = vec![
        format!("{}: {}", t.t("out.jobId"), record.id),
        format!("{}: {}", t.t("jobs.type"), record.kind),
        format!("{}: {}", t.t("out.status"), t.t(record.state.i18n_key())),
        format!(
            "{}: {}",
            t.t("jobs.createdAt"),
            t.format_datetime(record.created_at)
        ),
    ];
    if let Some(percent) = record.progress.percent() {
        lines.push(format!("{}: {percent}%", t.t("out.progress")));
    }
    if let Some(error) = &record.error {
        lines.push(format!(
            "{}: [{}] {}",
            t.t("out.error"),
            error.code,
            error.message
        ));
    }
    if let Some(result) = &record.result {
        lines.push(format!(
            "{}: {}",
            t.t("out.result"),
            serde_json::to_string(result).unwrap_or_default()
        ));
    }
    lines.join("\n")
}

pub fn start_resource_install(
    ctx: &CliContext,
    resource_id: &str,
    local_file: Option<String>,
    sha256: Option<String>,
) -> Result<CommandOutput> {
    let params = json!({
        "resourceId": resource_id,
        "localFile": local_file,
        "sha256": sha256,
        "sourceOverride": ctx.config.source_overrides.get(resource_id),
    });
    start_job(ctx, "resource_install", params)
}

pub fn start_provider_install(
    ctx: &CliContext,
    provider_id: &str,
    reinstall: bool,
) -> Result<CommandOutput> {
    let params = json!({
        "providerId": provider_id,
        "reinstall": reinstall,
    });
    start_job(ctx, "provider_install", params)
}

pub fn start_deployment_apply(
    ctx: &CliContext,
    game_id: &str,
    provider_id: &str,
    proxy: Option<String>,
) -> Result<CommandOutput> {
    if !ctx.global.yes {
        return Err(NbError::new(
            codes::DEPLOY_CONFIRMATION_REQUIRED,
            "deployment requires explicit confirmation",
        ));
    }
    let params = json!({
        "gameId": game_id,
        "providerId": provider_id,
        "proxy": proxy,
        "confirmed": true,
    });
    start_job(ctx, "deployment_apply", params)
}

fn start_job(ctx: &CliContext, kind: &str, params: serde_json::Value) -> Result<CommandOutput> {
    let manager = JobManager::new(ctx.paths.clone());
    let record = manager.start(kind, params)?;
    let human = ctx.localizer.t_args("jobs.started", &[kind, &record.id]);
    Ok(CommandOutput::new(
        json!({"jobId": record.id, "state": record.state, "kind": kind}),
        human,
    ))
}

pub async fn run_hidden_worker(id: &str) -> Result<()> {
    let paths = DataPaths::resolve(None)?;
    neuralbridge_core::jobs::run_worker(id, paths).await
}
