use std::path::{Path, PathBuf};

use chrono::Utc;

use super::store_helpers::{hash_directory, hash_mismatch, quarantine};
use crate::config::DataPaths;
use crate::error::{NbError, Result, codes};
use crate::resources::records::{InstallOptions, InstalledIndex, InstalledResource, VerifyReport};
use crate::resources::{ResourceCatalog, ResourceEntry, SCHEMA_VERSION, download_to, is_sha256};
use crate::util::{atomic_write_json, read_json, sha256_file};

pub struct ResourceStore {
    paths: DataPaths,
}

impl ResourceStore {
    pub fn new(paths: DataPaths) -> Self {
        Self { paths }
    }

    pub fn load_index(&self) -> Result<InstalledIndex> {
        let file = self.paths.resources_file();
        if !file.exists() {
            return Ok(InstalledIndex {
                schema_version: SCHEMA_VERSION.to_string(),
                resources: Vec::new(),
                updated_at: Utc::now(),
            });
        }
        read_json(&file)
    }

    fn save_index(&self, index: &InstalledIndex) -> Result<()> {
        let mut index = index.clone();
        index.updated_at = Utc::now();
        atomic_write_json(&self.paths.resources_file(), &index)
    }

    pub fn find(&self, id: &str) -> Result<Option<InstalledResource>> {
        Ok(self
            .load_index()?
            .resources
            .into_iter()
            .find(|resource| resource.id.eq_ignore_ascii_case(id)))
    }

    pub async fn install(
        &self,
        entry: &ResourceEntry,
        options: &InstallOptions,
    ) -> Result<InstalledResource> {
        entry.validate()?;
        let temp_root = self
            .paths
            .resource_cache_dir()
            .join(&entry.id)
            .join(format!(".tmp-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&temp_root)
            .map_err(|e| NbError::io(format!("create {}", temp_root.display()), e))?;

        let result = self.install_inner(entry, options, &temp_root).await;
        match result {
            Ok((sha, payload, provenance, source_url)) => {
                let content_dir = temp_root.join("content");
                if !content_dir.is_dir() {
                    std::fs::create_dir_all(&content_dir)
                        .map_err(|e| NbError::io(format!("create {}", content_dir.display()), e))?;
                }
                if let Some(payload) = payload
                    && payload.parent() == Some(temp_root.as_path())
                {
                    let file_name = payload.file_name().unwrap_or_default().to_os_string();
                    let target = content_dir.join(file_name);
                    std::fs::rename(&payload, &target).map_err(|e| {
                        NbError::io(format!("move payload {}", target.display()), e)
                    })?;
                }

                let files = hash_directory(&content_dir)?;
                if files.is_empty() {
                    return Err(NbError::new(
                        codes::IO_FAILURE,
                        "resource content is empty after installation",
                    )
                    .with_detail("id", entry.id.as_str()));
                }

                let final_dir = self
                    .paths
                    .resource_cache_dir()
                    .join(&entry.id)
                    .join(&entry.version);
                if final_dir.exists() {
                    std::fs::remove_dir_all(&final_dir)
                        .map_err(|e| NbError::io(format!("remove {}", final_dir.display()), e))?;
                }
                std::fs::rename(&temp_root, &final_dir)
                    .map_err(|e| NbError::io(format!("commit {}", final_dir.display()), e))?;

                let content = final_dir.join("content");
                let record = InstalledResource {
                    id: entry.id.clone(),
                    name: entry.name.clone(),
                    version: entry.version.clone(),
                    kind: entry.kind,
                    sha256: sha,
                    content_dir: content,
                    files,
                    license_spdx: entry.license.spdx.clone(),
                    license_name: entry.license.name.clone(),
                    license_notes: entry.license.notes.clone(),
                    redistributable: entry.license.redistributable,
                    source_url,
                    installed_at: Utc::now(),
                    provenance,
                };
                let mut index = self.load_index()?;
                index.resources.retain(|existing| {
                    !(existing.id.eq_ignore_ascii_case(&record.id)
                        && existing.version == record.version)
                });
                index.resources.push(record.clone());
                self.save_index(&index)?;
                Ok(record)
            }
            Err(error) => {
                let _ = std::fs::remove_dir_all(&temp_root);
                Err(error)
            }
        }
    }

    async fn install_inner(
        &self,
        entry: &ResourceEntry,
        options: &InstallOptions,
        temp_root: &Path,
    ) -> Result<(String, Option<PathBuf>, String, Option<String>)> {
        use crate::resources::InstallPolicy;

        match entry.install_policy {
            InstallPolicy::MetadataOnly => {
                return Err(NbError::new(
                    codes::RESOURCE_LICENSE_BLOCKED,
                    format!("resource {} is metadata-only", entry.id),
                )
                .with_detail("id", entry.id.as_str())
                .with_detail(
                    "detail",
                    "metadata-only catalog entry; no artifact is distributed",
                ));
            }
            InstallPolicy::UserSupplied => {
                let local = options.local_file.as_deref().ok_or_else(|| {
                    NbError::new(
                        codes::RESOURCE_LICENSE_BLOCKED,
                        format!("resource {} requires a user-supplied file", entry.id),
                    )
                    .with_detail("id", entry.id.as_str())
                    .with_detail("detail", "pass --local-file to install a user-owned copy")
                })?;
                let metadata = std::fs::metadata(local)
                    .map_err(|e| NbError::io(format!("stat {}", local.display()), e))?;
                if !metadata.is_file() {
                    return Err(NbError::new(
                        codes::IO_FAILURE,
                        format!("not a file: {}", local.display()),
                    ));
                }
                let name = local
                    .file_name()
                    .map(|n| n.to_os_string())
                    .unwrap_or_else(|| "payload.bin".into());
                let payload = temp_root.join(name);
                tokio::fs::copy(local, &payload)
                    .await
                    .map_err(|e| NbError::io(format!("copy {}", local.display()), e))?;
                let sha = sha256_file(&payload)?;
                let expected = options
                    .expected_sha256
                    .as_deref()
                    .or(entry.source.sha256.as_deref());
                if let Some(expected) = expected
                    && !sha.eq_ignore_ascii_case(expected)
                {
                    let _ = std::fs::remove_file(&payload);
                    return Err(hash_mismatch(&entry.id, expected, &sha));
                }
                self.prepare_content(entry, &payload, temp_root)?;
                let payload = payload.exists().then_some(payload);
                Ok((sha, payload, "local".to_string(), None))
            }
            InstallPolicy::Download => {
                if !entry.license.automatic_download {
                    return Err(NbError::new(
                        codes::RESOURCE_LICENSE_BLOCKED,
                        format!("automatic download is disabled for {}", entry.id),
                    )
                    .with_detail("id", entry.id.as_str())
                    .with_detail("detail", "license policy disables automatic download"));
                }
                let url = options
                    .source_override
                    .clone()
                    .or_else(|| entry.source.url.clone())
                    .ok_or_else(|| {
                        NbError::new(
                            codes::RESOURCE_DOWNLOAD_FAILED,
                            format!("no download URL for {}", entry.id),
                        )
                        .with_detail("id", entry.id.as_str())
                        .with_detail("detail", "catalog source URL is missing")
                    })?;
                let expected = entry.source.sha256.as_deref().ok_or_else(|| {
                    NbError::new(
                        codes::RESOURCE_HASH_MISSING,
                        format!("no pinned SHA-256 for {}", entry.id),
                    )
                    .with_detail("id", entry.id.as_str())
                })?;
                if !is_sha256(expected) {
                    return Err(NbError::new(
                        codes::RESOURCE_HASH_MISSING,
                        format!("invalid pinned SHA-256 for {}", entry.id),
                    )
                    .with_detail("id", entry.id.as_str()));
                }
                let asset = entry
                    .source
                    .asset_name
                    .clone()
                    .filter(|name| !name.contains('/') && !name.contains('\\'))
                    .unwrap_or_else(|| "payload.bin".to_string());
                let payload = temp_root.join(asset);
                let (sha, bytes) = download_to(
                    &url,
                    &payload,
                    entry.source.size,
                    &options.progress,
                    &options.cancellation,
                )
                .await
                .map_err(|mut error| {
                    if error.detail("id").is_none() {
                        error = error.with_detail("id", entry.id.as_str());
                    }
                    error
                })?;
                if let Some(size) = entry.source.size
                    && size != bytes
                {
                    quarantine(&payload, &self.paths.quarantine_dir(), &entry.id)?;
                    return Err(NbError::new(
                        codes::RESOURCE_HASH_MISMATCH,
                        format!("size mismatch for {}", entry.id),
                    )
                    .with_detail("id", entry.id.as_str())
                    .with_detail("expected", size.to_string())
                    .with_detail("actual", bytes.to_string()));
                }
                if !sha.eq_ignore_ascii_case(expected) {
                    quarantine(&payload, &self.paths.quarantine_dir(), &entry.id)?;
                    return Err(hash_mismatch(&entry.id, expected, &sha));
                }
                self.prepare_content(entry, &payload, temp_root)?;
                let payload = payload.exists().then_some(payload);
                Ok((sha, payload, "download".to_string(), Some(url)))
            }
        }
    }

    fn prepare_content(
        &self,
        entry: &ResourceEntry,
        payload: &Path,
        temp_root: &Path,
    ) -> Result<()> {
        let extension = payload
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase());
        if matches!(extension.as_deref(), Some("zip") | Some("7z")) {
            crate::resources::archive::extract_archive(payload, &temp_root.join("content"))?;
            let _ = std::fs::remove_file(payload);
        } else if entry.source.url.as_deref().is_some_and(|url| {
            let lower = url.to_ascii_lowercase();
            lower.ends_with(".zip") || lower.ends_with(".7z")
        }) {
            return Err(NbError::new(
                codes::IO_FAILURE,
                "resource archive has an unexpected file extension",
            )
            .with_detail("id", entry.id.as_str()));
        }
        Ok(())
    }

    pub fn verify(&self, id: &str) -> Result<VerifyReport> {
        let record = self.find(id)?.ok_or_else(|| {
            NbError::not_found(codes::RESOURCE_NOT_FOUND, "installed resource", id)
        })?;
        let mut failures = Vec::new();
        let mut checked = 0usize;
        for file in &record.files {
            checked += 1;
            let path = record.content_dir.join(&file.relative_path);
            if !path.is_file() {
                failures.push(format!("missing: {}", file.relative_path));
                continue;
            }
            match sha256_file(&path) {
                Ok(actual) if actual.eq_ignore_ascii_case(&file.sha256) => {}
                Ok(_) => failures.push(format!("hash mismatch: {}", file.relative_path)),
                Err(error) => failures.push(format!("{}: {}", file.relative_path, error.message())),
            }
        }
        Ok(VerifyReport {
            id: record.id,
            version: record.version,
            checked,
            failures,
        })
    }

    pub fn remove(&self, id: &str, force: bool) -> Result<Option<InstalledResource>> {
        let mut index = self.load_index()?;
        let Some(record) = index
            .resources
            .iter()
            .find(|resource| resource.id.eq_ignore_ascii_case(id))
            .cloned()
        else {
            return Ok(None);
        };

        if !force {
            let catalog = ResourceCatalog::embedded()?;
            for installed in &index.resources {
                if installed.id.eq_ignore_ascii_case(id) {
                    continue;
                }
                if let Ok(entry) = catalog.get(&installed.id)
                    && entry
                        .dependencies
                        .iter()
                        .any(|dep| dep.eq_ignore_ascii_case(id))
                {
                    return Err(NbError::new(
                        codes::RESOURCE_LICENSE_BLOCKED,
                        format!("resource {id} is required by {}", installed.id),
                    )
                    .with_detail("id", id)
                    .with_detail("detail", format!("required by {}", installed.id)));
                }
            }
        }

        let version_dir = self
            .paths
            .resource_cache_dir()
            .join(&record.id)
            .join(&record.version);
        if version_dir.exists() {
            std::fs::remove_dir_all(&version_dir)
                .map_err(|e| NbError::io(format!("remove {}", version_dir.display()), e))?;
        }
        index
            .resources
            .retain(|resource| !resource.id.eq_ignore_ascii_case(id));
        self.save_index(&index)?;
        Ok(Some(record))
    }
}
