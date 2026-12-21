use chrono::Utc;
use serde::Serialize;

use crate::config::{DataPaths, NeuralBridgeConfig};
use crate::deploy::{
    DeployedFile, DeploymentPlan, DeploymentRecord, DeploymentState, FileOperationKind,
    validate_confirmation, validate_game_target,
};
use crate::error::{NbError, Result};
use crate::games::GameInfo;
use crate::transactions::{Transaction, TransactionService};
use crate::util::sha256_file;

pub struct DeploymentService {
    paths: DataPaths,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeploymentStatus {
    pub transaction_id: String,
    pub game_id: String,
    pub provider_id: String,
    pub applied_at: chrono::DateTime<Utc>,
    pub checked: usize,
    pub modified_files: Vec<String>,
    pub missing_files: Vec<String>,
}

impl DeploymentStatus {
    pub fn healthy(&self) -> bool {
        self.modified_files.is_empty() && self.missing_files.is_empty()
    }
}

impl DeploymentService {
    pub fn new(paths: DataPaths) -> Self {
        Self { paths }
    }

    /// Apply a validated plan in a backup-backed transaction. A failure
    /// triggers an automatic rollback before the error is returned.
    pub fn apply(
        &self,
        plan: &DeploymentPlan,
        game: &GameInfo,
        config: &NeuralBridgeConfig,
        confirmed: bool,
    ) -> Result<DeploymentRecord> {
        validate_confirmation(confirmed)?;
        validate_game_target(game, config)?;
        plan.validate()?;

        let transactions = TransactionService::new(self.paths.clone());
        let transaction = transactions.begin(plan)?;
        let transaction_id = transaction.id.clone();
        let transaction = match transactions.apply(transaction) {
            Ok(transaction) => transaction,
            Err(error) => {
                let _ = transactions.rollback(&transaction_id);
                return Err(error);
            }
        };
        let record = record_from_transaction(&transaction, game, plan)?;

        let mut state = DeploymentState::load(&self.paths)?;
        state.deployments.retain(|existing| {
            !(existing.game_id.eq_ignore_ascii_case(&record.game_id)
                && existing
                    .provider_id
                    .eq_ignore_ascii_case(&record.provider_id))
        });
        state.deployments.push(record.clone());
        state.save(&self.paths)?;
        Ok(record)
    }

    pub fn rollback(&self, transaction_id: &str) -> Result<Transaction> {
        let transactions = TransactionService::new(self.paths.clone());
        let transaction = transactions.rollback(transaction_id)?;
        if let Some(adapter) = crate::providers::adapter_for(&transaction.provider_id) {
            let removed = adapter.cleanup_after_rollback(&transaction.game_root);
            if !removed.is_empty() {
                tracing::info!(
                    "cleaned provider runtime artifacts after rollback: {}",
                    removed.join(", ")
                );
            }
        }
        let mut state = DeploymentState::load(&self.paths)?;
        state
            .deployments
            .retain(|record| !record.transaction_id.eq_ignore_ascii_case(transaction_id));
        state.save(&self.paths)?;
        Ok(transaction)
    }

    pub fn status(&self) -> Result<Vec<DeploymentStatus>> {
        let state = DeploymentState::load(&self.paths)?;
        let mut reports = Vec::new();
        for record in state.deployments {
            let mut modified = Vec::new();
            let mut missing = Vec::new();
            for file in &record.files {
                let target = record.game_root.join(&file.relative_path);
                if !target.exists() {
                    missing.push(file.relative_path.clone());
                    continue;
                }
                match sha256_file(&target) {
                    Ok(hash) if hash.eq_ignore_ascii_case(&file.sha256) => {}
                    Ok(_) => modified.push(file.relative_path.clone()),
                    Err(_) => modified.push(file.relative_path.clone()),
                }
            }
            reports.push(DeploymentStatus {
                transaction_id: record.transaction_id,
                game_id: record.game_id,
                provider_id: record.provider_id,
                applied_at: record.applied_at,
                checked: record.files.len(),
                modified_files: modified,
                missing_files: missing,
            });
        }
        Ok(reports)
    }

    pub fn transaction_service(&self) -> TransactionService {
        TransactionService::new(self.paths.clone())
    }
}

fn record_from_transaction(
    transaction: &Transaction,
    game: &GameInfo,
    plan: &DeploymentPlan,
) -> Result<DeploymentRecord> {
    let mut files = Vec::new();
    for operation in &transaction.operations {
        if operation.kind == FileOperationKind::Delete {
            continue;
        }
        let Some(hash) = &operation.new_sha256 else {
            return Err(NbError::new(
                crate::error::codes::IO_FAILURE,
                format!(
                    "transaction operation has no hash: {}",
                    operation.relative_target
                ),
            ));
        };
        files.push(DeployedFile {
            relative_path: operation.relative_target.clone(),
            sha256: hash.clone(),
            size: operation.size.unwrap_or(0),
        });
    }
    Ok(DeploymentRecord {
        transaction_id: transaction.id.clone(),
        game_id: game.id.clone(),
        game_name: game.name.clone(),
        game_root: plan.game_root.clone(),
        provider_id: plan.provider_id.clone(),
        provider_version: plan.provider_version.clone(),
        applied_at: Utc::now(),
        files,
    })
}
