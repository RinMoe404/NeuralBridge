use std::path::Path;

use crate::error::{NbError, Result, codes};
use crate::transactions::TransactionOperation;
use crate::util::{atomic_write_bytes, atomic_write_text, sha256_bytes, sha256_file};

pub(super) fn write_payload(operation: &TransactionOperation, target: &Path) -> Result<String> {
    if let Some(content) = &operation.inline_content {
        atomic_write_text(target, content)?;
        return Ok(sha256_bytes(content.as_bytes()));
    }
    let source = operation
        .source_file
        .as_deref()
        .ok_or_else(|| NbError::new(codes::IO_FAILURE, "operation has no payload source"))?;
    let bytes =
        std::fs::read(source).map_err(|e| NbError::io(format!("read {}", source.display()), e))?;
    atomic_write_bytes(target, &bytes)?;
    Ok(sha256_bytes(&bytes))
}

pub(super) fn copy_file_verified(
    source: &Path,
    target: &Path,
    expected: Option<&str>,
) -> Result<()> {
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| NbError::io(format!("create {}", parent.display()), e))?;
    }
    std::fs::copy(source, target).map_err(|e| {
        NbError::io(
            format!("backup {} -> {}", source.display(), target.display()),
            e,
        )
    })?;
    let hash = sha256_file(target)?;
    if let Some(expected) = expected
        && !hash.eq_ignore_ascii_case(expected)
    {
        return Err(NbError::new(
            codes::IO_FAILURE,
            format!("backup verification failed for {}", source.display()),
        )
        .with_detail("path", source.display().to_string()));
    }
    Ok(())
}

pub(super) fn restore_file(backup: &Path, target: &Path, expected: Option<&str>) -> Result<()> {
    let bytes = std::fs::read(backup)
        .map_err(|e| NbError::io(format!("read backup {}", backup.display()), e))?;
    atomic_write_bytes(target, &bytes)?;
    let hash = sha256_file(target)?;
    if let Some(expected) = expected
        && !hash.eq_ignore_ascii_case(expected)
    {
        return Err(NbError::new(
            codes::IO_FAILURE,
            format!("restored file hash mismatch: {}", target.display()),
        )
        .with_detail("path", target.display().to_string()));
    }
    Ok(())
}

pub(super) fn target_modified(relative: &str) -> NbError {
    NbError::new(
        codes::DEPLOY_TARGET_MODIFIED,
        format!("deployment target changed after planning: {relative}"),
    )
    .with_detail("path", relative)
}

pub(super) fn rollback_conflict(relative: &str) -> NbError {
    NbError::new(
        codes::TRANSACTION_ROLLBACK_CONFLICT,
        format!("cannot roll back: file was modified after deployment: {relative}"),
    )
    .with_detail("path", relative)
}
