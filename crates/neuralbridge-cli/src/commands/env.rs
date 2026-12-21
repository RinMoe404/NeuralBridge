use neuralbridge_core::Result;
use neuralbridge_core::compat;
use neuralbridge_core::error::{NbError, codes};
use neuralbridge_core::hardware::{self, HardwareDetector};
use serde_json::json;

use crate::context::CliContext;
use crate::output::CommandOutput;

pub async fn hw_detect(ctx: &CliContext) -> Result<CommandOutput> {
    let detector = HardwareDetector::with_timeout(ctx.timeout());
    let snapshot = detector.detect_and_save(&ctx.paths).await?;
    let human = render_snapshot(ctx, &snapshot);
    let data = serde_json::to_value(&snapshot)
        .map_err(|e| NbError::json("serialize hardware snapshot", e))?;
    Ok(CommandOutput::new(data, human).with_warnings(snapshot.warnings.clone()))
}

pub fn hw_show(ctx: &CliContext) -> Result<CommandOutput> {
    let snapshot = hardware::load_snapshot(&ctx.paths)?.ok_or_else(|| {
        NbError::new(
            codes::HARDWARE_SNAPSHOT_MISSING,
            "no hardware snapshot exists",
        )
    })?;
    let human = render_snapshot(ctx, &snapshot);
    let data = serde_json::to_value(&snapshot)
        .map_err(|e| NbError::json("serialize hardware snapshot", e))?;
    Ok(CommandOutput::new(data, human).with_warnings(snapshot.warnings.clone()))
}

fn render_snapshot(ctx: &CliContext, snapshot: &hardware::HardwareSnapshot) -> String {
    let t = &ctx.localizer;
    let mut lines = Vec::new();
    lines.push(format!("{}: {}", t.t("out.host"), snapshot.host.os));
    if let Some(version) = &snapshot.host.os_version {
        lines.push(format!("  {}: {}", t.t("out.version"), version));
    }
    if let Some(build) = &snapshot.host.os_build {
        lines.push(format!("  Build: {build}"));
    }
    if let Some(cpu) = &snapshot.host.cpu_model {
        lines.push(format!("  CPU: {cpu}"));
    }
    lines.push(format!(
        "  {}: {}",
        t.t("out.memory"),
        t.format_bytes(snapshot.host.physical_memory_mib * 1024 * 1024)
    ));
    lines.push(String::new());

    if snapshot.gpus.is_empty() {
        lines.push(t.t("error.hardware_no_nvidia_gpu"));
    }
    for gpu in &snapshot.gpus {
        lines.push(format!("{} {}: {}", t.t("out.gpu"), gpu.index, gpu.name));
        lines.push(format!(
            "  {}: {}",
            t.t("out.architecture"),
            t.t(gpu.architecture.i18n_key())
        ));
        if let (Some(capability), Some(sm)) = (&gpu.compute_capability, &gpu.sm) {
            lines.push(format!(
                "  {}: {} ({sm})",
                t.t("out.computeCapability"),
                capability
            ));
        }
        lines.push(format!(
            "  {}: {}",
            t.t("out.vram"),
            t.format_bytes(gpu.vram_mib * 1024 * 1024)
        ));
        lines.push(format!("  {}: {}", t.t("out.driver"), gpu.driver_version));
        if let Some(cuda) = &gpu.cuda_version {
            lines.push(format!("  {}: {}", t.t("out.cuda"), cuda));
        }
        if let Some(bus) = &gpu.pci_bus_id {
            lines.push(format!("  PCI: {bus}"));
        }
    }
    lines.push(String::new());
    lines.push(format!(
        "{}: {}",
        t.t("out.detectedAt"),
        t.format_datetime(snapshot.detected_at)
    ));
    lines.join("\n")
}

pub fn compat_list(ctx: &CliContext) -> Result<CommandOutput> {
    let snapshot = require_snapshot(ctx)?;
    let results = compat::evaluate_all(&snapshot);
    let mut lines = vec![ctx.localizer.t("compat.featuresTitle")];
    for result in &results {
        lines.push(format!(
            "  {:<12} {}",
            result.feature,
            ctx.localizer.t(result.status.i18n_key())
        ));
    }
    let data = serde_json::to_value(&results)
        .map_err(|e| NbError::json("serialize compatibility results", e))?;
    Ok(CommandOutput::new(data, lines.join("\n")))
}

pub fn compat_check(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let feature = matches.require_positional(0)?;
    let snapshot = require_snapshot(ctx)?;
    let result = compat::evaluate_feature(&snapshot, feature).ok_or_else(|| {
        NbError::new(
            codes::USAGE_INVALID_OPTION,
            format!("unknown feature: {feature}"),
        )
        .with_detail("option", "feature")
        .with_detail("value", feature)
    })?;

    let t = &ctx.localizer;
    let mut lines = Vec::new();
    lines.push(format!("{}: {}", t.t("out.gpu"), result.gpu));
    lines.push(format!(
        "{}: {}",
        t.t("compat.verdict"),
        t.t(result.status.i18n_key())
    ));
    if !result.reasons.is_empty() {
        lines.push(format!("{}:", t.t("compat.requirements")));
        for reason in &result.reasons {
            lines.push(format!("  - {reason}"));
        }
    }
    if !result.evidence.is_empty() {
        lines.push(format!("{}:", t.t("compat.source")));
        for source in &result.evidence {
            lines.push(format!("  - {source}"));
        }
    }
    let data = serde_json::to_value(&result)
        .map_err(|e| NbError::json("serialize compatibility result", e))?;
    Ok(CommandOutput::new(data, lines.join("\n")))
}

pub fn require_snapshot(ctx: &CliContext) -> Result<hardware::HardwareSnapshot> {
    hardware::load_snapshot(&ctx.paths)?.ok_or_else(|| {
        NbError::new(
            codes::HARDWARE_SNAPSHOT_MISSING,
            "no hardware snapshot exists",
        )
        .with_detail("hintKey", json!("compat.snapshotMissing"))
    })
}
