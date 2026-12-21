use neuralbridge_core::Result;
use neuralbridge_core::engines;
use neuralbridge_core::error::NbError;
use serde_json::json;

use crate::context::CliContext;
use crate::output::CommandOutput;

pub fn list(ctx: &CliContext) -> Result<CommandOutput> {
    let descriptors = engines::descriptors();
    let t = &ctx.localizer;
    let mut lines = Vec::new();
    for engine in &descriptors {
        lines.push(format!(
            "{}: {}",
            t.t(&engine.name_key),
            t.t(engine.status.i18n_key())
        ));
        lines.push(format!(
            "  {}: {}",
            t.t("engines.integration"),
            engine.integration
        ));
        lines.push(format!(
            "  {}: {}",
            t.t("engines.notes"),
            engine.notes.for_locale(t.locale())
        ));
    }
    if descriptors.is_empty() {
        lines.push(t.t("engines.none"));
    }
    let data = serde_json::to_value(&descriptors)
        .map_err(|e| NbError::json("serialize engine descriptors", e))?;
    Ok(CommandOutput::new(
        json!({"engines": data}),
        lines.join("\n"),
    ))
}
