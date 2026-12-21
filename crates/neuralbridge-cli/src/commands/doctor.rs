use neuralbridge_core::Result;
use neuralbridge_core::doctor;
use neuralbridge_core::error::NbError;

use crate::context::CliContext;
use crate::output::CommandOutput;

pub fn run(ctx: &CliContext) -> Result<CommandOutput> {
    let report = doctor::run(&ctx.paths)?;
    let t = &ctx.localizer;
    let mut lines = vec![t.t("doctor.title"), String::new()];
    for check in &report.checks {
        lines.push(format!(
            "[{}] {}: {}",
            t.t(check.status.i18n_key()),
            t.t(&check.label_key),
            check.detail
        ));
    }
    lines.push(String::new());
    lines.push(t.t_args(
        "doctor.summary",
        &[
            &report.ok.to_string(),
            &report.warnings.to_string(),
            &report.failures.to_string(),
        ],
    ));
    let data =
        serde_json::to_value(&report).map_err(|e| NbError::json("serialize doctor report", e))?;
    Ok(CommandOutput::new(data, lines.join("\n")))
}
