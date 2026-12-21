use std::fs::File;
use std::io::Read;
use std::path::Path;

use crate::error::{NbError, Result, codes};
use crate::util::path_guard::ensure_inside;

/// Extract a zip or 7z archive into `dest` after rejecting traversal and
/// symlink entries. The archive must already have been hash-verified.
pub fn extract_archive(archive: &Path, dest: &Path) -> Result<usize> {
    match archive
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .as_deref()
    {
        Some("zip") => extract_zip(archive, dest),
        Some("7z") => extract_7z(archive, dest),
        _ => Err(NbError::new(
            codes::IO_FAILURE,
            format!("unsupported archive type: {}", archive.display()),
        )),
    }
}

fn extract_zip(archive: &Path, dest: &Path) -> Result<usize> {
    std::fs::create_dir_all(dest)
        .map_err(|e| NbError::io(format!("create {}", dest.display()), e))?;
    let file =
        File::open(archive).map_err(|e| NbError::io(format!("open {}", archive.display()), e))?;
    let mut zip = zip::ZipArchive::new(file)
        .map_err(|e| NbError::from_source(codes::IO_FAILURE, "open zip archive", e))?;

    let mut count = 0usize;
    for index in 0..zip.len() {
        let mut entry = zip
            .by_index(index)
            .map_err(|e| NbError::from_source(codes::IO_FAILURE, "read zip entry", e))?;
        let Some(relative) = entry.enclosed_name() else {
            return Err(NbError::new(
                codes::DEPLOY_UNSAFE_PATH,
                format!("zip entry escapes the archive root: {}", entry.name()),
            ));
        };
        if let Some(mode) = entry.unix_mode()
            && mode & 0o170000 == 0o120000
        {
            return Err(NbError::new(
                codes::DEPLOY_UNSAFE_PATH,
                format!("zip entry is a symlink: {}", entry.name()),
            ));
        }
        let target = ensure_inside(dest, &dest.join(&relative))?;
        if entry.is_dir() {
            std::fs::create_dir_all(&target)
                .map_err(|e| NbError::io(format!("create {}", target.display()), e))?;
            continue;
        }
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| NbError::io(format!("create {}", parent.display()), e))?;
        }
        let mut output = File::create(&target)
            .map_err(|e| NbError::io(format!("create {}", target.display()), e))?;
        std::io::copy(&mut entry, &mut output)
            .map_err(|e| NbError::io(format!("extract {}", target.display()), e))?;
        count += 1;
    }
    Ok(count)
}

fn extract_7z(archive: &Path, dest: &Path) -> Result<usize> {
    std::fs::create_dir_all(dest)
        .map_err(|e| NbError::io(format!("create {}", dest.display()), e))?;
    let result = sevenz_rust::decompress_file(archive, dest).map_err(|e| {
        NbError::from_source(
            codes::IO_FAILURE,
            format!("extract {}", archive.display()),
            e,
        )
    });
    if result.is_err() {
        let _ = std::fs::remove_dir_all(dest);
        return result.map(|_| 0);
    }
    // The 7z library does not expose an enclosed-name API, so validate every
    // extracted path and reject symlinks after the fact.
    let mut count = 0usize;
    for entry in walkdir::WalkDir::new(dest)
        .follow_links(false)
        .into_iter()
        .flatten()
    {
        let path = entry.path();
        ensure_inside(dest, path)?;
        if entry.file_type().is_symlink() {
            return Err(NbError::new(
                codes::DEPLOY_UNSAFE_PATH,
                format!("7z extracted a symlink: {}", path.display()),
            ));
        }
        if entry.file_type().is_file() {
            let mut file =
                File::open(path).map_err(|e| NbError::io(format!("open {}", path.display()), e))?;
            let mut head = [0u8; 1];
            let _ = file.read(&mut head);
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn zip_traversal_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let archive = dir.path().join("evil.zip");
        {
            let file = File::create(&archive).unwrap();
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file("../escape.txt", zip::write::SimpleFileOptions::default())
                .unwrap();
            zip.write_all(b"x").unwrap();
            zip.finish().unwrap();
        }
        assert!(extract_zip(&archive, &dir.path().join("out")).is_err());
    }
}
