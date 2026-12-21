use neuralbridge_core::Result;
use neuralbridge_core::error::NbError;
use neuralbridge_core::i18n::{audit_catalogs, catalog_summaries, resolve_locale};
use serde_json::json;

use crate::context::CliContext;
use crate::output::CommandOutput;

pub fn list(ctx: &CliContext) -> Result<CommandOutput> {
    let summaries = catalog_summaries();
    let t = &ctx.localizer;
    let mut lines = vec![format!(
        "{:<8} {:<16} {:<10} {}",
        t.t("i18n.locale"),
        t.t("i18n.displayName"),
        t.t("i18n.messages"),
        t.t("out.status")
    )];
    for summary in &summaries {
        let mut status = Vec::new();
        if summary.locale == t.locale() {
            status.push(t.t("i18n.current"));
        }
        if summary.is_fallback {
            status.push(t.t("i18n.fallback"));
        }
        lines.push(format!(
            "{:<8} {:<16} {:<10} {}",
            summary.locale,
            summary.display_name,
            summary.message_count,
            status.join(", ")
        ));
    }
    let data = serde_json::to_value(&summaries)
        .map_err(|e| NbError::json("serialize locale summaries", e))?;
    Ok(CommandOutput::new(data, lines.join("\n")))
}

pub fn check(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let locale_filter = matches.positional(0).map(str::to_string);
    if let Some(locale) = &locale_filter {
        if resolve_locale(locale).is_none() {
            return Err(NbError::invalid_option("locale", locale));
        }
    }

    let mut issues = audit_catalogs();
    if let Some(locale) = &locale_filter {
        let resolved = resolve_locale(locale).unwrap_or_else(|| locale.to_string());
        issues.retain(|issue| issue.locale.eq_ignore_ascii_case(&resolved));
    }

    let t = &ctx.localizer;
    let human = if issues.is_empty() {
        t.t("i18n.check.ok")
    } else {
        let mut lines = vec![t.t1("i18n.check.failed", issues.len())];
        for issue in &issues {
            lines.push(format!(
                "  [{}] {} {}: {}",
                issue.locale, issue.kind, issue.key, issue.detail
            ));
        }
        lines.push(t.t("i18n.hint"));
        lines.join("\n")
    };

    let data = json!({
        "ok": issues.is_empty(),
        "issues": issues,
        "fallbackLocale": neuralbridge_core::i18n::FALLBACK_LOCALE,
        "currentLocale": t.locale(),
    });
    Ok(CommandOutput::new(data, human))
}
