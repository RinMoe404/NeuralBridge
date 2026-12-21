use std::fmt;

/// Stable machine-readable error codes. These are part of the public API and
/// must never be localized.
pub mod codes {
    pub const INTERNAL: &str = "internal_error";
    pub const USAGE_UNKNOWN_COMMAND: &str = "usage_unknown_command";
    pub const USAGE_UNKNOWN_OPTION: &str = "usage_unknown_option";
    pub const USAGE_UNEXPECTED_ARGUMENT: &str = "usage_unexpected_argument";
    pub const USAGE_MISSING_ARGUMENT: &str = "usage_missing_argument";
    pub const USAGE_INVALID_OPTION: &str = "usage_invalid_option";
    pub const USAGE_MISSING_CONFIRMATION: &str = "usage_missing_confirmation";

    pub const GAME_NOT_FOUND: &str = "game_not_found";
    pub const RESOURCE_NOT_FOUND: &str = "resource_not_found";
    pub const PROVIDER_NOT_FOUND: &str = "provider_not_found";
    pub const TRANSACTION_NOT_FOUND: &str = "transaction_not_found";
    pub const JOB_NOT_FOUND: &str = "job_not_found";

    pub const HARDWARE_NVIDIA_SMI_UNAVAILABLE: &str = "hardware_nvidia_smi_unavailable";
    pub const HARDWARE_NO_NVIDIA_GPU: &str = "hardware_no_nvidia_gpu";
    pub const HARDWARE_QUERY_FAILED: &str = "hardware_query_failed";
    pub const HARDWARE_SNAPSHOT_MISSING: &str = "hardware_snapshot_missing";

    pub const COMPATIBILITY_UNSUPPORTED: &str = "compatibility_unsupported";
    pub const COMPATIBILITY_UNKNOWN: &str = "compatibility_unknown";

    pub const RESOURCE_HASH_MISSING: &str = "resource_hash_missing";
    pub const RESOURCE_HASH_MISMATCH: &str = "resource_hash_mismatch";
    pub const RESOURCE_DOWNLOAD_FAILED: &str = "resource_download_failed";
    pub const RESOURCE_LICENSE_BLOCKED: &str = "resource_license_blocked";
    pub const RESOURCE_ALREADY_INSTALLED: &str = "resource_already_installed";

    pub const PROVIDER_MANIFEST_INVALID: &str = "provider_manifest_invalid";
    pub const PROVIDER_UNSUPPORTED_HOST: &str = "provider_unsupported_host";
    pub const PROVIDER_NOT_INSTALLED: &str = "provider_not_installed";
    pub const PROVIDER_HEALTH_FAILED: &str = "provider_health_failed";

    pub const DEPLOY_ANTICHEAT_BLOCKED: &str = "deploy_anticheat_blocked";
    pub const DEPLOY_UNSAFE_PATH: &str = "deploy_unsafe_path";
    pub const DEPLOY_GAME_RUNNING: &str = "deploy_game_running";
    pub const DEPLOY_CONFIRMATION_REQUIRED: &str = "deploy_confirmation_required";
    pub const DEPLOY_MODIFICATION_DISABLED: &str = "deploy_modification_disabled";
    pub const DEPLOY_NO_FILES: &str = "deploy_no_files";
    pub const DEPLOY_TARGET_MODIFIED: &str = "deploy_target_modified";
    pub const DEPLOY_TARGET_KIND: &str = "deploy_target_kind";

    pub const TRANSACTION_ROLLBACK_CONFLICT: &str = "transaction_rollback_conflict";
    pub const TRANSACTION_RECOVERY_REQUIRED: &str = "transaction_recovery_required";

    pub const JOB_CANCELLED: &str = "job_cancelled";
    pub const JOB_FAILED: &str = "job_failed";

    pub const PROCESS_TIMEOUT: &str = "process_timeout";
    pub const IO_FAILURE: &str = "io_failure";
    pub const JSON_FAILURE: &str = "json_failure";
    pub const TOOL_MISSING: &str = "tool_missing";
    pub const CAPTURE_WINDOW_NOT_FOUND: &str = "capture_window_not_found";
}

/// Domain error carrying a stable code, an English developer message, optional
/// structured details and an optional source error. The CLI/MCP layers localize
/// the message through `error.<code>` and never change the code.
pub struct NbError {
    code: &'static str,
    message: String,
    details: serde_json::Map<String, serde_json::Value>,
    source: Option<Box<dyn std::error::Error + Send + Sync>>,
}

impl NbError {
    pub fn new(code: &'static str, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
            details: serde_json::Map::new(),
            source: None,
        }
    }

    pub fn from_source(
        code: &'static str,
        message: impl Into<String>,
        source: impl std::error::Error + Send + Sync + 'static,
    ) -> Self {
        Self {
            code,
            message: message.into(),
            details: serde_json::Map::new(),
            source: Some(Box::new(source)),
        }
    }

    pub fn with_detail(
        mut self,
        key: impl Into<String>,
        value: impl Into<serde_json::Value>,
    ) -> Self {
        self.details.insert(key.into(), value.into());
        self
    }

    pub fn code(&self) -> &'static str {
        self.code
    }

    pub fn message(&self) -> &str {
        &self.message
    }

    pub fn details(&self) -> &serde_json::Map<String, serde_json::Value> {
        &self.details
    }

    pub fn detail(&self, key: &str) -> Option<&serde_json::Value> {
        self.details.get(key)
    }

    pub fn usage(command: &str) -> Self {
        Self::new(
            codes::USAGE_UNKNOWN_COMMAND,
            format!("unknown command: {command}"),
        )
    }

    pub fn missing_argument(argument: &str) -> Self {
        Self::new(
            codes::USAGE_MISSING_ARGUMENT,
            format!("missing required argument: {argument}"),
        )
        .with_detail("argument", argument)
    }

    pub fn invalid_option(option: &str, value: &str) -> Self {
        Self::new(
            codes::USAGE_INVALID_OPTION,
            format!("invalid value for {option}: {value}"),
        )
        .with_detail("option", option)
        .with_detail("value", value)
    }

    pub fn not_found(code: &'static str, kind: &str, id: &str) -> Self {
        Self::new(code, format!("{kind} not found: {id}"))
            .with_detail("kind", kind)
            .with_detail("id", id)
    }

    pub fn io(context: impl Into<String>, source: std::io::Error) -> Self {
        Self::from_source(codes::IO_FAILURE, context.into(), source)
    }

    pub fn json(context: impl Into<String>, source: serde_json::Error) -> Self {
        Self::from_source(codes::JSON_FAILURE, context.into(), source)
    }

    /// Render the localizable message for `error.<code>`. Falls back to the
    /// English developer message when the catalog lacks the key.
    pub fn localized(&self, localizer: &crate::i18n::Localizer) -> String {
        let key = format!("error.{}", self.code);
        if !localizer.has_key(&key) {
            return self.message.clone();
        }
        let detail = |name: &str| {
            self.details
                .get(name)
                .and_then(|value| value.as_str())
                .unwrap_or("")
                .to_string()
        };
        let args: Vec<String> = match self.code {
            codes::USAGE_UNKNOWN_COMMAND => vec![detail("command")],
            codes::USAGE_UNKNOWN_OPTION => vec![detail("option")],
            codes::USAGE_UNEXPECTED_ARGUMENT | codes::USAGE_MISSING_ARGUMENT => {
                vec![detail("argument")]
            }
            codes::USAGE_INVALID_OPTION => vec![detail("option"), detail("value")],
            codes::RESOURCE_HASH_MISMATCH => {
                vec![detail("id"), detail("expected"), detail("actual")]
            }
            codes::RESOURCE_HASH_MISSING | codes::RESOURCE_NOT_FOUND => vec![detail("id")],
            codes::RESOURCE_LICENSE_BLOCKED | codes::RESOURCE_DOWNLOAD_FAILED => {
                vec![detail("id"), detail("detail")]
            }
            codes::RESOURCE_ALREADY_INSTALLED => vec![detail("id"), detail("version")],
            codes::TOOL_MISSING => vec![detail("tool")],
            codes::CAPTURE_WINDOW_NOT_FOUND => vec![detail("window")],
            _ => vec![self.message.clone()],
        };
        let refs: Vec<&str> = args.iter().map(String::as_str).collect();
        localizer.t_args(&key, &refs)
    }
}

impl fmt::Display for NbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code, self.message)
    }
}

impl fmt::Debug for NbError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("NbError")
            .field("code", &self.code)
            .field("message", &self.message)
            .field("details", &self.details)
            .field("source", &self.source.as_ref().map(|s| s.to_string()))
            .finish()
    }
}

impl std::error::Error for NbError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        self.source
            .as_deref()
            .map(|s| s as &(dyn std::error::Error + 'static))
    }
}

impl From<std::io::Error> for NbError {
    fn from(value: std::io::Error) -> Self {
        Self::from_source(codes::IO_FAILURE, value.to_string(), value)
    }
}

impl From<serde_json::Error> for NbError {
    fn from(value: serde_json::Error) -> Self {
        Self::from_source(codes::JSON_FAILURE, value.to_string(), value)
    }
}

pub type Result<T> = std::result::Result<T, NbError>;
