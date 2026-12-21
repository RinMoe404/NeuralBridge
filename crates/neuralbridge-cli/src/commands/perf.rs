use neuralbridge_core::Result;
use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::games;
use neuralbridge_core::perf::{self, FrameTimingReport, PresentMonCaptureRequest};
use serde_json::json;

use crate::context::CliContext;
use crate::output::CommandOutput;

pub fn analyze(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let path = matches
        .option("csv")
        .ok_or_else(|| NbError::missing_argument("--csv"))?;
    let report = perf::analyze_file(std::path::Path::new(path))?;
    let human = render_report(ctx, &report);
    let data = serde_json::to_value(&report)
        .map_err(|e| NbError::json("serialize frame timing report", e))?;
    Ok(CommandOutput::new(data, human))
}

pub async fn capture(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let game_id = matches
        .option("game")
        .ok_or_else(|| NbError::missing_argument("--game"))?;
    let seconds = matches
        .option("seconds")
        .map(|value| value.parse::<u64>())
        .transpose()
        .map_err(|_| NbError::invalid_option("seconds", matches.option("seconds").unwrap_or("")))?
        .unwrap_or(60);
    if !(1..=3600).contains(&seconds) {
        return Err(NbError::invalid_option("seconds", &seconds.to_string()));
    }
    let index = games::load_index(&ctx.paths)?.ok_or_else(|| {
        NbError::new(
            codes::GAME_NOT_FOUND,
            "no game index; run 'neuralbridge games scan'",
        )
    })?;
    let game = index.get_or_err(game_id)?;
    let process_name = game
        .executable
        .as_ref()
        .and_then(|path| path.file_name())
        .and_then(|name| name.to_str())
        .ok_or_else(|| {
            NbError::new(
                codes::TOOL_MISSING,
                format!("cannot determine the executable for {}", game.name),
            )
            .with_detail("tool", "game executable")
        })?
        .to_string();

    let output = matches
        .option("output")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| {
            ctx.paths.captures_dir().join(format!(
                "perf-{}.csv",
                chrono::Utc::now().format("%Y%m%d-%H%M%S")
            ))
        });

    eprintln!(
        "{}",
        ctx.localizer
            .t_args("perf.capture.start", &[&game.name, &seconds.to_string()])
    );
    let request = PresentMonCaptureRequest {
        process_name,
        output_file: output.clone(),
        seconds,
    };
    let capture = perf::capture_with_presentmon(&ctx.paths, &request, game).await?;
    let human = format!(
        "{}\n{}",
        ctx.localizer
            .t_args("perf.capture.done", &[&output.display().to_string()]),
        render_report(ctx, &capture.report)
    );
    let data = json!({"capturePath": output, "report": capture.report});
    Ok(CommandOutput::new(data, human))
}

fn render_report(ctx: &CliContext, report: &FrameTimingReport) -> String {
    let t = &ctx.localizer;
    let mut lines = vec![
        format!("{}: {}", t.t("perf.source"), report.source),
        format!("{}: {}", t.t("perf.frames"), report.frames),
        format!(
            "{}: {} ms",
            t.t("perf.duration"),
            t.format_number(report.duration_ms)
        ),
        format!(
            "{}: {}",
            t.t("perf.avgFps"),
            t.format_number(report.avg_fps)
        ),
        format!(
            "{}: {}",
            t.t("perf.avgFrameTime"),
            t.format_number(report.avg_frame_time_ms)
        ),
        format!(
            "{}: {}",
            t.t("perf.minFps"),
            t.format_number(report.min_fps)
        ),
        format!(
            "{}: {}",
            t.t("perf.maxFps"),
            t.format_number(report.max_fps)
        ),
        format!(
            "{}: {}",
            t.t("perf.p1Low"),
            t.format_number(report.p1_low_fps)
        ),
        format!(
            "{}: {}",
            t.t("perf.p01Low"),
            t.format_number(report.p01_low_fps)
        ),
    ];
    if let Some(gpu) = report.gpu_time_ms {
        lines.push(format!("{}: {}", t.t("perf.gpuTime"), t.format_number(gpu)));
    }
    lines.join("\n")
}
