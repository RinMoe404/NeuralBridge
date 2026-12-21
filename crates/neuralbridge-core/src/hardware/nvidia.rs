use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::error::{NbError, Result, codes};
use crate::util::{find_tool, nvidia_smi_candidates, run_tool};

#[derive(Debug, Clone)]
pub struct GpuRow {
    pub index: u32,
    pub name: String,
    pub driver_version: String,
    pub vram_mib: u64,
    pub pci_bus_id: Option<String>,
    pub uuid: Option<String>,
}

pub fn locate_smi() -> Option<PathBuf> {
    find_tool("nvidia-smi", &nvidia_smi_candidates())
}

/// Query per-GPU facts. The CSV format is stable across current drivers.
pub async fn query_gpus(smi: &Path, timeout: Duration) -> Result<Vec<GpuRow>> {
    let args = vec![
        "--query-gpu=index,name,driver_version,memory.total,pci.bus_id,uuid".to_string(),
        "--format=csv,noheader,nounits".to_string(),
    ];
    let output = run_tool(smi, &args, timeout).await?;
    if !output.success() {
        return Err(NbError::new(
            codes::HARDWARE_QUERY_FAILED,
            format!("nvidia-smi failed: {}", output.stderr),
        )
        .with_detail("exitCode", output.exit_code));
    }

    let mut rows = Vec::new();
    for line in output.stdout.lines() {
        if let Some(row) = parse_gpu_line(line) {
            rows.push(row);
        }
    }
    Ok(rows)
}

fn parse_gpu_line(line: &str) -> Option<GpuRow> {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return None;
    }
    let fields: Vec<&str> = trimmed.split(',').map(str::trim).collect();
    if fields.len() < 4 {
        return None;
    }
    Some(GpuRow {
        index: fields[0].parse().ok()?,
        name: fields[1].to_string(),
        driver_version: fields[2].to_string(),
        vram_mib: fields[3].parse().ok()?,
        pci_bus_id: fields
            .get(4)
            .filter(|v| !v.is_empty())
            .map(|v| v.to_string()),
        uuid: fields
            .get(5)
            .filter(|v| !v.is_empty())
            .map(|v| v.to_string()),
    })
}

/// Query architecture strings and the CUDA version from `nvidia-smi -q`.
/// Failures are non-fatal: name-based inference remains available.
pub async fn query_details(
    smi: &Path,
    timeout: Duration,
) -> (Vec<String>, Option<String>, Vec<String>) {
    let args = vec!["-q".to_string()];
    let mut warnings = Vec::new();
    let output = match run_tool(smi, &args, timeout).await {
        Ok(output) => output,
        Err(error) => {
            warnings.push(format!("architecture query failed: {}", error.message()));
            return (Vec::new(), None, warnings);
        }
    };
    if !output.success() {
        warnings.push("nvidia-smi -q returned a non-zero exit code".to_string());
    }
    let (architectures, cuda) = parse_details(&output.stdout);
    if architectures.is_empty() {
        warnings.push(
            "GPU architecture was not reported by nvidia-smi; inferred from product name"
                .to_string(),
        );
    }
    (architectures, cuda, warnings)
}

pub fn parse_details(text: &str) -> (Vec<String>, Option<String>) {
    let mut architectures = Vec::new();
    let mut cuda = None;
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else {
            continue;
        };
        let key = key.trim();
        let value = value.trim();
        if key.contains("Product Architecture") && !value.is_empty() {
            architectures.push(value.to_string());
        }
        if cuda.is_none() && key.contains("CUDA Version") {
            cuda = Some(value.split_whitespace().next().unwrap_or(value).to_string());
        }
    }
    (architectures, cuda)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_query_row() {
        let row = parse_gpu_line(
            "0, NVIDIA GeForce RTX 4090 D, 621.47, 49140, 00000000:02:00.0, GPU-dcfcec15-e909",
        )
        .unwrap();
        assert_eq!(row.index, 0);
        assert_eq!(row.name, "NVIDIA GeForce RTX 4090 D");
        assert_eq!(row.vram_mib, 49140);
        assert_eq!(row.driver_version, "621.47");
    }

    #[test]
    fn parses_architecture_details() {
        let text = "    Driver Version : 621.47\n    CUDA Version : 13.5\n    Product Architecture : Ada Lovelace\n";
        let (arch, cuda) = parse_details(text);
        assert_eq!(arch, vec!["Ada Lovelace"]);
        assert_eq!(cuda.as_deref(), Some("13.5"));
    }
}
