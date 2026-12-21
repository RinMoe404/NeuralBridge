use std::path::Path;

use tracing_appender::non_blocking::WorkerGuard;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::fmt::writer::MakeWriterExt;
use tracing_subscriber::prelude::*;

use crate::config::DataPaths;
use crate::error::{NbError, Result};

/// Keeps the non-blocking file writer alive for the lifetime of the process.
pub struct LoggingGuard {
    _guard: WorkerGuard,
}

/// Initialize structured logging:
/// - human-readable lines on stderr (never stdout, which carries CLI JSON and
///   MCP protocol frames),
/// - JSON lines in a daily rolling file under the data directory.
pub fn init(paths: &DataPaths, verbose: bool, quiet: bool) -> Result<LoggingGuard> {
    paths.ensure()?;
    let default_level = if quiet {
        "error"
    } else if verbose {
        "debug"
    } else {
        "info"
    };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        EnvFilter::new(format!(
            "neuralbridge={default_level},neuralbridge_core={default_level}"
        ))
    });

    std::fs::create_dir_all(paths.logs_dir())
        .map_err(|e| NbError::io("create logs directory", e))?;
    let file_appender = tracing_appender::rolling::daily(paths.logs_dir(), "neuralbridge.log");
    let (file_writer, guard) = tracing_appender::non_blocking(file_appender);

    let stderr_layer = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stderr.with_max_level(tracing::Level::INFO))
        .with_ansi(false)
        .with_target(false);

    let file_layer = tracing_subscriber::fmt::layer()
        .json()
        .flatten_event(true)
        .with_current_span(false)
        .with_span_list(false)
        .with_ansi(false)
        .with_writer(file_writer);

    tracing_subscriber::registry()
        .with(filter)
        .with(stderr_layer)
        .with(file_layer)
        .try_init()
        .map_err(|e| {
            NbError::new(
                crate::error::codes::INTERNAL,
                format!("failed to initialize logging: {e}"),
            )
        })?;

    let _ = Path::new(".");
    Ok(LoggingGuard { _guard: guard })
}
