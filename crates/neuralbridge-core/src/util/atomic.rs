use std::io::Write;
use std::path::Path;

use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::error::{NbError, Result};

/// Write bytes via a sibling temporary file, then rename. Never leaves a
/// half-written target behind.
pub fn atomic_write_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    let parent = path
        .parent()
        .ok_or_else(|| NbError::new(crate::error::codes::IO_FAILURE, "path has no parent"))?;
    std::fs::create_dir_all(parent)
        .map_err(|e| NbError::io(format!("create directory {}", parent.display()), e))?;

    let temp = parent.join(format!(
        ".{}.{}.tmp",
        path.file_name().and_then(|n| n.to_str()).unwrap_or("file"),
        uuid::Uuid::new_v4()
    ));

    let result = (|| -> Result<()> {
        {
            let mut file = std::fs::File::create(&temp)
                .map_err(|e| NbError::io(format!("create {}", temp.display()), e))?;
            file.write_all(bytes)
                .map_err(|e| NbError::io(format!("write {}", temp.display()), e))?;
            file.flush()
                .map_err(|e| NbError::io(format!("flush {}", temp.display()), e))?;
            file.sync_all()
                .map_err(|e| NbError::io(format!("sync {}", temp.display()), e))?;
        }
        if path.exists() {
            // Windows may refuse to overwrite on rename; removing first keeps the
            // operation deterministic. The temp file is already fully durable.
            std::fs::remove_file(path)
                .map_err(|e| NbError::io(format!("remove {}", path.display()), e))?;
        }
        std::fs::rename(&temp, path)
            .map_err(|e| NbError::io(format!("commit {}", path.display()), e))?;
        Ok(())
    })();

    if result.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    result
}

pub fn atomic_write_text(path: &Path, text: &str) -> Result<()> {
    atomic_write_bytes(path, text.as_bytes())
}

pub fn atomic_write_json<T: Serialize>(path: &Path, value: &T) -> Result<()> {
    let json =
        serde_json::to_string_pretty(value).map_err(|e| NbError::json("serialize JSON", e))?;
    atomic_write_text(path, &(json + "\n"))
}

pub fn read_json<T: DeserializeOwned>(path: &Path) -> Result<T> {
    let text = std::fs::read_to_string(path)
        .map_err(|e| NbError::io(format!("read {}", path.display()), e))?;
    serde_json::from_str(&text).map_err(|e| NbError::json(format!("parse {}", path.display()), e))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn atomic_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("nested/value.json");
        atomic_write_json(&file, &serde_json::json!({"a": 1})).unwrap();
        let value: serde_json::Value = read_json(&file).unwrap();
        assert_eq!(value["a"], 1);
        assert!(
            !dir.path()
                .join("nested")
                .read_dir()
                .unwrap()
                .any(|e| { e.unwrap().file_name().to_string_lossy().ends_with(".tmp") })
        );
    }
}
