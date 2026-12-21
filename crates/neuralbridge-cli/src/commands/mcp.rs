use std::process::{Command, Stdio};

use neuralbridge_core::config::DataPaths;
use neuralbridge_core::error::{NbError, Result, codes};

/// Run the sibling `dlss5-mcp` binary with inherited stdio. This lets an agent
/// client register either `dlss5-mcp` directly or `neuralbridge mcp serve`.
pub fn serve(paths: &DataPaths) -> Result<i32> {
    let current =
        std::env::current_exe().map_err(|e| NbError::io("resolve current executable", e))?;
    let directory = current
        .parent()
        .ok_or_else(|| NbError::new(codes::TOOL_MISSING, "executable has no parent directory"))?;
    let server = directory.join("dlss5-mcp.exe");
    if !server.is_file() {
        return Err(NbError::new(
            codes::TOOL_MISSING,
            format!(
                "dlss5-mcp.exe was not found next to neuralbridge.exe: {}",
                server.display()
            ),
        )
        .with_detail("tool", server.display().to_string()));
    }

    let mut command = Command::new(&server);
    command
        .arg("--data-dir")
        .arg(paths.root())
        .stdin(Stdio::inherit())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());
    let status = command
        .status()
        .map_err(|e| NbError::io(format!("start {}", server.display()), e))?;
    Ok(status.code().unwrap_or(1))
}
