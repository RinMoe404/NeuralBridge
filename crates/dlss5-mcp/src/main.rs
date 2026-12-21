mod server;
mod tools;

use std::path::PathBuf;

use neuralbridge_core::config::{ConfigStore, DataPaths};
use rmcp::ServiceExt;
use rmcp::transport::stdio;
use tracing_subscriber::EnvFilter;

use crate::server::NeuralBridgeServer;

fn data_dir_argument() -> Option<PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--data-dir" {
            return args.next().map(PathBuf::from);
        }
        if let Some(value) = arg.strip_prefix("--data-dir=") {
            return Some(PathBuf::from(value));
        }
    }
    None
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // stdout is reserved for MCP JSON-RPC frames; every log goes to stderr.
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .with_target(false)
        .init();

    let paths = DataPaths::resolve(data_dir_argument().as_deref())?;
    paths.ensure()?;
    let config = ConfigStore::new(paths.clone()).load()?;
    eprintln!("dlss5-mcp {} starting on stdio", env!("CARGO_PKG_VERSION"));

    let server = NeuralBridgeServer::new(paths, config);
    let service = server.serve(stdio()).await?;
    service.waiting().await?;
    Ok(())
}
