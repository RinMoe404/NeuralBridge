use neuralbridge_core::Result;
use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::resources::{
    InstallPolicy, InstalledResource, ResourceCatalog, ResourceEntry, ResourceKind, ResourceStore,
};
use neuralbridge_core::util::is_sha256;
use serde_json::json;
use tokio_util::sync::CancellationToken;

use crate::context::CliContext;
use crate::output::CommandOutput;

pub fn list(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let catalog = ResourceCatalog::embedded()?;
    let installed = ResourceStore::new(ctx.paths.clone()).load_index()?;
    let kind_filter = matches
        .option("kind")
        .map(|value| {
            ResourceKind::parse(value).ok_or_else(|| NbError::invalid_option("kind", value))
        })
        .transpose()?;
    let provider_filter = matches.option("provider");

    let mut items = Vec::new();
    let t = &ctx.localizer;
    let mut lines = vec![format!(
        "{:<28} {:<10} {:<10} {:<8} {}",
        t.t("out.id"),
        t.t("out.kind"),
        t.t("out.version"),
        t.t("out.license"),
        t.t("out.status")
    )];
    for entry in &catalog.resources {
        if let Some(kind) = kind_filter
            && entry.kind != kind
        {
            continue;
        }
        if let Some(provider) = provider_filter
            && entry.provider_id.as_deref() != Some(provider)
        {
            continue;
        }
        let installed_record = installed
            .resources
            .iter()
            .find(|record| record.id.eq_ignore_ascii_case(&entry.id));
        let status = installed_record
            .map(|_| t.t("resources.status.installed"))
            .unwrap_or_else(|| match entry.install_policy {
                InstallPolicy::Download => t.t("resources.status.notInstalled"),
                InstallPolicy::UserSupplied => t.t("resources.status.userSupplied"),
                InstallPolicy::MetadataOnly => t.t("resources.status.metadataOnly"),
            });
        lines.push(format!(
            "{:<28} {:<10} {:<10} {:<8} {}",
            entry.id,
            t.t(entry.kind.i18n_key()),
            entry.version,
            entry.license.spdx,
            status
        ));
        items.push(json!({
            "resource": entry,
            "installedVersion": installed_record.map(|record| record.version.clone()),
        }));
    }
    let human = if items.is_empty() {
        t.t("resources.none")
    } else {
        lines.join("\n")
    };
    Ok(CommandOutput::new(json!({"resources": items}), human))
}

pub fn show(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let catalog = ResourceCatalog::embedded()?;
    let entry = catalog.get(id)?;
    let store = ResourceStore::new(ctx.paths.clone());
    let installed = store.find(id)?;
    let human = render_entry(ctx, entry, installed.as_ref());
    let data = json!({"resource": entry, "installed": installed});
    Ok(CommandOutput::new(data, human))
}

pub async fn install(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let catalog = ResourceCatalog::embedded()?;
    let entry = catalog.get(id)?;
    let store = ResourceStore::new(ctx.paths.clone());
    if let Some(existing) = store.find(id)?
        && existing.version == entry.version
    {
        return Ok(CommandOutput::new(
            json!({"installed": false, "resource": existing}),
            ctx.localizer.t("resources.install.cached"),
        ));
    }

    let local_file = matches.option("local-file").map(std::path::PathBuf::from);
    let expected = matches.option("sha256").map(str::to_string);
    if let Some(value) = &expected
        && !is_sha256(value)
    {
        return Err(NbError::invalid_option("sha256", value));
    }
    if ctx.global.asynchronous {
        return crate::commands::jobs::start_resource_install(
            ctx,
            id,
            local_file.map(|path| path.display().to_string()),
            expected,
        );
    }
    let source_override = ctx.config.source_overrides.get(&entry.id).cloned();
    let progress = reporter(ctx);

    let options = neuralbridge_core::resources::InstallOptions {
        local_file,
        expected_sha256: expected,
        source_override,
        progress,
        cancellation: CancellationToken::new(),
    };
    let record = store.install(entry, &options).await?;
    let human = format!(
        "{}\n{}: {}",
        ctx.localizer
            .t_args("resources.install.done", &[&record.name, &record.version]),
        ctx.localizer.t("out.path"),
        record.content_dir.display()
    );
    Ok(CommandOutput::new(
        json!({"installed": true, "resource": record}),
        human,
    ))
}

pub fn verify(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let store = ResourceStore::new(ctx.paths.clone());
    let index = store.load_index()?;
    let ids: Vec<String> = match matches.positional(0) {
        Some(id) => vec![id.to_string()],
        None => index
            .resources
            .iter()
            .map(|record| record.id.clone())
            .collect(),
    };
    let mut reports = Vec::new();
    for id in &ids {
        reports.push(store.verify(id)?);
    }
    let failures: usize = reports.iter().map(|report| report.failures.len()).sum();
    let human = if failures == 0 {
        ctx.localizer.t1(
            "resources.verify.ok",
            reports.iter().map(|report| report.checked).sum::<usize>(),
        )
    } else {
        ctx.localizer.t1("resources.verify.bad", failures)
    };
    Ok(CommandOutput::new(json!({"reports": reports}), human))
}

pub fn remove(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let store = ResourceStore::new(ctx.paths.clone());
    let removed = store
        .remove(id, ctx.global.force)?
        .ok_or_else(|| NbError::not_found(codes::RESOURCE_NOT_FOUND, "installed resource", id))?;
    Ok(CommandOutput::new(
        json!({"removed": removed}),
        ctx.localizer.t1("resources.remove.done", id),
    ))
}

fn render_entry(
    ctx: &CliContext,
    entry: &ResourceEntry,
    installed: Option<&InstalledResource>,
) -> String {
    let t = &ctx.localizer;
    let locale = t.locale();
    let mut lines = vec![
        format!("{} ({})", entry.name, entry.id),
        format!("{}: {}", t.t("out.version"), entry.version),
        format!("{}: {}", t.t("out.kind"), t.t(entry.kind.i18n_key())),
        format!(
            "{}: {} ({})",
            t.t("out.license"),
            entry.license.name,
            entry.license.spdx
        ),
        format!(
            "{}: {}",
            t.t("resources.license"),
            if entry.license.redistributable {
                t.t("resources.license.redistributable")
            } else {
                t.t("resources.license.nonRedistributable")
            }
        ),
        format!(
            "{}: {}",
            t.t("resources.policy"),
            t.t(entry.install_policy.i18n_key())
        ),
        format!(
            "{}: {}",
            t.t("out.source"),
            t.t(entry.source.kind.i18n_key())
        ),
    ];
    if let Some(url) = &entry.source.url {
        lines.push(format!("  URL: {url}"));
    }
    if let Some(hash) = &entry.source.sha256 {
        lines.push(format!("  SHA-256: {hash}"));
    }
    if let Some(size) = entry.source.size {
        lines.push(format!("  {}: {}", t.t("out.size"), t.format_bytes(size)));
    }
    if let Some(homepage) = &entry.homepage {
        lines.push(format!("{}: {}", t.t("out.homepage"), homepage));
    }
    lines.push(String::new());
    lines.push(entry.description.for_locale(locale).to_string());
    lines.push(String::new());
    lines.push(format!("{}:", t.t("out.requirements")));
    for requirement in &entry.requirements {
        lines.push(format!("  - {requirement}"));
    }
    if !entry.dependencies.is_empty() {
        lines.push(format!(
            "{}: {}",
            t.t("resources.dependencies"),
            entry.dependencies.join(", ")
        ));
    }
    if let Some(record) = installed {
        lines.push(String::new());
        lines.push(format!(
            "{}: {} ({})",
            t.t("resources.status.installed"),
            record.version,
            record.provenance
        ));
        lines.push(format!(
            "{}: {}",
            t.t("out.path"),
            record.content_dir.display()
        ));
        lines.push(format!(
            "{}: {}",
            t.t("resources.installedAt"),
            t.format_datetime(record.installed_at)
        ));
    }
    lines.join("\n")
}

use crate::commands::progress::reporter;
