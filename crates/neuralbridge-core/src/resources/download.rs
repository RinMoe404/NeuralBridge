use std::path::{Path, PathBuf};
use std::sync::Arc;

use sha2::{Digest, Sha256};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio_util::sync::CancellationToken;
use url::Url;

use crate::error::{NbError, Result, codes};

/// Progress callback: bytes downloaded and an optional total.
pub type Progress = Arc<dyn Fn(u64, Option<u64>) + Send + Sync>;

pub fn no_progress() -> Progress {
    Arc::new(|_, _| {})
}

/// Download a pinned resource to `dest` and return `(sha256, bytes)`.
/// `file://` URLs are supported for air-gapped labs and tests.
pub async fn download_to(
    url: &str,
    dest: &Path,
    expected_size: Option<u64>,
    progress: &Progress,
    cancel: &CancellationToken,
) -> Result<(String, u64)> {
    let parsed = Url::parse(url)
        .map_err(|e| NbError::from_source(codes::RESOURCE_DOWNLOAD_FAILED, "invalid URL", e))?;

    if parsed.scheme() == "file" {
        return copy_local_file(&parsed, dest, progress, cancel).await;
    }
    if parsed.scheme() != "http" && parsed.scheme() != "https" {
        return Err(NbError::new(
            codes::RESOURCE_DOWNLOAD_FAILED,
            format!("unsupported URL scheme: {}", parsed.scheme()),
        )
        .with_detail("detail", format!("unsupported scheme {}", parsed.scheme())));
    }

    let client = reqwest::Client::builder()
        .connect_timeout(std::time::Duration::from_secs(20))
        .timeout(std::time::Duration::from_secs(900))
        .user_agent(concat!(
            "NeuralBridge/",
            env!("CARGO_PKG_VERSION"),
            " resource-downloader"
        ))
        .build()
        .map_err(|e| NbError::from_source(codes::RESOURCE_DOWNLOAD_FAILED, "HTTP client", e))?;

    let response = client.get(parsed).send().await.map_err(|e| {
        NbError::from_source(codes::RESOURCE_DOWNLOAD_FAILED, "HTTP request failed", e)
    })?;
    if !response.status().is_success() {
        return Err(NbError::new(
            codes::RESOURCE_DOWNLOAD_FAILED,
            format!("HTTP status {}", response.status()),
        )
        .with_detail("detail", format!("HTTP {}", response.status())));
    }

    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| NbError::io(format!("create directory {}", parent.display()), e))?;
    }
    let total = response.content_length().or(expected_size);
    let mut file = tokio::fs::File::create(dest)
        .await
        .map_err(|e| NbError::io(format!("create {}", dest.display()), e))?;
    let mut hasher = Sha256::new();
    let mut downloaded = 0u64;
    let mut stream = response;

    let result: Result<()> = async {
        while let Some(chunk) = stream.chunk().await.map_err(|e| {
            NbError::from_source(codes::RESOURCE_DOWNLOAD_FAILED, "read response body", e)
        })? {
            if cancel.is_cancelled() {
                return Err(NbError::new(codes::JOB_CANCELLED, "download cancelled"));
            }
            hasher.update(&chunk);
            file.write_all(&chunk)
                .await
                .map_err(|e| NbError::io(format!("write {}", dest.display()), e))?;
            downloaded += chunk.len() as u64;
            progress(downloaded, total);
            if let Some(limit) = expected_size
                && downloaded > limit.saturating_mul(2)
            {
                return Err(NbError::new(
                    codes::RESOURCE_DOWNLOAD_FAILED,
                    "download exceeded twice the pinned size",
                )
                .with_detail("detail", "size overflow guard"));
            }
        }
        file.flush()
            .await
            .map_err(|e| NbError::io(format!("flush {}", dest.display()), e))?;
        Ok(())
    }
    .await;

    if let Err(error) = result {
        drop(file);
        let _ = tokio::fs::remove_file(dest).await;
        return Err(error);
    }

    Ok((hex::encode(hasher.finalize()), downloaded))
}

async fn copy_local_file(
    url: &Url,
    dest: &Path,
    progress: &Progress,
    cancel: &CancellationToken,
) -> Result<(String, u64)> {
    let source: PathBuf = url
        .to_file_path()
        .map_err(|_| NbError::new(codes::RESOURCE_DOWNLOAD_FAILED, "invalid file URL"))?;
    let metadata = std::fs::metadata(&source)
        .map_err(|e| NbError::io(format!("stat {}", source.display()), e))?;
    if !metadata.is_file() {
        return Err(NbError::new(
            codes::RESOURCE_DOWNLOAD_FAILED,
            format!("not a file: {}", source.display()),
        ));
    }
    if let Some(parent) = dest.parent() {
        tokio::fs::create_dir_all(parent)
            .await
            .map_err(|e| NbError::io(format!("create directory {}", parent.display()), e))?;
    }

    let mut input = tokio::fs::File::open(&source)
        .await
        .map_err(|e| NbError::io(format!("open {}", source.display()), e))?;
    let mut output = tokio::fs::File::create(dest)
        .await
        .map_err(|e| NbError::io(format!("create {}", dest.display()), e))?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0u8; 64 * 1024];
    let mut downloaded = 0u64;
    let total = Some(metadata.len());
    loop {
        if cancel.is_cancelled() {
            drop(output);
            let _ = tokio::fs::remove_file(dest).await;
            return Err(NbError::new(codes::JOB_CANCELLED, "copy cancelled"));
        }
        let read = input
            .read(&mut buffer)
            .await
            .map_err(|e| NbError::io(format!("read {}", source.display()), e))?;
        if read == 0 {
            break;
        }
        hasher.update(&buffer[..read]);
        output
            .write_all(&buffer[..read])
            .await
            .map_err(|e| NbError::io(format!("write {}", dest.display()), e))?;
        downloaded += read as u64;
        progress(downloaded, total);
    }
    output
        .flush()
        .await
        .map_err(|e| NbError::io(format!("flush {}", dest.display()), e))?;
    Ok((hex::encode(hasher.finalize()), downloaded))
}
