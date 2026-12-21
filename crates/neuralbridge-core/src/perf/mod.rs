//! Frame-time analysis and PresentMon invocation. Measurements run on the CPU;
//! no GPU work is involved.

use std::path::Path;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::config::DataPaths;
use crate::error::{NbError, Result, codes};
use crate::games::GameInfo;
use crate::util::{find_tool, run_tool};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FrameTimingReport {
    pub source: String,
    pub frames: usize,
    pub duration_ms: f64,
    pub avg_fps: f64,
    pub avg_frame_time_ms: f64,
    pub min_fps: f64,
    pub max_fps: f64,
    pub p1_low_fps: f64,
    pub p01_low_fps: f64,
    pub gpu_time_ms: Option<f64>,
}

impl FrameTimingReport {
    pub fn empty(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            frames: 0,
            duration_ms: 0.0,
            avg_fps: 0.0,
            avg_frame_time_ms: 0.0,
            min_fps: 0.0,
            max_fps: 0.0,
            p1_low_fps: 0.0,
            p01_low_fps: 0.0,
            gpu_time_ms: None,
        }
    }
}

/// Analyze a PresentMon CSV (v1 or v2 metrics) or any CSV that contains a
/// `MsBetweenPresents` column. Missing optional columns are tolerated.
pub fn analyze_file(path: &Path) -> Result<FrameTimingReport> {
    let mut reader = csv::ReaderBuilder::new()
        .flexible(true)
        .from_path(path)
        .map_err(|e| {
            NbError::from_source(codes::IO_FAILURE, format!("open {}", path.display()), e)
        })?;
    analyze_reader(&mut reader, &path.display().to_string())
}

fn analyze_reader<R: std::io::Read>(
    reader: &mut csv::Reader<R>,
    source: &str,
) -> Result<FrameTimingReport> {
    let headers = reader
        .headers()
        .map_err(|e| NbError::from_source(codes::JSON_FAILURE, "read CSV headers", e))?
        .clone();
    let find = |name: &str| {
        headers
            .iter()
            .position(|header| header.eq_ignore_ascii_case(name))
    };
    let frame_index = find("MsBetweenPresents")
        .or_else(|| find("msBetweenPresents"))
        .ok_or_else(|| {
            NbError::new(
                codes::IO_FAILURE,
                "CSV has no MsBetweenPresents column; pass a PresentMon capture",
            )
            .with_detail("source", source)
        })?;
    let gpu_index = find("MsGPUTime").or_else(|| find("MsGPUBusy"));

    let mut frame_times = Vec::new();
    let mut gpu_times = Vec::new();
    for record in reader.records() {
        let record =
            record.map_err(|e| NbError::from_source(codes::IO_FAILURE, "read CSV row", e))?;
        let Some(value) = record.get(frame_index) else {
            continue;
        };
        let Ok(frame_time) = value.trim().parse::<f64>() else {
            continue;
        };
        if !(0.0..=10_000.0).contains(&frame_time) {
            continue;
        }
        frame_times.push(frame_time);
        if let Some(index) = gpu_index
            && let Some(value) = record.get(index)
            && let Ok(gpu) = value.trim().parse::<f64>()
        {
            gpu_times.push(gpu);
        }
    }

    if frame_times.is_empty() {
        return Err(NbError::new(
            codes::IO_FAILURE,
            "capture contains no valid frame-time rows",
        )
        .with_detail("source", source));
    }

    let frames = frame_times.len();
    let duration_ms: f64 = frame_times.iter().sum();
    let avg_frame_time_ms = duration_ms / frames as f64;
    let mut sorted = frame_times.clone();
    sorted.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let min_fps = 1000.0 / sorted.last().copied().unwrap_or(avg_frame_time_ms);
    let max_fps = 1000.0 / sorted.first().copied().unwrap_or(avg_frame_time_ms);
    let p1_low_fps = 1000.0 / percentile(&sorted, 0.99);
    let p01_low_fps = 1000.0 / percentile(&sorted, 0.999);
    let gpu_time_ms = if gpu_times.is_empty() {
        None
    } else {
        Some(gpu_times.iter().sum::<f64>() / gpu_times.len() as f64)
    };

    Ok(FrameTimingReport {
        source: source.to_string(),
        frames,
        duration_ms,
        avg_fps: 1000.0 / avg_frame_time_ms,
        avg_frame_time_ms,
        min_fps,
        max_fps,
        p1_low_fps,
        p01_low_fps,
        gpu_time_ms,
    })
}

fn percentile(sorted: &[f64], fraction: f64) -> f64 {
    if sorted.is_empty() {
        return 0.0;
    }
    let index = ((sorted.len() - 1) as f64 * fraction).round() as usize;
    sorted[index.min(sorted.len() - 1)]
}

/// Locate an installed PresentMon executable from the Provider or resource
/// store. Returns None when the tool is not installed.
pub fn find_presentmon(paths: &DataPaths) -> Option<std::path::PathBuf> {
    let mut candidates = Vec::new();
    let provider_root = paths.provider_install_root().join("presentmon");
    if provider_root.is_dir() {
        candidates.push(provider_root);
    }
    let resource_root = paths.resource_cache_dir().join("presentmon");
    if resource_root.is_dir() {
        candidates.push(resource_root);
    }
    for root in candidates {
        if let Some(found) = walkdir::WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .flatten()
            .find(|entry| {
                entry.file_type().is_file()
                    && entry
                        .path()
                        .file_name()
                        .and_then(|name| name.to_str())
                        .map(|name| {
                            let lower = name.to_ascii_lowercase();
                            lower.starts_with("presentmon") && lower.ends_with(".exe")
                        })
                        .unwrap_or(false)
            })
        {
            return Some(found.into_path());
        }
    }
    find_tool("PresentMon", &[])
}

#[derive(Debug, Clone)]
pub struct PresentMonCaptureRequest {
    pub process_name: String,
    pub output_file: std::path::PathBuf,
    pub seconds: u64,
}

pub struct PresentMonCapture {
    pub report: FrameTimingReport,
    pub stdout: String,
    pub stderr: String,
}

pub async fn capture_with_presentmon(
    paths: &DataPaths,
    request: &PresentMonCaptureRequest,
    _game: &GameInfo,
) -> Result<PresentMonCapture> {
    let exe = find_presentmon(paths).ok_or_else(|| {
        NbError::new(codes::TOOL_MISSING, "PresentMon is not installed")
            .with_detail("tool", "PresentMon")
    })?;
    if let Some(parent) = request.output_file.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| NbError::io(format!("create {}", parent.display()), e))?;
    }
    let args = vec![
        "--process_name".to_string(),
        request.process_name.clone(),
        "--output_file".to_string(),
        request.output_file.display().to_string(),
        "--timed".to_string(),
        request.seconds.to_string(),
        "--terminate_after_timed".to_string(),
    ];
    let output = run_tool(
        &exe,
        &args,
        Duration::from_secs(request.seconds.saturating_add(60)),
    )
    .await?;
    if !output.success() {
        return Err(NbError::new(
            codes::IO_FAILURE,
            format!("PresentMon failed: {}", output.stderr),
        )
        .with_detail("stderr", output.stderr.clone()));
    }
    let report = analyze_file(&request.output_file)?;
    Ok(PresentMonCapture {
        report,
        stdout: output.stdout,
        stderr: output.stderr,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const CSV: &str = "Application,ProcessID,MsBetweenPresents,MsGPUTime\n\
game.exe,1234,16.6667,10.0\n\
game.exe,1234,16.6667,10.2\n\
game.exe,1234,33.3333,20.0\n\
game.exe,1234,16.6667,10.1\n";

    #[test]
    fn parses_presentmon_metrics() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("capture.csv");
        std::fs::write(&path, CSV).unwrap();
        let report = analyze_file(&path).unwrap();
        assert_eq!(report.frames, 4);
        assert!((report.avg_frame_time_ms - 20.83335).abs() < 0.01);
        assert!((report.avg_fps - 48.0).abs() < 1.0);
        assert!(report.p1_low_fps < report.avg_fps);
        assert!(report.gpu_time_ms.unwrap() > 10.0);
    }

    #[test]
    fn rejects_csv_without_frame_times() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("bad.csv");
        std::fs::write(&path, "foo,bar\n1,2\n").unwrap();
        assert!(analyze_file(&path).is_err());
    }
}
