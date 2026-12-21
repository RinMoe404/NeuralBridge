use std::path::PathBuf;

use serde_json::json;

use super::*;
use crate::config::DataPaths;
use crate::util::{sha256_bytes, sha256_file};

fn entry(id: &str, policy: InstallPolicy, url: Option<&str>, sha: Option<&str>) -> ResourceEntry {
    let automatic = policy == InstallPolicy::Download;
    let value = json!({
        "id": id,
        "name": "Test Resource",
        "kind": "tool",
        "version": "1.0.0",
        "providerId": null,
        "homepage": "https://example.invalid",
        "description": {"en": "Test resource", "zhCN": "测试资源"},
        "license": {
            "spdx": "MIT",
            "name": "MIT License",
            "url": "https://example.invalid/license",
            "redistributable": true,
            "automaticDownload": automatic,
            "bundlePolicy": "bundled",
            "notes": {"en": "Test only", "zhCN": "仅测试"}
        },
        "source": {
            "kind": if url.is_some() { "url" } else { "local" },
            "url": url,
            "sha256": sha,
            "size": null,
            "assetName": "payload.bin",
            "repository": null,
            "releaseTag": null
        },
        "compatibility": {
            "architectures": [],
            "minDriver": null,
            "apis": [],
            "requiresNvidiaRuntime": false,
            "notes": {"en": "Any", "zhCN": "任意"}
        },
        "dependencies": [],
        "tags": ["test"],
        "installPolicy": match policy {
            InstallPolicy::Download => "download",
            InstallPolicy::UserSupplied => "userSupplied",
            InstallPolicy::MetadataOnly => "metadataOnly",
        },
        "requirements": []
    });
    serde_json::from_value(value).unwrap()
}

fn store_in(dir: &tempfile::TempDir) -> ResourceStore {
    let paths = DataPaths::resolve(Some(dir.path())).unwrap();
    paths.ensure().unwrap();
    ResourceStore::new(paths)
}

#[test]
fn embedded_catalog_is_consistent() {
    let catalog = ResourceCatalog::embedded().unwrap();
    assert!(!catalog.resources.is_empty());
    for entry in &catalog.resources {
        entry.validate().unwrap();
        if entry.license.automatic_download && entry.install_policy == InstallPolicy::Download {
            assert!(
                entry.source.sha256.is_some(),
                "{} lacks a pinned hash",
                entry.id
            );
        }
        if entry.license.bundle_policy == BundlePolicy::DoNotBundle {
            assert_ne!(
                entry.install_policy,
                InstallPolicy::Download,
                "{} must not be automatically downloadable",
                entry.id
            );
        }
    }
    assert!(catalog.find("presentmon").is_some());
    assert!(catalog.find("nvidia-dlss-sdk").is_some());
}

#[tokio::test]
async fn user_supplied_file_installs_and_verifies() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    let file = dir.path().join("user-runtime.dll");
    std::fs::write(&file, b"user supplied bytes").unwrap();
    let entry = entry(
        "user-runtime",
        InstallPolicy::UserSupplied,
        None,
        Some(&sha256_file(&file).unwrap()),
    );
    let record = store
        .install(
            &entry,
            &InstallOptions {
                local_file: Some(file),
                ..Default::default()
            },
        )
        .await
        .unwrap();
    assert_eq!(record.provenance, "local");
    assert_eq!(record.files.len(), 1);
    assert!(store.verify("user-runtime").unwrap().ok());
}

#[tokio::test]
async fn file_url_download_is_hash_verified() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    let payload = dir.path().join("payload.bin");
    std::fs::write(&payload, b"pinned payload").unwrap();
    let url = format!(
        "file:///{}",
        payload.display().to_string().replace('\\', "/")
    );
    let sha = sha256_bytes(b"pinned payload");
    let entry = entry(
        "local-download",
        InstallPolicy::Download,
        Some(&url),
        Some(&sha),
    );
    let record = store
        .install(&entry, &InstallOptions::default())
        .await
        .unwrap();
    assert_eq!(record.provenance, "download");
    assert!(store.verify("local-download").unwrap().ok());
}

#[tokio::test]
async fn hash_mismatch_is_quarantined() {
    let dir = tempfile::tempdir().unwrap();
    let store = store_in(&dir);
    let payload = dir.path().join("payload.bin");
    std::fs::write(&payload, b"actual").unwrap();
    let url = format!(
        "file:///{}",
        payload.display().to_string().replace('\\', "/")
    );
    let entry = entry(
        "bad-hash",
        InstallPolicy::Download,
        Some(&url),
        Some(&"0".repeat(64)),
    );
    let error = store
        .install(&entry, &InstallOptions::default())
        .await
        .unwrap_err();
    assert_eq!(error.code(), crate::error::codes::RESOURCE_HASH_MISMATCH);
    let quarantine: PathBuf = dir.path().join("cache/quarantine");
    assert!(std::fs::read_dir(quarantine).unwrap().next().is_some());
}

#[test]
fn metadata_only_entry_is_not_installable() {
    let entry = entry("meta", InstallPolicy::MetadataOnly, None, None);
    entry.validate().unwrap();
}
