use neuralbridge_core::Result;
use neuralbridge_core::quality::{self, QualityReport};
use serde_json::json;

use crate::context::CliContext;
use crate::output::CommandOutput;

pub fn compare(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let reference = matches.require_positional(0)?;
    let candidate = matches.require_positional(1)?;
    let report = quality::compare_images(
        std::path::Path::new(reference),
        std::path::Path::new(candidate),
    )?;

    let mut data = json!({"report": report});
    if let Some(output) = matches.option("output") {
        let path = std::path::PathBuf::from(output);
        neuralbridge_core::util::atomic_write_json(&path, &report)?;
        data["reportPath"] = json!(path.display().to_string());
    }
    let human = render_report(ctx, &report);
    Ok(CommandOutput::new(data, human))
}

fn render_report(ctx: &CliContext, report: &QualityReport) -> String {
    let t = &ctx.localizer;
    let mut lines = vec![
        format!(
            "{}: {}",
            t.t("out.size"),
            format!("{}x{}", report.width, report.height)
        ),
        format!("{}: {}", t.t("quality.mse"), t.format_number(report.mse)),
    ];
    if let Some(psnr) = report.psnr_db {
        lines.push(format!(
            "{}: {}",
            t.t("quality.psnr"),
            t.format_number(psnr)
        ));
    }
    lines.push(format!(
        "{}: {}",
        t.t("quality.ssim"),
        format!("{:.6}", report.ssim)
    ));
    if report.identical {
        lines.push(t.t("quality.identical"));
    }
    lines.join("\n")
}
