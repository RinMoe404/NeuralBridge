use neuralbridge_core::Result;
use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::providers::ProviderManager;
use serde_json::json;
use tokio_util::sync::CancellationToken;

use crate::commands::progress::reporter;
use crate::context::CliContext;
use crate::output::CommandOutput;

pub fn list(ctx: &CliContext) -> Result<CommandOutput> {
    let manager = ProviderManager::new(ctx.paths.clone());
    let outcome = manager.manifests()?;
    let t = &ctx.localizer;
    let mut lines = vec![format!(
        "{:<20} {:<12} {:<10} {:<10} {}",
        t.t("out.id"),
        t.t("out.version"),
        t.t("providers.installed"),
        t.t("providers.available"),
        t.t("out.capabilities")
    )];
    for status in &outcome.providers {
        let installed = status
            .installed
            .as_ref()
            .map(|record| record.version.clone())
            .unwrap_or_else(|| t.t("providers.none"));
        let compatible = if status.adapter_available {
            if status.compatibility.compatible {
                t.t("providers.compatible")
            } else {
                t.t("providers.incompatible")
            }
        } else {
            t.t("providers.adapterMissing")
        };
        let capabilities = status
            .manifest
            .capabilities
            .iter()
            .map(|capability| t.t(capability.i18n_key()).to_string())
            .collect::<Vec<_>>()
            .join(", ");
        lines.push(format!(
            "{:<20} {:<12} {:<10} {:<10} {}",
            status.manifest.id, status.manifest.version, installed, compatible, capabilities
        ));
    }
    if outcome.providers.is_empty() {
        lines.push(t.t("providers.list.none"));
    }
    let data = serde_json::to_value(&outcome.providers)
        .map_err(|e| NbError::json("serialize provider statuses", e))?;
    Ok(CommandOutput::new(data, lines.join("\n")).with_warnings(outcome.warnings))
}

pub async fn install(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let manager = ProviderManager::new(ctx.paths.clone());
    let manifest = manager.manifest(id)?;
    if ctx.global.asynchronous {
        return crate::commands::jobs::start_provider_install(ctx, id, matches.flag("reinstall"));
    }
    let existing = manager.find_installation(id)?;
    let request = neuralbridge_core::providers::ProviderInstallRequest {
        source_overrides: ctx.config.source_overrides.clone(),
        progress: reporter(ctx),
        cancellation: CancellationToken::new(),
        reinstall: matches.flag("reinstall"),
    };
    let installation = manager.install(id, &request).await?;

    let was_existing = existing
        .as_ref()
        .is_some_and(|record| record.version == installation.version && !request.reinstall);
    let human = if was_existing {
        ctx.localizer.t_args(
            "providers.install.exists",
            &[&installation.id, &installation.version],
        )
    } else {
        format!(
            "{}\n{}: {}\n{}:\n{}",
            ctx.localizer.t_args(
                "providers.install.done",
                &[
                    &installation.id,
                    &installation.version,
                    &installation.install_dir.display().to_string()
                ]
            ),
            ctx.localizer.t("providers.license"),
            manifest.license.spdx,
            ctx.localizer.t("out.detail"),
            manifest.license.notes.for_locale(ctx.localizer.locale())
        )
    };
    let data = json!({"installed": !was_existing, "provider": installation});
    Ok(CommandOutput::new(data, human))
}

pub fn health(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let manager = ProviderManager::new(ctx.paths.clone());
    let ids: Vec<String> = match matches.positional(0) {
        Some(id) => vec![id.to_string()],
        None => {
            let state = neuralbridge_core::providers::ProviderState::load(&ctx.paths)?;
            state
                .providers
                .iter()
                .map(|record| record.id.clone())
                .collect()
        }
    };
    if ids.is_empty() {
        return Ok(CommandOutput::new(
            json!({"reports": []}),
            ctx.localizer.t("providers.none"),
        ));
    }
    let mut reports = Vec::new();
    let mut lines = Vec::new();
    for id in &ids {
        let report = manager.health(id)?;
        if report.ok {
            lines.push(ctx.localizer.t1("providers.health.ok", &report.provider_id));
        } else {
            let failed = report
                .checks
                .iter()
                .filter(|check| !check.ok)
                .map(|check| check.name.as_str())
                .collect::<Vec<_>>()
                .join(", ");
            lines.push(
                ctx.localizer
                    .t_args("providers.health.fail", &[&report.provider_id, &failed]),
            );
        }
        for check in &report.checks {
            lines.push(format!(
                "  [{}] {}: {}",
                if check.ok { "ok" } else { "fail" },
                check.name,
                check.detail
            ));
        }
        reports.push(report);
    }
    Ok(CommandOutput::new(
        json!({"reports": reports}),
        lines.join("\n"),
    ))
}

pub fn remove(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let manager = ProviderManager::new(ctx.paths.clone());
    let removed = manager
        .remove(id)?
        .ok_or_else(|| NbError::not_found(codes::PROVIDER_NOT_FOUND, "provider", id))?;
    Ok(CommandOutput::new(
        json!({"removed": removed}),
        ctx.localizer
            .t_args("providers.removed", &[&removed.id, &removed.version]),
    ))
}
