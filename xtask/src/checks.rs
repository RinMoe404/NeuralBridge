use std::path::Path;

use anyhow::Result;

use neuralbridge_core::i18n::{audit_catalogs, catalog_summaries};

pub fn i18n_check() -> Result<bool> {
    let summaries = catalog_summaries();
    println!("locales:");
    for summary in &summaries {
        println!(
            "  {} ({}) {} messages{}",
            summary.locale,
            summary.display_name,
            summary.message_count,
            if summary.is_fallback {
                " [fallback]"
            } else {
                ""
            }
        );
    }
    let issues = audit_catalogs();
    if issues.is_empty() {
        println!("i18n-check: OK");
        return Ok(true);
    }
    println!("i18n-check: {} issue(s)", issues.len());
    for issue in &issues {
        println!(
            "  [{}] {} {}: {}",
            issue.locale, issue.kind, issue.key, issue.detail
        );
    }
    Ok(false)
}

pub fn line_check() -> Result<bool> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root");
    let mut violations = Vec::new();
    let mut advisories = Vec::new();
    for entry in walkdir::WalkDir::new(root)
        .into_iter()
        .filter_entry(|entry| {
            let name = entry.file_name().to_string_lossy();
            !matches!(name.as_ref(), "target" | ".git")
        })
        .flatten()
    {
        let path = entry.path();
        if path.extension().and_then(|ext| ext.to_str()) != Some("rs") {
            continue;
        }
        let count = std::fs::read_to_string(path)?.lines().count();
        let relative = path
            .strip_prefix(root)
            .unwrap_or(path)
            .display()
            .to_string();
        if count > 500 {
            violations.push(format!("{relative}: {count} lines (>500 hard limit)"));
        } else if count > 400 {
            advisories.push(format!("{relative}: {count} lines (>400 advisory limit)"));
        }
    }
    for advisory in &advisories {
        println!("warning: {advisory}");
    }
    for violation in &violations {
        println!("error: {violation}");
    }
    if violations.is_empty() {
        println!("linecheck: OK");
        Ok(true)
    } else {
        println!(
            "linecheck: {} file(s) exceed the 500-line hard limit",
            violations.len()
        );
        Ok(false)
    }
}
