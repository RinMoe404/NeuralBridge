pub mod atomic;
pub mod hash;
pub mod lock;
pub mod path_guard;
pub mod process;
pub mod text;

use std::path::Path;

use crate::error::{NbError, Result};

pub use atomic::{atomic_write_bytes, atomic_write_json, atomic_write_text, read_json};
pub use hash::{is_sha256, sha256_bytes, sha256_file, verify_sha256};
pub use lock::ExclusiveLock;
pub use path_guard::{ensure_inside, ensure_safe_deployment_target, is_windows_system_path};
pub use process::{ToolOutput, find_tool, nvidia_smi_candidates, run_tool};

/// Convert a path into a normalized forward-slash string for cross-platform
/// comparisons and diagnostics.
pub fn path_display(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// Parse a boolean supplied on the command line or in configuration.
pub fn parse_bool(value: &str) -> Result<bool> {
    match value.trim().to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "on" => Ok(true),
        "false" | "0" | "no" | "off" => Ok(false),
        _ => Err(NbError::invalid_option("boolean", value)),
    }
}
