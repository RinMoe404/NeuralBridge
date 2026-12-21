use neuralbridge_core::Result;
use neuralbridge_core::deploy::{DeploymentRequest, DeploymentService, FileOperationKind};
use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::games;
use neuralbridge_core::providers::ProviderManager;
use serde_json::json;

use crate::context::CliContext;
use crate::output::CommandOutput;

fn load_game(ctx: &CliContext, id: &str) -> Result<games::GameInfo> {
    let index = games::load_index(&ctx.paths)?.ok_or_else(|| {
        NbError::new(
            codes::GAME_NOT_FOUND,
            "no game index exists; run 'neuralbridge games scan'",
        )
        .with_detail("id", id)
    })?;
    index.get_or_err(id).cloned()
}

fn build_plan(
    ctx: &CliContext,
    matches: &crate::args::Matches,
) -> Result<(games::GameInfo, neuralbridge_core::deploy::DeploymentPlan)> {
    let game_id = matches
        .option("game")
        .ok_or_else(|| NbError::missing_argument("--game"))?;
    let provider_id = matches
        .option("provider")
        .ok_or_else(|| NbError::missing_argument("--provider"))?;
    let game = load_game(ctx, game_id)?;
    let manager = ProviderManager::new(ctx.paths.clone());
    let request = DeploymentRequest {
        proxy_dll: matches.option("proxy").map(str::to_string),
        settings: Default::default(),
    };
    let plan = manager.plan_deployment(provider_id, &game, &request)?;
    Ok((game, plan))
}

pub fn plan(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let (_, plan) = build_plan(ctx, matches)?;
    let applicable = plan.conflicts.is_empty() && !plan.operations.is_empty();
    let warnings = plan.warnings.clone();
    let human = render_plan(ctx, &plan);
    let data = json!({"applicable": applicable, "plan": plan});
    Ok(CommandOutput::new(data, human).with_warnings(warnings))
}

pub fn apply(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let (game, plan) = build_plan(ctx, matches)?;
    if ctx.global.dry_run {
        let applicable = plan.conflicts.is_empty() && !plan.operations.is_empty();
        let warnings = plan.warnings.clone();
        let human = render_plan(ctx, &plan);
        return Ok(
            CommandOutput::new(json!({"applicable": applicable, "plan": plan}), human)
                .with_warnings(warnings),
        );
    }
    if ctx.global.asynchronous {
        return crate::commands::jobs::start_deployment_apply(
            ctx,
            &game.id,
            &plan.provider_id,
            plan.proxy_dll.clone(),
        );
    }
    let service = DeploymentService::new(ctx.paths.clone());
    let record = service.apply(&plan, &game, &ctx.config, ctx.global.yes)?;
    let human = ctx
        .localizer
        .t1("deploy.apply.done", &record.transaction_id);
    Ok(CommandOutput::new(json!({"deployment": record}), human))
}

pub fn status(ctx: &CliContext) -> Result<CommandOutput> {
    let service = DeploymentService::new(ctx.paths.clone());
    let reports = service.status()?;
    if reports.is_empty() {
        return Ok(CommandOutput::new(
            json!({"deployments": []}),
            ctx.localizer.t("deploy.status.none"),
        ));
    }
    let mut lines = Vec::new();
    for report in &reports {
        lines.push(format!(
            "{}: {} / {}",
            report.transaction_id, report.game_id, report.provider_id
        ));
        if report.healthy() {
            lines.push(format!("  {}", ctx.localizer.t("deploy.status.ok")));
        } else {
            lines.push(format!("  {}", ctx.localizer.t("deploy.status.failed")));
        }
        for file in &report.modified_files {
            lines.push(format!(
                "  {}",
                ctx.localizer.t1("deploy.status.modified", file)
            ));
        }
    }
    Ok(CommandOutput::new(
        json!({"deployments": reports}),
        lines.join("\n"),
    ))
}

pub fn rollback(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let service = DeploymentService::new(ctx.paths.clone());
    let transaction = service.rollback(id)?;
    let restored = transaction
        .operations
        .iter()
        .filter(|operation| operation.kind != FileOperationKind::Write)
        .count();
    let removed = transaction
        .operations
        .iter()
        .filter(|operation| operation.kind == FileOperationKind::Write)
        .count();
    let human = ctx.localizer.t_args(
        "deploy.rollback.done",
        &[id, &restored.to_string(), &removed.to_string()],
    );
    Ok(CommandOutput::new(
        json!({"transaction": transaction}),
        human,
    ))
}

fn render_plan(ctx: &CliContext, plan: &neuralbridge_core::deploy::DeploymentPlan) -> String {
    let t = &ctx.localizer;
    let mut lines = vec![
        t.t_args("deploy.plan.title", &[&plan.game_name]),
        format!("{}: {}", t.t("out.game"), plan.game_id),
        format!("{}: {}", t.t("out.provider"), plan.provider_id),
        format!("{}: {}", t.t("out.injectionMethod"), plan.injection_method),
        t.t_args(
            "deploy.plan.summary",
            &[
                &plan.write_count().to_string(),
                &plan.backup_count().to_string(),
                &plan.conflicts.len().to_string(),
            ],
        ),
        if plan.conflicts.is_empty() {
            t.t("deploy.plan.applicable")
        } else {
            t.t("deploy.plan.blocked")
        },
        String::new(),
    ];
    for operation in &plan.operations {
        lines.push(format!(
            "  [{}] {}",
            t.t(operation.kind.i18n_key()),
            operation.relative_target
        ));
        if let Some(source) = &operation.source_file {
            lines.push(format!(
                "      {} <- {}",
                operation.relative_target,
                source.display()
            ));
        } else {
            lines.push(format!("      {}", operation.description));
        }
    }
    for conflict in &plan.conflicts {
        lines.push(format!("  {}: {}", t.t("deploy.plan.conflict"), conflict));
    }
    lines.join("\n")
}
