use neuralbridge_core::Result;
use neuralbridge_core::error::{NbError, codes};
use serde_json::json;

use crate::context::CliContext;
use crate::help;
use crate::output::CommandOutput;

pub fn run(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let words: Vec<String> = matches.positionals.clone();
    let (topic, text) = if words.is_empty() {
        (
            "root".to_string(),
            help::render_root(&ctx.localizer, env!("CARGO_PKG_VERSION")),
        )
    } else {
        let text = help::render_for_words(&ctx.localizer, &words).ok_or_else(|| {
            NbError::new(
                codes::USAGE_UNKNOWN_COMMAND,
                format!("unknown command: neuralbridge {}", words.join(" ")),
            )
        })?;
        (words.join(" "), text)
    };
    Ok(CommandOutput::new(
        json!({"topic": topic, "text": text}),
        text,
    ))
}
