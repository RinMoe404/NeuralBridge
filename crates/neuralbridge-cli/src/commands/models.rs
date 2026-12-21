use neuralbridge_core::Result;
use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::resources::{ResourceCatalog, ResourceKind, ResourceStore};
use serde_json::json;

use crate::context::CliContext;
use crate::output::CommandOutput;

pub fn list(ctx: &CliContext) -> Result<CommandOutput> {
    let catalog = ResourceCatalog::embedded()?;
    let installed = ResourceStore::new(ctx.paths.clone()).load_index()?;
    let t = &ctx.localizer;
    let mut lines = vec![format!(
        "{:<26} {:<8} {:<10} {:<8} {}",
        t.t("out.id"),
        t.t("out.kind"),
        t.t("out.version"),
        t.t("out.license"),
        t.t("out.status")
    )];
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    for entry in catalog.models() {
        let record = installed
            .resources
            .iter()
            .find(|record| record.id.eq_ignore_ascii_case(&entry.id));
        let status = if record.is_some() {
            t.t("resources.status.installed")
        } else if entry.install_policy == neuralbridge_core::resources::InstallPolicy::MetadataOnly
        {
            t.t("resources.status.metadataOnly")
        } else {
            t.t("resources.status.userSupplied")
        };
        lines.push(format!(
            "{:<26} {:<8} {:<10} {:<8} {}",
            entry.id,
            t.t(entry.kind.i18n_key()),
            entry.version,
            entry.license.spdx,
            status
        ));
        if entry.kind != ResourceKind::Lora {
            warnings.push(ctx.localizer.t1("models.kindWarning", entry.kind.as_str()));
        }
        items.push(
            json!({"resource": entry, "installedVersion": record.map(|r| r.version.clone())}),
        );
    }
    if items.is_empty() {
        lines.push(t.t("models.none"));
    }
    Ok(CommandOutput::new(
        json!({"models": items, "loraAdapters": []}),
        lines.join("\n"),
    )
    .with_warnings(warnings))
}

pub fn verify(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let id = matches.require_positional(0)?;
    let catalog = ResourceCatalog::embedded()?;
    let entry = catalog.get(id)?;
    if !matches!(
        entry.kind,
        ResourceKind::Model | ResourceKind::Weights | ResourceKind::Lora
    ) {
        return Err(NbError::new(
            codes::USAGE_INVALID_OPTION,
            format!("resource {id} is not a model asset"),
        )
        .with_detail("option", "resourceId")
        .with_detail("value", id));
    }
    let store = ResourceStore::new(ctx.paths.clone());
    let report = store.verify(id)?;
    let human = if report.ok() {
        ctx.localizer.t1("models.verified", id)
    } else {
        ctx.localizer.t1("models.verify.failed", id)
    };
    Ok(CommandOutput::new(json!({"report": report}), human))
}
