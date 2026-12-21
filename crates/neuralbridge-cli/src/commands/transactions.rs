use neuralbridge_core::Result;
use neuralbridge_core::deploy::DeploymentService;
use neuralbridge_core::error::NbError;
use neuralbridge_core::transactions::TransactionService;
use serde_json::json;

use crate::context::CliContext;
use crate::output::CommandOutput;

pub fn list(ctx: &CliContext) -> Result<CommandOutput> {
    let service = TransactionService::new(ctx.paths.clone());
    let summaries = service.list()?;
    let t = &ctx.localizer;
    let mut lines = vec![format!(
        "{:<38} {:<14} {:<16} {}",
        t.t("out.transaction"),
        t.t("out.status"),
        t.t("out.game"),
        t.t("out.provider")
    )];
    for summary in &summaries {
        lines.push(format!(
            "{:<38} {:<14} {:<16} {}",
            summary.id,
            t.t(summary.state.i18n_key()),
            summary.game_name,
            summary.provider_id
        ));
    }
    if summaries.is_empty() {
        lines.push(t.t("txn.none"));
    }
    let data =
        serde_json::to_value(&summaries).map_err(|e| NbError::json("serialize transactions", e))?;
    Ok(CommandOutput::new(
        json!({"transactions": data}),
        lines.join("\n"),
    ))
}

pub fn show(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let service = TransactionService::new(ctx.paths.clone());
    let transaction = service.load(id)?;
    let failures = service.verify(id)?;
    let t = &ctx.localizer;
    let mut lines = vec![
        format!("{}: {}", t.t("out.transaction"), transaction.id),
        format!(
            "{}: {}",
            t.t("out.status"),
            t.t(transaction.state.i18n_key())
        ),
        format!(
            "{}: {} ({})",
            t.t("out.game"),
            transaction.game_name,
            transaction.game_id
        ),
        format!(
            "{}: {} {}",
            t.t("out.provider"),
            transaction.provider_id,
            transaction.provider_version
        ),
        format!(
            "{}: {}",
            t.t("out.injectionMethod"),
            transaction.injection_method
        ),
        format!(
            "{}: {}",
            t.t("txn.operationCount"),
            transaction.operations.len()
        ),
        format!(
            "{}: {}",
            t.t("out.createdAt"),
            t.format_datetime(transaction.created_at)
        ),
    ];
    for operation in &transaction.operations {
        lines.push(format!(
            "  [{}] {} -> {}",
            t.t(operation.kind.i18n_key()),
            t.t("txn.target"),
            operation.relative_target
        ));
        if let Some(backup) = &operation.backup_file {
            lines.push(format!(
                "      {}: {}",
                t.t("txn.artifact"),
                backup.display()
            ));
        }
    }
    if failures.is_empty() {
        lines.push(t.t("txn.verify.ok"));
    } else {
        for failure in &failures {
            lines.push(t.t1("txn.verify.failed", failure));
        }
    }
    Ok(CommandOutput::new(
        json!({"transaction": transaction, "verificationFailures": failures}),
        lines.join("\n"),
    ))
}

pub fn recover(ctx: &CliContext) -> Result<CommandOutput> {
    let service = TransactionService::new(ctx.paths.clone());
    if ctx.global.dry_run {
        let pending = service.recoverable()?;
        let human = if pending.is_empty() {
            ctx.localizer.t("txn.recover.none")
        } else {
            ctx.localizer
                .t_args("txn.recover.dryRun", &[&pending.len().to_string()])
        };
        return Ok(CommandOutput::new(
            json!({"dryRun": true, "recoverable": pending}),
            human,
        ));
    }
    let recovered = service.recover_all()?;
    let human = if recovered.is_empty() {
        ctx.localizer.t("txn.recover.none")
    } else {
        ctx.localizer.t1("txn.recover.completed", recovered.len())
    };
    Ok(CommandOutput::new(json!({"recovered": recovered}), human))
}

pub fn rollback(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let service = DeploymentService::new(ctx.paths.clone());
    let transaction = service.rollback(id)?;
    let human = ctx.localizer.t1("txn.rollback.done", id);
    Ok(CommandOutput::new(
        json!({"transaction": transaction}),
        human,
    ))
}
