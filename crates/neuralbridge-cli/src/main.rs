mod args;
mod commands;
mod context;
mod help;
mod output;
mod spec;

use std::process::ExitCode;

use neuralbridge_core::i18n::Localizer;
use neuralbridge_core::{error::NbError, logging};
use serde_json::json;

use crate::context::CliContext;

#[tokio::main]
async fn main() -> ExitCode {
    let tokens: Vec<String> = std::env::args().skip(1).collect();

    if tokens.first().map(String::as_str) == Some("__job-worker") {
        let Some(id) = tokens.get(1) else {
            return ExitCode::from(2);
        };
        return match commands::jobs::run_hidden_worker(id).await {
            Ok(()) => ExitCode::SUCCESS,
            Err(_) => ExitCode::from(1),
        };
    }

    let matches = match args::parse(&spec::ROOT, &tokens) {
        Ok(matches) => matches,
        Err(error) => return early_error(&tokens, &error),
    };

    if matches.global.version {
        return print_version(matches.global.json);
    }

    let ctx = match CliContext::from_matches(&matches) {
        Ok(ctx) => ctx,
        Err(error) => return early_error(&tokens, &error),
    };

    if matches.global.help {
        let path = matches.command_path.clone();
        let (data, text) = if path.is_empty() {
            (
                json!({"topic": "root"}),
                help::render_root(&ctx.localizer, env!("CARGO_PKG_VERSION")),
            )
        } else {
            (
                json!({"topic": path.join(" ")}),
                help::render_command(&ctx.localizer, matches.command, &path),
            )
        };
        let mut payload = data;
        payload["text"] = json!(text);
        output::emit_success(&ctx, "help", output::CommandOutput::new(payload, text));
        return ExitCode::SUCCESS;
    }

    if matches.command_path.is_empty() {
        let text = help::render_root(&ctx.localizer, env!("CARGO_PKG_VERSION"));
        output::emit_success(
            &ctx,
            "help",
            output::CommandOutput::new(json!({"topic": "root", "text": text}), text),
        );
        return ExitCode::SUCCESS;
    }

    let _log_guard = match logging::init(&ctx.paths, ctx.global.verbose, ctx.global.quiet) {
        Ok(guard) => guard,
        Err(error) => {
            let code = output::emit_error(&ctx, &matches.command_path.join(" "), &error);
            return exit_code(code);
        }
    };

    if matches.command_path == ["mcp", "serve"] {
        // stdout/stdin belong to the MCP transport; no CLI envelope is printed.
        return match commands::mcp::serve(&ctx.paths) {
            Ok(code) => exit_code(code),
            Err(error) => {
                eprintln!("{}", error.localized(&ctx.localizer));
                exit_code(output::exit_code(error.code()))
            }
        };
    }

    let command = matches.command_path.join(" ");
    match commands::dispatch(&ctx, &matches).await {
        Ok(result) => {
            output::emit_success(&ctx, &command, result);
            ExitCode::SUCCESS
        }
        Err(error) => exit_code(output::emit_error(&ctx, &command, &error)),
    }
}

fn exit_code(code: i32) -> ExitCode {
    ExitCode::from(code.clamp(0, 255) as u8)
}

fn print_version(json_output: bool) -> ExitCode {
    let version = env!("CARGO_PKG_VERSION");
    if json_output {
        let envelope = json!({
            "schemaVersion": output::SCHEMA_VERSION,
            "ok": true,
            "command": "version",
            "data": {
                "name": "NeuralBridge",
                "version": version,
                "mcpServer": "dlss5-mcp",
                "cli": "neuralbridge"
            },
            "warnings": []
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&envelope).unwrap_or_default()
        );
    } else {
        println!("NeuralBridge {version}  ·  dlss5-mcp");
    }
    ExitCode::SUCCESS
}

/// Report a parse/context error before a full context exists. The error code
/// stays machine-readable; the message follows the requested UI language.
fn early_error(tokens: &[String], error: &NbError) -> ExitCode {
    let json_output = tokens.iter().any(|token| token == "--json");
    let localizer = Localizer::new(args::peek_language(tokens).as_deref());
    let message = error.localized(&localizer);
    if json_output {
        let envelope = json!({
            "schemaVersion": output::SCHEMA_VERSION,
            "ok": false,
            "command": "",
            "warnings": [],
            "error": {
                "code": error.code(),
                "messageKey": format!("error.{}", error.code()),
                "message": message,
                "details": serde_json::Value::Object(error.details().clone()),
            }
        });
        println!(
            "{}",
            serde_json::to_string_pretty(&envelope).unwrap_or_default()
        );
    } else {
        eprintln!("{}", localizer.t_args("out.error", &[&message]));
    }
    exit_code(output::exit_code(error.code()))
}
