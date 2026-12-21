use neuralbridge_core::error::NbError;
use serde_json::{Value, json};

use crate::context::CliContext;

pub const SCHEMA_VERSION: &str = "1";

pub struct CommandOutput {
    pub data: Value,
    pub warnings: Vec<String>,
    pub human: String,
}

impl CommandOutput {
    pub fn new(data: Value, human: impl Into<String>) -> Self {
        Self {
            data,
            warnings: Vec::new(),
            human: human.into(),
        }
    }

    pub fn with_warnings(mut self, warnings: Vec<String>) -> Self {
        self.warnings = warnings;
        self
    }
}

/// Emit a successful result. JSON goes to stdout and is the only output in
/// `--json` mode; human text is suppressed when `--quiet` is set.
pub fn emit_success(ctx: &CliContext, command: &str, output: CommandOutput) {
    if ctx.global.json {
        let envelope = json!({
            "schemaVersion": SCHEMA_VERSION,
            "ok": true,
            "command": command,
            "data": output.data,
            "warnings": output.warnings,
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&envelope).unwrap_or_default()
        );
    } else {
        if !ctx.global.quiet && !output.human.is_empty() {
            println!("{}", output.human);
        }
        for warning in &output.warnings {
            eprintln!("{}", ctx.localizer.t_args("out.warning", &[warning]));
        }
    }
}

/// Emit a failure and return the process exit code. Error codes remain stable
/// and English; only the human message is localized.
pub fn emit_error(ctx: &CliContext, command: &str, error: &NbError) -> i32 {
    let localized = error.localized(&ctx.localizer);
    if ctx.global.json {
        let envelope = json!({
            "schemaVersion": SCHEMA_VERSION,
            "ok": false,
            "command": command,
            "warnings": [],
            "error": {
                "code": error.code(),
                "messageKey": format!("error.{}", error.code()),
                "message": localized,
                "details": Value::Object(error.details().clone()),
            }
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&envelope).unwrap_or_default()
        );
    } else {
        eprintln!("{}", ctx.localizer.t_args("out.error", &[&localized]));
        if !error.details().is_empty() {
            if let Ok(pretty) = serde_json::to_string(error.details()) {
                eprintln!("  {}", pretty);
            }
        }
    }
    exit_code(error.code())
}

pub fn exit_code(code: &str) -> i32 {
    match code {
        "usage_unknown_command"
        | "usage_unknown_option"
        | "usage_unexpected_argument"
        | "usage_missing_argument"
        | "usage_invalid_option"
        | "usage_missing_confirmation" => 2,
        "game_not_found"
        | "resource_not_found"
        | "provider_not_found"
        | "transaction_not_found"
        | "job_not_found" => 3,
        "compatibility_unsupported" | "compatibility_unknown" => 4,
        "resource_hash_missing" | "resource_hash_mismatch" => 5,
        "deploy_anticheat_blocked" | "deploy_unsafe_path" | "deploy_confirmation_required" => 6,
        "job_failed" => 7,
        "job_cancelled" => 8,
        _ => 1,
    }
}
