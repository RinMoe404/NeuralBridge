use std::collections::BTreeMap;
use std::sync::OnceLock;

use chrono::{DateTime, Local, Utc};
use serde::Deserialize;

pub const FALLBACK_LOCALE: &str = "en-US";
pub const DEFAULT_LOCALE: &str = "en-US";
pub const CHINESE_LOCALE: &str = "zh-CN";
pub const LANGUAGE_ENV: &str = "NEURALBRIDGE_LANG";

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct LocaleFile {
    locale: String,
    #[serde(default)]
    display_name: Option<String>,
    messages: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
pub struct LocaleCatalog {
    pub locale: String,
    pub display_name: String,
    pub messages: BTreeMap<String, String>,
}

static CATALOGS: OnceLock<Vec<LocaleCatalog>> = OnceLock::new();

fn catalogs() -> &'static [LocaleCatalog] {
    CATALOGS.get_or_init(|| {
        let raw = [
            include_str!("../../../locales/en-US.json"),
            include_str!("../../../locales/zh-CN.json"),
        ];
        raw.into_iter()
            .map(|json| {
                let file: LocaleFile =
                    serde_json::from_str(json).expect("embedded locale catalog must be valid JSON");
                LocaleCatalog {
                    display_name: file.display_name.unwrap_or_else(|| file.locale.clone()),
                    locale: file.locale,
                    messages: file.messages,
                }
            })
            .collect()
    })
}

pub fn available_catalogs() -> &'static [LocaleCatalog] {
    catalogs()
}

/// Resolve a requested locale to a supported catalog. Aliases such as `zh`,
/// `zh-Hans` or `en-GB` map onto the closest shipped catalog.
pub fn resolve_locale(requested: &str) -> Option<String> {
    let normalized = requested.trim().replace('_', "-");
    if normalized.is_empty() {
        return Some(FALLBACK_LOCALE.to_string());
    }
    if let Some(exact) = catalogs()
        .iter()
        .find(|c| c.locale.eq_ignore_ascii_case(&normalized))
    {
        return Some(exact.locale.clone());
    }
    let lower = normalized.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "zh" | "zh-hans" | "zh-sg" | "chinese" | "zh-hans-cn"
    ) {
        return Some(CHINESE_LOCALE.to_string());
    }
    if matches!(
        lower.as_str(),
        "en" | "en-us" | "en-gb" | "en-au" | "english"
    ) {
        return Some(FALLBACK_LOCALE.to_string());
    }
    let prefix = lower.split('-').next().unwrap_or_default();
    catalogs()
        .iter()
        .find(|c| {
            c.locale
                .to_ascii_lowercase()
                .starts_with(&format!("{prefix}-"))
        })
        .map(|c| c.locale.clone())
}

fn detect_system_locale() -> String {
    if let Ok(explicit) = std::env::var(LANGUAGE_ENV)
        && !explicit.trim().is_empty()
    {
        return explicit;
    }
    if let Some(locale) = sys_locale::get_locale() {
        return locale;
    }
    "en-US".to_string()
}

/// Catalog-backed translation service. English is both the default and the
/// fallback for missing entries.
#[derive(Debug, Clone)]
pub struct Localizer {
    locale: String,
}

impl Localizer {
    /// `requested` accepts `auto`, `en-US`, `zh-CN` and common aliases.
    pub fn new(requested: Option<&str>) -> Self {
        let resolved = match requested.map(str::trim) {
            Some(value) if !value.is_empty() && !value.eq_ignore_ascii_case("auto") => value,
            _ => "",
        };
        if !resolved.is_empty() {
            return Self {
                locale: resolve_locale(resolved).unwrap_or_else(|| FALLBACK_LOCALE.to_string()),
            };
        }
        Self {
            locale: resolve_locale(&detect_system_locale())
                .unwrap_or_else(|| FALLBACK_LOCALE.to_string()),
        }
    }

    pub fn locale(&self) -> &str {
        &self.locale
    }

    pub fn display_name(&self) -> &str {
        self.catalog()
            .map(|c| c.display_name.as_str())
            .unwrap_or("English")
    }

    fn catalog(&self) -> Option<&'static LocaleCatalog> {
        catalogs().iter().find(|c| c.locale == self.locale)
    }

    fn fallback(&self) -> &'static LocaleCatalog {
        catalogs()
            .iter()
            .find(|c| c.locale == FALLBACK_LOCALE)
            .expect("fallback locale must exist")
    }

    pub fn has_key(&self, key: &str) -> bool {
        self.catalog()
            .map(|c| c.messages.contains_key(key))
            .unwrap_or(false)
            || self.fallback().messages.contains_key(key)
    }

    /// Returns the localized message, falling back to English.
    /// `used_fallback` reports whether the current locale lacked the key.
    pub fn try_get(&self, key: &str) -> (String, bool) {
        if let Some(catalog) = self.catalog()
            && let Some(value) = catalog.messages.get(key)
            && !value.is_empty()
        {
            return (value.clone(), false);
        }
        if let Some(value) = self.fallback().messages.get(key)
            && !value.is_empty()
        {
            let fallback_used = self.locale != FALLBACK_LOCALE;
            return (value.clone(), fallback_used);
        }
        (key.to_string(), true)
    }

    /// Translate a message without placeholders.
    pub fn t(&self, key: &str) -> String {
        self.try_get(key).0
    }

    /// Translate and substitute `{0}`, `{1}`, ... placeholders.
    pub fn t_args(&self, key: &str, args: &[&str]) -> String {
        let (template, _) = self.try_get(key);
        let mut text = template;
        for (index, value) in args.iter().enumerate() {
            text = text.replace(&format!("{{{index}}}"), value);
        }
        text
    }

    /// Convenience for messages with a single count argument.
    pub fn t1(&self, key: &str, value: impl std::fmt::Display) -> String {
        self.t_args(key, &[&value.to_string()])
    }

    pub fn format_datetime(&self, value: DateTime<Utc>) -> String {
        let local = value.with_timezone(&Local);
        local.format("%Y-%m-%d %H:%M:%S %z").to_string()
    }

    pub fn format_bytes(&self, bytes: u64) -> String {
        const UNITS: [&str; 5] = ["B", "KB", "MB", "GB", "TB"];
        let mut value = bytes as f64;
        let mut unit = 0usize;
        while value >= 1024.0 && unit < UNITS.len() - 1 {
            value /= 1024.0;
            unit += 1;
        }
        if unit == 0 {
            format!("{bytes} B")
        } else if value >= 100.0 {
            format!("{value:.0} {}", UNITS[unit])
        } else {
            format!("{value:.2} {}", UNITS[unit])
        }
    }

    /// Culture-aware numeric formatting with grouping and two decimals.
    pub fn format_number(&self, value: f64) -> String {
        let negative = value.is_sign_negative();
        let abs = value.abs();
        let mut text = format!("{abs:.2}");
        if let Some(dot) = text.find('.') {
            let fraction = text[dot..].to_string();
            let mut integer = text[..dot].to_string();
            let mut grouped = String::new();
            while integer.len() > 3 {
                let split = integer.len() - 3;
                let tail = integer.split_off(split);
                if !grouped.is_empty() {
                    grouped.push(',');
                }
                grouped.push_str(&tail);
            }
            if !grouped.is_empty() {
                grouped.push(',');
            }
            grouped.push_str(&integer);
            text = grouped + &fraction;
        }
        if negative && abs != 0.0 {
            format!("-{text}")
        } else {
            text
        }
    }
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogSummary {
    pub locale: String,
    pub display_name: String,
    pub message_count: usize,
    pub is_fallback: bool,
}

pub fn catalog_summaries() -> Vec<CatalogSummary> {
    catalogs()
        .iter()
        .map(|catalog| CatalogSummary {
            locale: catalog.locale.clone(),
            display_name: catalog.display_name.clone(),
            message_count: catalog.messages.len(),
            is_fallback: catalog.locale == FALLBACK_LOCALE,
        })
        .collect()
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CatalogIssue {
    pub locale: String,
    /// `missingKey`, `extraKey` or `placeholderMismatch`.
    pub kind: String,
    pub key: String,
    pub detail: String,
}

/// Structural audit used by the CLI, MCP diagnostics and CI. Compares every
/// catalog against English for key parity and placeholder consistency.
pub fn audit_catalogs() -> Vec<CatalogIssue> {
    let Some(base) = catalogs().iter().find(|c| c.locale == FALLBACK_LOCALE) else {
        return vec![CatalogIssue {
            locale: FALLBACK_LOCALE.into(),
            kind: "missingCatalog".into(),
            key: FALLBACK_LOCALE.into(),
            detail: "fallback catalog is missing".into(),
        }];
    };

    let mut issues = Vec::new();
    for catalog in catalogs().iter().filter(|c| c.locale != FALLBACK_LOCALE) {
        for key in base.messages.keys() {
            if !catalog.messages.contains_key(key) {
                issues.push(CatalogIssue {
                    locale: catalog.locale.clone(),
                    kind: "missingKey".into(),
                    key: key.clone(),
                    detail: "key is missing from this locale".into(),
                });
            }
        }
        for key in catalog.messages.keys() {
            if !base.messages.contains_key(key) {
                issues.push(CatalogIssue {
                    locale: catalog.locale.clone(),
                    kind: "extraKey".into(),
                    key: key.clone(),
                    detail: "key does not exist in the fallback locale".into(),
                });
            }
        }
        for (key, base_value) in &base.messages {
            let Some(value) = catalog.messages.get(key) else {
                continue;
            };
            let mut expected = placeholders(base_value);
            let mut actual = placeholders(value);
            expected.sort();
            actual.sort();
            if expected != actual {
                issues.push(CatalogIssue {
                    locale: catalog.locale.clone(),
                    kind: "placeholderMismatch".into(),
                    key: key.clone(),
                    detail: format!("expected {expected:?}, found {actual:?}"),
                });
            }
        }
    }
    issues
}

/// Extract `{0}`-style placeholders from a template. Used by catalog parity tests.
pub fn placeholders(template: &str) -> Vec<String> {
    let mut result = Vec::new();
    let bytes = template.as_bytes();
    let mut index = 0;
    while index < bytes.len() {
        if bytes[index] == b'{' {
            if let Some(end) = template[index + 1..].find('}') {
                let inner = &template[index + 1..index + 1 + end];
                if inner.chars().all(|c| c.is_ascii_digit()) && !inner.is_empty() {
                    result.push(format!("{{{inner}}}"));
                }
                index += end + 2;
                continue;
            }
        }
        index += 1;
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_chain_and_alias_resolution() {
        assert_eq!(resolve_locale("zh").as_deref(), Some("zh-CN"));
        assert_eq!(resolve_locale("zh_Hans").as_deref(), Some("zh-CN"));
        assert_eq!(resolve_locale("en-GB").as_deref(), Some("en-US"));
        assert_eq!(resolve_locale("fr-FR"), None);
    }

    #[test]
    fn placeholders_are_extracted() {
        assert_eq!(
            placeholders("Installed {0} version {1}"),
            vec!["{0}", "{1}"]
        );
        assert!(placeholders("No placeholders").is_empty());
    }

    #[test]
    fn placeholder_substitution_is_culture_neutral() {
        let localizer = Localizer::new(Some("zh-CN"));
        let text = localizer.t_args("resources.install.done", &["OptiScaler", "0.9.0"]);
        assert!(text.contains("OptiScaler"));
        assert!(text.contains("0.9.0"));
    }

    #[test]
    fn shipped_catalogs_have_no_structural_issues() {
        let issues = audit_catalogs();
        assert!(issues.is_empty(), "catalog issues: {issues:?}");
    }
}
