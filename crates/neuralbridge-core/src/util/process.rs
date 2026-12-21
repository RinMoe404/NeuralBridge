use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::error::{NbError, Result};

#[derive(Debug, Clone)]
pub struct ToolOutput {
    pub exit_code: Option<i32>,
    pub stdout: String,
    pub stderr: String,
    pub timed_out: bool,
}

impl ToolOutput {
    pub fn success(&self) -> bool {
        !self.timed_out && self.exit_code == Some(0)
    }
}

/// Locate an executable by absolute path, then by scanning `PATH`. On Windows,
/// `.exe` is appended when no extension is present.
pub fn find_tool(name: &str, extra_paths: &[PathBuf]) -> Option<PathBuf> {
    let name_path = Path::new(name);
    if name_path.is_absolute() {
        return name_path.is_file().then(|| name_path.to_path_buf());
    }

    let candidates: Vec<PathBuf> = if cfg!(windows) && name_path.extension().is_none() {
        vec![format!("{name}.exe").into(), name.into()]
    } else {
        vec![name.into()]
    };

    for base in extra_paths {
        for candidate in &candidates {
            let path = base.join(candidate);
            if path.is_file() {
                return Some(path);
            }
        }
    }

    let path_var = std::env::var_os("PATH")?;
    for directory in std::env::split_paths(&path_var) {
        for candidate in &candidates {
            let path = directory.join(candidate);
            if path.is_file() {
                return Some(path);
            }
        }
    }
    None
}

/// Run an external tool without a shell, capturing stdout/stderr. Exceeding the
/// timeout kills the whole process tree and returns `process_timeout`.
pub async fn run_tool(exe: &Path, args: &[String], timeout: Duration) -> Result<ToolOutput> {
    let mut command = tokio::process::Command::new(exe);
    command
        .args(args)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .kill_on_drop(true);
    #[cfg(windows)]
    {
        // Avoid flashing console windows for console-subsystem tools.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let child = command.spawn().map_err(|e| {
        NbError::from_source(
            crate::error::codes::TOOL_MISSING,
            format!("failed to start {}", exe.display()),
            e,
        )
    })?;

    let output = match tokio::time::timeout(timeout, child.wait_with_output()).await {
        Ok(Ok(output)) => output,
        Ok(Err(error)) => {
            return Err(NbError::io(format!("wait for {}", exe.display()), error));
        }
        Err(_) => {
            return Err(NbError::new(
                crate::error::codes::PROCESS_TIMEOUT,
                format!("external process timed out: {}", exe.display()),
            )
            .with_detail("timeoutSeconds", timeout.as_secs()));
        }
    };

    Ok(ToolOutput {
        exit_code: output.status.code(),
        stdout: String::from_utf8_lossy(&output.stdout).trim().to_string(),
        stderr: String::from_utf8_lossy(&output.stderr).trim().to_string(),
        timed_out: false,
    })
}

/// Common install locations for `nvidia-smi` on Windows.
pub fn nvidia_smi_candidates() -> Vec<PathBuf> {
    let mut result = Vec::new();
    if let Ok(system_root) = std::env::var("SystemRoot") {
        result.push(PathBuf::from(system_root).join("System32/nvidia-smi.exe"));
    }
    result.push(PathBuf::from(
        r"C:\Program Files\NVIDIA Corporation\NVSMI\nvidia-smi.exe",
    ));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_an_existing_system_tool() {
        if cfg!(windows) {
            let found = find_tool("cmd.exe", &[]);
            assert!(found.is_some());
        }
    }
}
