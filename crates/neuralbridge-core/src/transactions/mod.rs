//! Deployment transactions: every write is recorded with the original hash,
//! a backup copy and a reversible manifest. A crash leaves `pending` state and
//! `transactions recover` can roll it back.

mod io;
mod service;

use std::path::PathBuf;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

use crate::deploy::FileOperationKind;

pub use service::TransactionService;

pub const SCHEMA_VERSION: &str = "1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TransactionState {
    Pending,
    Applied,
    RolledBack,
    Failed,
    Recovering,
}

impl TransactionState {
    pub fn i18n_key(self) -> &'static str {
        match self {
            Self::Pending => "txn.state.pending",
            Self::Applied => "txn.state.applied",
            Self::RolledBack => "txn.state.rolledBack",
            Self::Failed => "txn.state.failed",
            Self::Recovering => "txn.state.recovering",
        }
    }

    pub fn needs_recovery(self) -> bool {
        matches!(self, Self::Pending | Self::Failed | Self::Recovering)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionOperation {
    pub kind: FileOperationKind,
    pub relative_target: String,
    /// Absolute target. Rollback re-validates it against `game_root`.
    pub target: PathBuf,
    pub source_file: Option<PathBuf>,
    pub inline_content: Option<String>,
    pub original_exists: bool,
    pub original_sha256: Option<String>,
    pub expected_existing_sha256: Option<String>,
    pub backup_file: Option<PathBuf>,
    pub new_sha256: Option<String>,
    pub size: Option<u64>,
    pub applied: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Transaction {
    pub id: String,
    pub schema_version: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub state: TransactionState,
    pub game_id: String,
    pub game_name: String,
    pub game_root: PathBuf,
    pub provider_id: String,
    pub provider_version: String,
    pub injection_method: String,
    pub operations: Vec<TransactionOperation>,
    pub error: Option<String>,
    pub rolled_back_at: Option<DateTime<Utc>>,
}

impl Transaction {
    pub fn applied_operations(&self) -> usize {
        self.operations
            .iter()
            .filter(|operation| operation.applied)
            .count()
    }

    pub fn backup_count(&self) -> usize {
        self.operations
            .iter()
            .filter(|operation| operation.backup_file.is_some())
            .count()
    }

    pub fn marked_applied(&self) -> bool {
        self.state == TransactionState::Applied
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TransactionSummary {
    pub id: String,
    pub state: TransactionState,
    pub created_at: DateTime<Utc>,
    pub game_id: String,
    pub game_name: String,
    pub provider_id: String,
    pub provider_version: String,
    pub operations: usize,
    pub applied_operations: usize,
}

impl From<&Transaction> for TransactionSummary {
    fn from(transaction: &Transaction) -> Self {
        Self {
            id: transaction.id.clone(),
            state: transaction.state,
            created_at: transaction.created_at,
            game_id: transaction.game_id.clone(),
            game_name: transaction.game_name.clone(),
            provider_id: transaction.provider_id.clone(),
            provider_version: transaction.provider_version.clone(),
            operations: transaction.operations.len(),
            applied_operations: transaction.applied_operations(),
        }
    }
}
