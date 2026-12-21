use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

use neuralbridge_core::resources::Progress;

use crate::context::CliContext;

/// Throttled stderr progress reporter. JSON output stays on stdout, so progress
/// never corrupts machine-readable envelopes.
pub fn reporter(ctx: &CliContext) -> Progress {
    let localizer = ctx.localizer.clone();
    let enabled = !ctx.global.quiet;
    let last = Arc::new(AtomicU64::new(0));
    Arc::new(move |downloaded, total| {
        if !enabled {
            return;
        }
        let percent = total
            .filter(|total| *total > 0)
            .map(|total| downloaded.saturating_mul(100) / total)
            .unwrap_or(0);
        let bucket = percent / 10;
        if last.swap(bucket, Ordering::Relaxed) == bucket {
            return;
        }
        let total_text = total
            .map(|total| localizer.format_bytes(total))
            .unwrap_or_else(|| "?".to_string());
        eprintln!(
            "{}",
            localizer.t_args(
                "resources.download.progress",
                &[
                    &localizer.format_bytes(downloaded),
                    &total_text,
                    &format!("{percent}%")
                ]
            )
        );
    })
}
