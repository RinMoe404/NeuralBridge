use std::path::{Component, Path, PathBuf};

use crate::error::{NbError, Result};

fn normalize_for_compare(path: &Path) -> String {
    let mut text = path.to_string_lossy().replace('/', "\\");
    // Strip the verbatim prefix that canonicalize returns on Windows.
    if let Some(stripped) = text.strip_prefix(r"\\?\") {
        text = stripped.to_string();
    }
    text.to_ascii_lowercase()
}

fn is_same_or_descendant(candidate: &str, root: &str) -> bool {
    if candidate == root {
        return true;
    }
    candidate
        .strip_prefix(root)
        .is_some_and(|rest| rest.starts_with('\\') || rest.is_empty())
}

/// Reject paths that resolve inside the Windows directory or contain Windows
/// system component names. The check is intentionally conservative.
pub fn is_windows_system_path(path: &Path) -> bool {
    let normalized = normalize_for_compare(path);
    let segments: Vec<&str> = normalized.split('\\').filter(|s| !s.is_empty()).collect();
    if segments.iter().copied().any(|segment| {
        matches!(
            segment,
            "system32" | "syswow64" | "winsxs" | "drivers" | "winhttp.dll"
        )
    }) {
        return true;
    }

    if let Ok(system_root) = std::env::var("SystemRoot") {
        let root = normalize_for_compare(Path::new(&system_root));
        if is_same_or_descendant(&normalized, &root) {
            return true;
        }
    }
    false
}

/// Canonicalize the deepest existing ancestor of `path` and append the
/// remaining components lexically. Symlinks in existing ancestors are resolved.
pub fn resolve_real_path(path: &Path) -> Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map_err(|e| NbError::io("read current directory", e))?
            .join(path)
    };

    let mut existing = absolute.clone();
    let mut trailing: Vec<std::ffi::OsString> = Vec::new();
    while !existing.exists() {
        let Some(name) = existing.file_name() else {
            break;
        };
        trailing.push(name.to_os_string());
        existing.pop();
    }

    let canonical = std::fs::canonicalize(&existing)
        .map_err(|e| NbError::io(format!("canonicalize {}", existing.display()), e))?;
    let mut result = canonical;
    for component in trailing.into_iter().rev() {
        result.push(component);
    }
    Ok(result)
}

/// Ensure a target path stays inside `root` **after** symlink resolution.
pub fn ensure_inside(root: &Path, target: &Path) -> Result<PathBuf> {
    if !root.exists() {
        return Err(NbError::new(
            crate::error::codes::DEPLOY_UNSAFE_PATH,
            format!("root does not exist: {}", root.display()),
        ));
    }
    let root_real = resolve_real_path(root)?;
    if is_windows_system_path(&root_real) {
        return Err(NbError::new(
            crate::error::codes::DEPLOY_UNSAFE_PATH,
            format!(
                "refusing to write into a Windows system directory: {}",
                root.display()
            ),
        )
        .with_detail("path", root.display().to_string()));
    }

    let target_real = resolve_real_path(target)?;
    let root_text = normalize_for_compare(&root_real);
    let target_text = normalize_for_compare(&target_real);
    if !is_same_or_descendant(&target_text, &root_text) {
        return Err(NbError::new(
            crate::error::codes::DEPLOY_UNSAFE_PATH,
            format!("target escapes the allowed root: {}", target.display()),
        )
        .with_detail("path", target.display().to_string())
        .with_detail("root", root.display().to_string()));
    }

    if let Some(parent) = target_real.parent()
        && parent.exists()
        && parent
            .symlink_metadata()
            .map(|m| m.file_type().is_symlink())
            .unwrap_or(false)
    {
        return Err(NbError::new(
            crate::error::codes::DEPLOY_UNSAFE_PATH,
            format!(
                "symlinked parent directory is not allowed: {}",
                parent.display()
            ),
        ));
    }

    Ok(target_real)
}

/// Deployment-specific guard: the game root must exist, the relative target
/// must not escape it, no component may be absolute or contain `..`, and the
/// final path must not live in a Windows-owned location.
pub fn ensure_safe_deployment_target(game_root: &Path, relative_target: &Path) -> Result<PathBuf> {
    for component in relative_target.components() {
        match component {
            Component::Normal(_) => {}
            Component::CurDir => {}
            _ => {
                return Err(NbError::new(
                    crate::error::codes::DEPLOY_UNSAFE_PATH,
                    format!(
                        "deployment target must be a relative path without '..': {}",
                        relative_target.display()
                    ),
                ));
            }
        }
    }

    let joined = game_root.join(relative_target);
    if is_windows_system_path(&joined) {
        return Err(NbError::new(
            crate::error::codes::DEPLOY_UNSAFE_PATH,
            format!(
                "refusing to modify a Windows system path: {}",
                joined.display()
            ),
        ));
    }
    ensure_inside(game_root, &joined)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_parent_traversal() {
        let dir = tempfile::tempdir().unwrap();
        let err = ensure_safe_deployment_target(dir.path(), Path::new("../escape.dll"));
        assert!(err.is_err());
    }

    #[test]
    fn accepts_nested_relative_target() {
        let dir = tempfile::tempdir().unwrap();
        let target = ensure_safe_deployment_target(dir.path(), Path::new("sub/thing.dll")).unwrap();
        assert!(target.starts_with(std::fs::canonicalize(dir.path()).unwrap()));
    }
}
