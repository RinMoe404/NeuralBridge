use std::path::{Path, PathBuf};

use chrono::Utc;

use super::io::{
    copy_file_verified, restore_file, rollback_conflict, target_modified, write_payload,
};
use crate::config::DataPaths;
use crate::deploy::{DeploymentPlan, FileOperationKind};
use crate::error::{NbError, Result, codes};
use crate::transactions::{
    SCHEMA_VERSION, Transaction, TransactionOperation, TransactionState, TransactionSummary,
};
use crate::util::path_guard::ensure_safe_deployment_target;
use crate::util::{ExclusiveLock, atomic_write_json, read_json, sha256_file};

pub struct TransactionService {
    paths: DataPaths,
}

impl TransactionService {
    pub fn new(paths: DataPaths) -> Self {
        Self { paths }
    }

    fn file(&self, id: &str) -> PathBuf {
        self.paths.transactions_dir().join(format!("{id}.json"))
    }

    pub fn list(&self) -> Result<Vec<TransactionSummary>> {
        let dir = self.paths.transactions_dir();
        if !dir.is_dir() {
            return Ok(Vec::new());
        }
        let mut result = Vec::new();
        for entry in std::fs::read_dir(&dir)
            .map_err(|e| NbError::io(format!("read {}", dir.display()), e))?
            .flatten()
        {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            match read_json::<Transaction>(&path) {
                Ok(transaction) => result.push(TransactionSummary::from(&transaction)),
                Err(error) => {
                    tracing::warn!("unreadable transaction {}: {}", path.display(), error);
                }
            }
        }
        result.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(result)
    }

    pub fn load(&self, id: &str) -> Result<Transaction> {
        let path = self.file(id);
        if !path.exists() {
            return Err(NbError::not_found(
                codes::TRANSACTION_NOT_FOUND,
                "transaction",
                id,
            ));
        }
        read_json(&path)
    }

    fn save(&self, transaction: &mut Transaction) -> Result<()> {
        transaction.updated_at = Utc::now();
        atomic_write_json(&self.file(&transaction.id), transaction)
    }

    pub fn begin(&self, plan: &DeploymentPlan) -> Result<Transaction> {
        plan.validate()?;
        let id = uuid::Uuid::new_v4().to_string();
        let backups = self.paths.backups_dir().join(&id);
        let mut operations = Vec::new();
        for (index, planned) in plan.operations.iter().enumerate() {
            let target = ensure_safe_deployment_target(
                &plan.game_root,
                Path::new(&planned.relative_target),
            )?;
            let exists = target.exists();
            let actual = if exists {
                Some(sha256_file(&target)?)
            } else {
                None
            };
            if planned.kind == FileOperationKind::Write && exists {
                return Err(target_modified(&planned.relative_target));
            }
            if planned.kind != FileOperationKind::Write && !exists {
                return Err(target_modified(&planned.relative_target));
            }
            if let Some(expected) = &planned.expected_existing_sha256
                && actual.as_deref() != Some(expected.as_str())
            {
                return Err(target_modified(&planned.relative_target));
            }
            let backup_file = (planned.kind != FileOperationKind::Write && exists)
                .then(|| backups.join(format!("{index:04}.bin")));
            operations.push(TransactionOperation {
                kind: planned.kind,
                relative_target: planned.relative_target.clone(),
                target,
                source_file: planned.source_file.clone(),
                inline_content: planned.inline_content.clone(),
                original_exists: exists,
                original_sha256: actual,
                expected_existing_sha256: planned.expected_existing_sha256.clone(),
                backup_file,
                new_sha256: None,
                size: None,
                applied: false,
            });
        }

        let mut transaction = Transaction {
            id,
            schema_version: SCHEMA_VERSION.to_string(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
            state: TransactionState::Pending,
            game_id: plan.game_id.clone(),
            game_name: plan.game_name.clone(),
            game_root: plan.game_root.clone(),
            provider_id: plan.provider_id.clone(),
            provider_version: plan.provider_version.clone(),
            injection_method: plan.injection_method.clone(),
            operations,
            error: None,
            rolled_back_at: None,
        };
        self.save(&mut transaction)?;
        Ok(transaction)
    }

    pub fn apply(&self, mut transaction: Transaction) -> Result<Transaction> {
        let _lock = ExclusiveLock::acquire(&self.paths.lock_file())?;
        if transaction.state == TransactionState::Applied {
            return Ok(transaction);
        }
        if transaction.state == TransactionState::RolledBack {
            return Err(NbError::new(
                codes::TRANSACTION_ROLLBACK_CONFLICT,
                "cannot apply a rolled-back transaction",
            ));
        }
        for index in 0..transaction.operations.len() {
            if transaction.operations[index].applied {
                continue;
            }
            let operation = transaction.operations[index].clone();
            let target = ensure_safe_deployment_target(
                &transaction.game_root,
                Path::new(&operation.relative_target),
            )?;
            let result = self.apply_operation(&operation, &target);
            match result {
                Ok((new_sha, size)) => {
                    let operation = &mut transaction.operations[index];
                    operation.applied = true;
                    operation.new_sha256 = new_sha;
                    operation.size = size;
                    self.save(&mut transaction)?;
                }
                Err(error) => {
                    transaction.state = TransactionState::Failed;
                    transaction.error = Some(error.message().to_string());
                    let _ = self.save(&mut transaction);
                    return Err(error);
                }
            }
        }
        transaction.state = TransactionState::Applied;
        transaction.error = None;
        self.save(&mut transaction)?;
        Ok(transaction)
    }

    fn apply_operation(
        &self,
        operation: &TransactionOperation,
        target: &Path,
    ) -> Result<(Option<String>, Option<u64>)> {
        let current = if target.exists() {
            Some(sha256_file(target)?)
        } else {
            None
        };
        match operation.kind {
            FileOperationKind::Write => {
                if current.is_some() {
                    return Err(target_modified(&operation.relative_target));
                }
            }
            FileOperationKind::Replace | FileOperationKind::Delete => {
                if current.as_deref() != operation.original_sha256.as_deref() {
                    return Err(target_modified(&operation.relative_target));
                }
                if let Some(backup) = &operation.backup_file {
                    copy_file_verified(target, backup, operation.original_sha256.as_deref())?;
                }
            }
        }

        match operation.kind {
            FileOperationKind::Delete => {
                std::fs::remove_file(target)
                    .map_err(|e| NbError::io(format!("delete {}", target.display()), e))?;
                Ok((None, None))
            }
            FileOperationKind::Write | FileOperationKind::Replace => {
                let sha = write_payload(operation, target)?;
                let size = target.metadata().ok().map(|metadata| metadata.len());
                Ok((Some(sha), size))
            }
        }
    }

    pub fn rollback(&self, id: &str) -> Result<Transaction> {
        let _lock = ExclusiveLock::acquire(&self.paths.lock_file())?;
        let mut transaction = self.load(id)?;
        if transaction.state == TransactionState::RolledBack {
            return Ok(transaction);
        }
        for index in (0..transaction.operations.len()).rev() {
            if !transaction.operations[index].applied {
                continue;
            }
            let operation = transaction.operations[index].clone();
            let target = ensure_safe_deployment_target(
                &transaction.game_root,
                Path::new(&operation.relative_target),
            )?;
            let current = if target.exists() {
                Some(sha256_file(&target)?)
            } else {
                None
            };
            let result = self.rollback_operation(
                &operation,
                &target,
                current.as_deref(),
                &transaction.game_root,
            );
            match result {
                Ok(()) => {
                    transaction.operations[index].applied = false;
                    self.save(&mut transaction)?;
                }
                Err(error) => {
                    transaction.state = TransactionState::Recovering;
                    transaction.error = Some(error.message().to_string());
                    let _ = self.save(&mut transaction);
                    return Err(error);
                }
            }
        }
        transaction.state = TransactionState::RolledBack;
        transaction.rolled_back_at = Some(Utc::now());
        transaction.error = None;
        self.save(&mut transaction)?;
        Ok(transaction)
    }

    fn rollback_operation(
        &self,
        operation: &TransactionOperation,
        target: &Path,
        current: Option<&str>,
        game_root: &Path,
    ) -> Result<()> {
        match operation.kind {
            FileOperationKind::Write => {
                if let Some(current) = current {
                    if Some(current) != operation.new_sha256.as_deref() {
                        return Err(rollback_conflict(&operation.relative_target));
                    }
                    std::fs::remove_file(target)
                        .map_err(|e| NbError::io(format!("delete {}", target.display()), e))?;
                    prune_empty_parents(target.parent(), game_root);
                }
                Ok(())
            }
            FileOperationKind::Replace | FileOperationKind::Delete => {
                if operation.kind == FileOperationKind::Delete && current.is_some() {
                    return Err(rollback_conflict(&operation.relative_target));
                }
                if let (Some(current), Some(new)) = (current, operation.new_sha256.as_deref())
                    && current != new
                    && operation.original_sha256.as_deref() != Some(current)
                {
                    return Err(rollback_conflict(&operation.relative_target));
                }
                let Some(backup) = &operation.backup_file else {
                    return Err(rollback_conflict(&operation.relative_target));
                };
                restore_file(backup, target, operation.original_sha256.as_deref())
            }
        }
    }

    /// Interrupted transactions that need `recover` to roll back.
    pub fn recoverable(&self) -> Result<Vec<TransactionSummary>> {
        Ok(self
            .list()?
            .into_iter()
            .filter(|summary| summary.state.needs_recovery())
            .collect())
    }

    pub fn recover_all(&self) -> Result<Vec<String>> {
        let mut recovered = Vec::new();
        for summary in self.recoverable()? {
            self.rollback(&summary.id)?;
            recovered.push(summary.id);
        }
        Ok(recovered)
    }

    /// Verify that recorded backup hashes still match the files on disk.
    pub fn verify(&self, id: &str) -> Result<Vec<String>> {
        let transaction = self.load(id)?;
        let mut failures = Vec::new();
        for operation in &transaction.operations {
            if let Some(backup) = &operation.backup_file {
                if !backup.exists() {
                    failures.push(format!("missing backup: {}", operation.relative_target));
                    continue;
                }
                match sha256_file(backup) {
                    Ok(hash) if Some(hash.as_str()) == operation.original_sha256.as_deref() => {}
                    Ok(_) => failures.push(format!(
                        "backup hash mismatch: {}",
                        operation.relative_target
                    )),
                    Err(error) => failures.push(format!(
                        "{}: {}",
                        operation.relative_target,
                        error.message()
                    )),
                }
            }
        }
        Ok(failures)
    }
}

/// Remove directories created by a deployment once they become empty. Stops at
/// the game root and never removes a non-empty directory.
fn prune_empty_parents(mut current: Option<&Path>, game_root: &Path) {
    let root = crate::util::path_guard::resolve_real_path(game_root)
        .unwrap_or_else(|_| game_root.to_path_buf());
    while let Some(directory) = current {
        if directory == root || !directory.starts_with(&root) {
            break;
        }
        if std::fs::remove_dir(directory).is_err() {
            break;
        }
        current = directory.parent();
    }
}
