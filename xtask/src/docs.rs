use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::Result;

struct DocumentPair {
    relative: String,
    english: PathBuf,
    chinese: PathBuf,
    english_link: String,
    chinese_link: String,
}

pub fn docs_check() -> Result<bool> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("workspace root")
        .to_path_buf();
    let pairs = collect_pairs(&root)?;
    let mut problems = Vec::new();

    for pair in &pairs {
        if !pair.english.is_file() {
            problems.push(format!("{}: missing English document", pair.relative));
            continue;
        }
        if !pair.chinese.is_file() {
            problems.push(format!("{}: missing Chinese document", pair.relative));
            continue;
        }
        let english = std::fs::read_to_string(&pair.english)?;
        let chinese = std::fs::read_to_string(&pair.chinese)?;

        if !english.contains(&format!("[简体中文]({})", pair.english_link)) {
            problems.push(format!(
                "{}: English document lacks [简体中文]({})",
                pair.relative, pair.english_link
            ));
        }
        if !chinese.contains(&format!("[English]({})", pair.chinese_link)) {
            problems.push(format!(
                "{}: Chinese document lacks [English]({})",
                pair.relative, pair.chinese_link
            ));
        }

        let english_id = doc_id(&english);
        let chinese_id = doc_id(&chinese);
        if english_id.is_none() || chinese_id.is_none() {
            problems.push(format!(
                "{}: missing <!-- doc-id: ... --> marker",
                pair.relative
            ));
        } else if english_id != chinese_id {
            problems.push(format!("{}: doc-id markers differ", pair.relative));
        }

        let english_sections = heading_count(&english);
        let chinese_sections = heading_count(&chinese);
        if english_sections != chinese_sections {
            problems.push(format!(
                "{}: section count differs (English {english_sections}, Chinese {chinese_sections})",
                pair.relative
            ));
        }

        let english_hashes = hashes(&english);
        let chinese_hashes = hashes(&chinese);
        if english_hashes != chinese_hashes {
            problems.push(format!(
                "{}: SHA-256 pins differ between languages",
                pair.relative
            ));
        }
    }

    for problem in &problems {
        println!("error: {problem}");
    }
    if problems.is_empty() {
        println!("docs-check: OK ({} bilingual pair(s))", pairs.len());
        Ok(true)
    } else {
        println!("docs-check: {} problem(s)", problems.len());
        Ok(false)
    }
}

fn collect_pairs(root: &Path) -> Result<Vec<DocumentPair>> {
    let mut pairs = Vec::new();
    for (en, zh) in [
        ("README.md", "README.zh-CN.md"),
        ("CONTRIBUTING.md", "CONTRIBUTING.zh-CN.md"),
        ("CHANGELOG.md", "CHANGELOG.zh-CN.md"),
        ("SECURITY.md", "SECURITY.zh-CN.md"),
        ("THIRD_PARTY_NOTICES.md", "THIRD_PARTY_NOTICES.zh-CN.md"),
    ] {
        pairs.push(DocumentPair {
            relative: en.to_string(),
            english: root.join(en),
            chinese: root.join(zh),
            english_link: zh.to_string(),
            chinese_link: en.to_string(),
        });
    }

    let en_root = root.join("docs/en");
    let zh_root = root.join("docs/zh-CN");
    let english_docs = markdown_files(&en_root)?;
    let chinese_docs = markdown_files(&zh_root)?;
    let mut map: BTreeMap<String, (Option<PathBuf>, Option<PathBuf>)> = BTreeMap::new();
    for relative in english_docs {
        map.entry(relative.clone()).or_default().0 = Some(en_root.join(&relative));
    }
    for relative in chinese_docs {
        map.entry(relative.clone()).or_default().1 = Some(zh_root.join(&relative));
    }
    for (relative, (en, zh)) in map {
        let depth = relative.matches('/').count() + 1;
        let up = "../".repeat(depth);
        pairs.push(DocumentPair {
            relative: format!("docs/{relative}"),
            english: en.unwrap_or_else(|| en_root.join(&relative)),
            chinese: zh.unwrap_or_else(|| zh_root.join(&relative)),
            english_link: format!("{up}zh-CN/{relative}"),
            chinese_link: format!("{up}en/{relative}"),
        });
    }
    Ok(pairs)
}

fn markdown_files(root: &Path) -> Result<Vec<String>> {
    let mut files = Vec::new();
    if !root.is_dir() {
        return Ok(files);
    }
    for entry in walkdir::WalkDir::new(root).into_iter().flatten() {
        if entry.file_type().is_file()
            && entry.path().extension().and_then(|ext| ext.to_str()) == Some("md")
        {
            let relative = entry
                .path()
                .strip_prefix(root)
                .unwrap()
                .display()
                .to_string()
                .replace('\\', "/");
            files.push(relative);
        }
    }
    Ok(files)
}

fn doc_id(text: &str) -> Option<String> {
    let start = text.find("<!-- doc-id:")?;
    let rest = &text[start + "<!-- doc-id:".len()..];
    let end = rest.find("-->")?;
    Some(rest[..end].trim().to_string())
}

fn heading_count(text: &str) -> usize {
    text.lines().filter(|line| line.starts_with("## ")).count()
}

fn hashes(text: &str) -> BTreeSet<String> {
    let mut result = BTreeSet::new();
    for token in text.split(|c: char| !c.is_ascii_hexdigit()) {
        if token.len() == 64 {
            result.insert(token.to_ascii_lowercase());
        }
    }
    result
}
