use std::path::{Path, PathBuf};

use crate::deploy::{FileOperationKind, PlannedOperation};
use crate::error::{NbError, Result, codes};
use crate::providers::HealthCheck;

pub(super) fn find_runtime(root: &Path) -> Option<PathBuf> {
    if root.join("nvngx_dlssnr.dll").is_file() {
        return Some(root.join("nvngx_dlssnr.dll"));
    }
    walkdir::WalkDir::new(root)
        .follow_links(false)
        .into_iter()
        .flatten()
        .find(|entry| {
            entry.file_type().is_file()
                && entry
                    .path()
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(|name| name.eq_ignore_ascii_case("nvngx_dlssnr.dll"))
                    .unwrap_or(false)
        })
        .map(|entry| entry.into_path())
}

pub(super) fn push_checked_file(
    operations: &mut Vec<PlannedOperation>,
    conflicts: &mut Vec<String>,
    deployment_root: &Path,
    relative: &str,
    source: &Path,
    description: &str,
) -> Result<()> {
    if !source.is_file() {
        return Err(NbError::new(
            codes::PROVIDER_HEALTH_FAILED,
            format!("provider file is missing: {}", source.display()),
        )
        .with_detail("path", source.display().to_string()));
    }
    if deployment_root.join(relative).exists() {
        conflicts.push(format!("target already exists: {relative}"));
        return Ok(());
    }
    operations.push(write_operation(relative, source, description.to_string()));
    Ok(())
}

pub(super) fn write_operation(
    relative: &str,
    source: &Path,
    description: String,
) -> PlannedOperation {
    PlannedOperation {
        kind: FileOperationKind::Write,
        relative_target: relative.to_string(),
        source_file: Some(source.to_path_buf()),
        inline_content: None,
        expected_existing_sha256: None,
        description,
    }
}

pub(super) fn check(name: &str, path: &Path, expected: &str) -> HealthCheck {
    HealthCheck {
        name: name.to_string(),
        ok: path.is_file(),
        detail: if path.is_file() {
            path.display().to_string()
        } else {
            format!("missing {expected}")
        },
    }
}

pub(super) fn set_ini_value(text: &str, section: &str, key: &str, value: &str) -> String {
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    let section_header = format!("[{section}]");
    let mut section_start = None;
    let mut section_end = lines.len();
    for (index, line) in lines.iter().enumerate() {
        if line.trim().eq_ignore_ascii_case(&section_header) {
            section_start = Some(index);
        } else if section_start.is_some()
            && line.trim_start().starts_with('[')
            && line.trim_end().ends_with(']')
        {
            section_end = index;
            break;
        }
    }
    let Some(start) = section_start else {
        if !lines.is_empty() && !lines.last().is_some_and(|line| line.trim().is_empty()) {
            lines.push(String::new());
        }
        lines.push(section_header);
        lines.push(format!("{key}={value}"));
        return lines.join("\n") + "\n";
    };
    for line in lines.iter_mut().take(section_end).skip(start + 1) {
        let trimmed = line.trim_start();
        if let Some((name, _)) = trimmed.split_once('=')
            && name.trim().eq_ignore_ascii_case(key)
        {
            *line = format!("{key}={value}");
            return lines.join("\n") + "\n";
        }
    }
    lines.insert(section_end, format!("{key}={value}"));
    lines.join("\n") + "\n"
}
