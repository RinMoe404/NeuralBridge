//! Persistent background jobs with progress polling and cooperative cancellation.
//! Jobs run in a detached worker process so they survive the CLI that started
//! them; state, progress and results are written atomically under `jobs/`.

mod manager;
mod worker;

use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::config::DataPaths;
use crate::error::{NbError, Result, codes};
use crate::util::{atomic_write_json, read_json};

pub use manager::JobManager;
pub use worker::run_worker;

pub const SCHEMA_VERSION: &str = "1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum JobState {
    Queued,
    Running,
    Completed,
    Failed,
    Cancelled,
}

impl JobState {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Queued => "jobs.state.queued",
            Self::Running => "jobs.state.running",
            Self::Completed => "jobs.state.completed",
            Self::Failed => "jobs.state.failed",
            Self::Cancelled => "jobs.state.cancelled",
        }
    }

    pub fn is_finished(self) -> bool {
        matches!(self, Self::Completed | Self::Failed | Self::Cancelled)
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobProgress {
    pub downloaded: u64,
    pub total: Option<u64>,
    pub message: Option<String>,
}

impl JobProgress {
    pub fn percent(&self) -> Option<u64> {
        self.total
            .filter(|total| *total > 0)
            .map(|total| (self.downloaded.saturating_mul(100) / total).min(100))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobFailure {
    pub code: String,
    pub message: String,
    pub details: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JobRecord {
    pub id: String,
    pub schema_version: String,
    /// Stable job type, for example `resource_install`.
    pub kind: String,
    pub state: JobState,
    pub created_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub finished_at: Option<DateTime<Utc>>,
    pub progress: JobProgress,
    /// Inputs needed by the worker. Contains no secrets.
    pub params: serde_json::Value,
    pub result: Option<serde_json::Value>,
    pub error: Option<JobFailure>,
    pub cancel_requested: bool,
    pub worker_pid: Option<u32>,
}

impl JobRecord {
    pub fn new(kind: &str, params: serde_json::Value) -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            schema_version: SCHEMA_VERSION.to_string(),
            kind: kind.to_string(),
            state: JobState::Queued,
            created_at: Utc::now(),
            started_at: None,
            finished_at: None,
            progress: JobProgress::default(),
            params,
            result: None,
            error: None,
            cancel_requested: false,
            worker_pid: None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobSummary {
    pub id: String,
    pub kind: String,
    pub state: JobState,
    pub created_at: DateTime<Utc>,
    pub progress: JobProgress,
    pub error: Option<JobFailure>,
}

impl From<&JobRecord> for JobSummary {
    fn from(record: &JobRecord) -> Self {
        Self {
            id: record.id.clone(),
            kind: record.kind.clone(),
            state: record.state,
            created_at: record.created_at,
            progress: record.progress.clone(),
            error: record.error.clone(),
        }
    }
}

#[derive(Clone)]
pub struct JobStore {
    paths: DataPaths,
}

impl JobStore {
    pub fn new(paths: DataPaths) -> Self {
        Self { paths }
    }

    pub fn paths(&self) -> &DataPaths {
        &self.paths
    }

    pub fn record_path(&self, id: &str) -> PathBuf {
        self.paths.jobs_dir().join(format!("{id}.json"))
    }

    pub fn cancel_path(&self, id: &str) -> PathBuf {
        self.paths.jobs_dir().join(format!("{id}.cancel"))
    }

    pub fn log_path(&self, id: &str) -> PathBuf {
        self.paths.jobs_dir().join(format!("{id}.log"))
    }

    pub fn create(&self, kind: &str, params: serde_json::Value) -> Result<JobRecord> {
        self.paths.ensure()?;
        let record = JobRecord::new(kind, params);
        self.save(&record)?;
        Ok(record)
    }

    pub fn save(&self, record: &JobRecord) -> Result<()> {
        atomic_write_json(&self.record_path(&record.id), record)
    }

    pub fn load(&self, id: &str) -> Result<JobRecord> {
        let path = self.record_path(id);
        if !path.exists() {
            return Err(NbError::not_found(codes::JOB_NOT_FOUND, "job", id));
        }
        read_json(&path)
    }

    pub fn list(&self) -> Result<Vec<JobSummary>> {
        let dir = self.paths.jobs_dir();
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut result = Vec::new();
        for entry in std::fs::read_dir(&dir)
            .map_err(|e| NbError::io(format!("read {}", dir.display()), e))?
            .flatten()
        {
            let path = entry.path();
            if path.extension().and_then(|ext| ext.to_str()) != Some("json") {
                continue;
            }
            match read_json::<JobRecord>(&path) {
                Ok(record) => result.push(JobSummary::from(&record)),
                Err(error) => tracing::warn!("unreadable job {}: {}", path.display(), error),
            }
        }
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(result)
    }

    pub fn request_cancel(&self, id: &str) -> Result<JobRecord> {
        let mut record = self.load(id)?;
        if record.state.is_finished() {
            return Ok(record);
        }
        record.cancel_requested = true;
        if record.state == JobState::Queued {
            record.state = JobState::Cancelled;
            record.finished_at = Some(Utc::now());
        } else {
            std::fs::write(self.cancel_path(id), b"cancel")
                .map_err(|e| NbError::io("write cancellation marker", e))?;
        }
        self.save(&record)?;
        Ok(record)
    }

    pub fn is_cancel_requested(&self, id: &str) -> bool {
        self.cancel_path(id).exists()
    }

    pub fn clear_cancel(&self, id: &str) {
        let _ = std::fs::remove_file(self.cancel_path(id));
    }

    pub fn update<F>(&self, id: &str, mutate: F) -> Result<JobRecord>
    where
        F: FnOnce(&mut JobRecord),
    {
        let mut record = self.load(id)?;
        mutate(&mut record);
        self.save(&record)?;
        Ok(record)
    }

    pub fn relative_root(&self) -> &Path {
        self.paths.root()
    }
}
