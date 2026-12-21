use serde_json::json;

use neuralbridge_core::compat;
use neuralbridge_core::error::NbError;
use neuralbridge_core::hardware::{self, HardwareDetector};
use neuralbridge_core::i18n::{audit_catalogs, resolve_locale};
use rmcp::model::CallToolResponse;

use super::{McpContext, response};
use crate::tools::args::{FeatureArgs, I18nCheckArgs};

pub async fn hardware_detect(ctx: &McpContext) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = async {
        let snapshot = HardwareDetector::default()
            .detect_and_save(&ctx.paths)
            .await?;
        let warnings = snapshot.warnings.clone();
        let data = serde_json::to_value(&snapshot)
            .map_err(|e| NbError::json("serialize hardware snapshot", e))?;
        Ok((data, warnings))
    }
    .await;
    Ok(match result {
        Ok((data, warnings)) => response("hardware_detect", Ok(data), warnings),
        Err(error) => response("hardware_detect", Err(error), Vec::new()),
    })
}

pub fn hardware_show(ctx: &McpContext) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let snapshot = hardware::load_snapshot(&ctx.paths)?.ok_or_else(|| {
            NbError::new(
                neuralbridge_core::error::codes::HARDWARE_SNAPSHOT_MISSING,
                "no hardware snapshot exists",
            )
        })?;
        serde_json::to_value(&snapshot).map_err(|e| NbError::json("serialize hardware snapshot", e))
    })();
    Ok(response("hardware_show", result, Vec::new()))
}

pub fn compatibility_list(ctx: &McpContext) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let snapshot = hardware::load_snapshot(&ctx.paths)?.ok_or_else(|| {
            NbError::new(
                neuralbridge_core::error::codes::HARDWARE_SNAPSHOT_MISSING,
                "no hardware snapshot exists",
            )
        })?;
        let results = compat::evaluate_all(&snapshot);
        serde_json::to_value(&results)
            .map_err(|e| NbError::json("serialize compatibility results", e))
    })();
    Ok(response("compatibility_list", result, Vec::new()))
}

pub fn compatibility_check(
    ctx: &McpContext,
    args: FeatureArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let result = (|| {
        let snapshot = hardware::load_snapshot(&ctx.paths)?.ok_or_else(|| {
            NbError::new(
                neuralbridge_core::error::codes::HARDWARE_SNAPSHOT_MISSING,
                "no hardware snapshot exists",
            )
        })?;
        let result = compat::evaluate_feature(&snapshot, &args.feature)
            .ok_or_else(|| NbError::invalid_option("feature", &args.feature))?;
        serde_json::to_value(&result)
            .map_err(|e| NbError::json("serialize compatibility result", e))
    })();
    Ok(response("compatibility_check", result, Vec::new()))
}

pub fn i18n_check(
    ctx: &McpContext,
    args: I18nCheckArgs,
) -> Result<CallToolResponse, rmcp::ErrorData> {
    let _ = ctx;
    let result = (|| {
        if let Some(locale) = &args.locale
            && resolve_locale(locale).is_none()
        {
            return Err(NbError::invalid_option("locale", locale));
        }
        let mut issues = audit_catalogs();
        if let Some(locale) = &args.locale {
            let resolved = resolve_locale(locale).unwrap_or_else(|| locale.clone());
            issues.retain(|issue| issue.locale.eq_ignore_ascii_case(&resolved));
        }
        Ok(serde_json::to_value(json!({
            "issues": issues,
            "fallbackLocale": neuralbridge_core::i18n::FALLBACK_LOCALE,
        }))
        .map_err(|e| NbError::json("serialize i18n audit", e))?)
    })();
    Ok(response("i18n_check", result, Vec::new()))
}
