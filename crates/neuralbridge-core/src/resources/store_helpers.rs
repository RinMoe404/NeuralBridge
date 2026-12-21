use std::path::{Path, PathBuf};

use chrono::Utc;

use crate::error::{NbError, Result, codes};
use crate::resources::records::InstalledFile;
use crate::util::sha256_file;

pub(super) fn hash_directory(dir: &Path) -> Result<Vec<InstalledFile>> {
    let mut files = Vec::new();
    for entry in walkdir::WalkDir::new(dir)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let relative = path
            .strip_prefix(dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
        let sha = sha256_file(path)?;
        files.push(InstalledFile {
            relative_path: relative,
            sha256: sha,
            size,
        });
    }
    files.sort_by(|a, b| a.relative_path.cmp(&b.relative_path));
    Ok(files)
}

pub(super) fn hash_mismatch(id: &str, expected: &str, actual: &str) -> NbError {
    NbError::new(
        codes::RESOURCE_HASH_MISMATCH,
        format!("SHA-256 mismatch for {id}"),
    )
    .with_detail("id", id)
    .with_detail("expected", expected)
    .with_detail("actual", actual)
}

pub(super) fn quarantine(path: &Path, quarantine_dir: &Path, id: &str) -> Result<PathBuf> {
    std::fs::create_dir_all(quarantine_dir)
        .map_err(|e| NbError::io(format!("create {}", quarantine_dir.display()), e))?;
    let name = format!(
        "{}-{}-{}.bin",
        id,
        Utc::now().format("%Y%m%d%H%M%S"),
        uuid::Uuid::new_v4()
    );
    let target = quarantine_dir.join(name);
    std::fs::rename(path, &target)
        .map_err(|e| NbError::io(format!("quarantine {}", path.display()), e))?;
    Ok(target)
}
