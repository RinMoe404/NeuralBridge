use std::fs::File;
use std::path::Path;

use fs2::FileExt;

use crate::error::{NbError, Result};

/// Advisory exclusive lock guarding mutating operations. The lock is released
/// automatically when the handle is dropped.
pub struct ExclusiveLock {
    file: File,
}

impl ExclusiveLock {
    pub fn acquire(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| NbError::io(format!("create directory {}", parent.display()), e))?;
        }
        let file = File::create(path)
            .map_err(|e| NbError::io(format!("open lock {}", path.display()), e))?;
        file.try_lock_exclusive().map_err(|e| {
            NbError::new(
                crate::error::codes::IO_FAILURE,
                format!("another NeuralBridge process holds the data lock: {e}"),
            )
            .with_detail("lock", path.display().to_string())
        })?;
        Ok(Self { file })
    }
}

impl Drop for ExclusiveLock {
    fn drop(&mut self) {
        let _ = FileExt::unlock(&self.file);
    }
}
