use std::path::PathBuf;

use neuralbridge_core::Result;
use neuralbridge_core::error::{NbError, codes};
use serde_json::json;
use xcap::{Monitor, Window};

use crate::context::CliContext;
use crate::output::CommandOutput;

fn parse_capture_options(ctx: &CliContext, matches: &crate::args::Matches) -> Result<(u32, f64)> {
    let frames = matches
        .option("frames")
        .map(|value| value.parse::<u32>())
        .transpose()
        .map_err(|_| NbError::invalid_option("frames", matches.option("frames").unwrap_or("")))?
        .unwrap_or(1);
    if frames == 0 || frames > 1000 {
        return Err(NbError::invalid_option("frames", &frames.to_string()));
    }
    let interval = matches
        .option("interval")
        .map(|value| value.parse::<f64>())
        .transpose()
        .map_err(|_| NbError::invalid_option("interval", matches.option("interval").unwrap_or("")))?
        .unwrap_or(1.0);
    if !(0.0..=60.0).contains(&interval) {
        return Err(NbError::invalid_option("interval", &interval.to_string()));
    }
    let _ = ctx;
    Ok((frames, interval))
}

fn output_dir(ctx: &CliContext, matches: &crate::args::Matches, prefix: &str) -> PathBuf {
    matches
        .option("output")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            ctx.paths.captures_dir().join(format!(
                "{prefix}-{}",
                chrono::Utc::now().format("%Y%m%d-%H%M%S")
            ))
        })
}

pub async fn desktop(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let (frames, interval) = parse_capture_options(ctx, matches)?;
    let dir = output_dir(ctx, matches, "desktop");
    std::fs::create_dir_all(&dir)
        .map_err(|e| NbError::io(format!("create {}", dir.display()), e))?;

    let monitors = Monitor::all().map_err(xcap_error)?;
    let monitor = monitors
        .into_iter()
        .find(|monitor| monitor.is_primary().unwrap_or(false))
        .or_else(|| {
            // `Monitor::all` already returned an owned list; fall back to a fresh
            // first entry if the primary check failed.
            Monitor::all().ok().and_then(|mut all| all.drain(..).next())
        })
        .ok_or_else(|| NbError::new(codes::IO_FAILURE, "no monitor available"))?;

    let mut files = Vec::new();
    for index in 1..=frames {
        let image = monitor.capture_image().map_err(xcap_error)?;
        let path = dir.join(format!("frame-{index:06}.png"));
        image.save(&path).map_err(|e| {
            NbError::new(codes::IO_FAILURE, format!("save {}: {e}", path.display()))
        })?;
        files.push(path);
        if index < frames && interval > 0.0 {
            tokio::time::sleep(std::time::Duration::from_secs_f64(interval)).await;
        }
    }
    let human = ctx.localizer.t_args(
        "capture.done",
        &[&files.len().to_string(), &dir.display().to_string()],
    );
    let data = json!({"captureDir": dir, "frames": files});
    Ok(CommandOutput::new(data, human))
}

pub async fn window(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let (frames, interval) = parse_capture_options(ctx, matches)?;
    let title = matches
        .option("title")
        .ok_or_else(|| NbError::missing_argument("--title"))?;
    let dir = output_dir(ctx, matches, "window");
    std::fs::create_dir_all(&dir)
        .map_err(|e| NbError::io(format!("create {}", dir.display()), e))?;

    let windows = Window::all().map_err(xcap_error)?;
    let mut matches_window = None;
    for candidate in windows {
        let window_title = candidate.title().unwrap_or_default();
        let app_name = candidate.app_name().unwrap_or_default();
        if window_title
            .to_ascii_lowercase()
            .contains(&title.to_ascii_lowercase())
            || app_name
                .to_ascii_lowercase()
                .contains(&title.to_ascii_lowercase())
        {
            matches_window = Some(candidate);
            break;
        }
    }
    let window = matches_window.ok_or_else(|| {
        NbError::new(
            codes::CAPTURE_WINDOW_NOT_FOUND,
            format!("no window matches '{title}'"),
        )
        .with_detail("window", title)
    })?;

    let mut files = Vec::new();
    for index in 1..=frames {
        let image = window.capture_image().map_err(xcap_error)?;
        let path = dir.join(format!("frame-{index:06}.png"));
        image.save(&path).map_err(|e| {
            NbError::new(codes::IO_FAILURE, format!("save {}: {e}", path.display()))
        })?;
        files.push(path);
        if index < frames && interval > 0.0 {
            tokio::time::sleep(std::time::Duration::from_secs_f64(interval)).await;
        }
    }
    let human = ctx.localizer.t_args(
        "capture.done",
        &[&files.len().to_string(), &dir.display().to_string()],
    );
    let data = json!({"captureDir": dir, "frames": files});
    Ok(CommandOutput::new(data, human))
}

fn xcap_error(error: xcap::XCapError) -> NbError {
    NbError::new(codes::IO_FAILURE, format!("capture failed: {error}"))
}
