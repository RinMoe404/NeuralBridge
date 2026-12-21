use std::path::PathBuf;
use std::process::{Command, Stdio};

use serde_json::Value;

use crate::config::DataPaths;
use crate::error::{NbError, Result, codes};
use crate::jobs::JobRecord;

pub struct JobManager {
    paths: DataPaths,
}

impl JobManager {
    pub fn new(paths: DataPaths) -> Self {
        Self { paths }
    }

    /// Create a job and start a detached worker process. The CLI can exit;
    /// the worker keeps updating `jobs/<id>.json`.
    pub fn start(&self, kind: &str, params: Value) -> Result<JobRecord> {
        self.paths.ensure()?;
        let store = crate::jobs::JobStore::new(self.paths.clone());
        let record = store.create(kind, params)?;

        let exe = worker_executable()?;
        let log_path = store.log_path(&record.id);
        let log = std::fs::File::create(&log_path)
            .map_err(|e| NbError::io(format!("create {}", log_path.display()), e))?;
        let log_err = log
            .try_clone()
            .map_err(|e| NbError::io("clone job log handle", e))?;

        let mut command = Command::new(exe);
        command
            .arg("__job-worker")
            .arg(&record.id)
            .env(crate::config::CONFIG_ENV_HOME, self.paths.root())
            .stdin(Stdio::null())
            .stdout(Stdio::from(log))
            .stderr(Stdio::from(log_err));
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            const DETACHED_PROCESS: u32 = 0x0000_0008;
            command.creation_flags(CREATE_NO_WINDOW | DETACHED_PROCESS);
        }

        match command.spawn() {
            Ok(child) => {
                let pid = child.id();
                drop(child);
                store.update(&record.id, |job| {
                    job.worker_pid = Some(pid);
                })
            }
            Err(error) => {
                store.update(&record.id, |job| {
                    job.state = crate::jobs::JobState::Failed;
                    job.finished_at = Some(chrono::Utc::now());
                    job.error = Some(crate::jobs::JobFailure {
                        code: codes::JOB_FAILED.to_string(),
                        message: format!("failed to start worker: {error}"),
                        details: Value::Null,
                    });
                })?;
                Err(NbError::io("start job worker", error))
            }
        }
    }

    pub fn status(&self, id: &str) -> Result<JobRecord> {
        crate::jobs::JobStore::new(self.paths.clone()).load(id)
    }

    pub fn list(&self) -> Result<Vec<crate::jobs::JobSummary>> {
        crate::jobs::JobStore::new(self.paths.clone()).list()
    }

    pub fn cancel(&self, id: &str) -> Result<JobRecord> {
        crate::jobs::JobStore::new(self.paths.clone()).request_cancel(id)
    }
}

/// The job worker is implemented by the CLI binary. When a job is started from
/// `dlss5-mcp.exe`, the sibling `neuralbridge.exe` is used; an explicit override
/// is available for custom install layouts.
fn worker_executable() -> Result<PathBuf> {
    if let Ok(value) = std::env::var("NEURALBRIDGE_WORKER") {
        let path = PathBuf::from(value);
        if path.is_file() {
            return Ok(path);
        }
    }

    let current =
        std::env::current_exe().map_err(|e| NbError::io("resolve current executable", e))?;
    let stem = current
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if stem == "neuralbridge" {
        return Ok(current);
    }

    let directory = current
        .parent()
        .ok_or_else(|| NbError::new(codes::TOOL_MISSING, "executable has no parent directory"))?;
    for name in ["neuralbridge.exe", "neuralbridge"] {
        let candidate = directory.join(name);
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err(NbError::new(
        codes::TOOL_MISSING,
        "neuralbridge worker executable was not found next to the current binary",
    )
    .with_detail("tool", "neuralbridge.exe")
    .with_detail(
        "hint",
        "place neuralbridge.exe next to dlss5-mcp.exe or set NEURALBRIDGE_WORKER",
    ))
}
