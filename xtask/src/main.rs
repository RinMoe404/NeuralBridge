mod checks;
mod docs;

use anyhow::Result;

fn main() -> Result<()> {
    let command = std::env::args().nth(1).unwrap_or_else(|| "all".to_string());
    let ok = match command.as_str() {
        "i18n-check" => checks::i18n_check()?,
        "linecheck" => checks::line_check()?,
        "docs-check" => docs::docs_check()?,
        "all" => {
            let i18n = checks::i18n_check()?;
            let lines = checks::line_check()?;
            let docs = docs::docs_check()?;
            i18n && lines && docs
        }
        other => {
            anyhow::bail!(
                "unknown xtask command: {other} (expected i18n-check|linecheck|docs-check|all)"
            )
        }
    };
    if ok {
        Ok(())
    } else {
        std::process::exit(1);
    }
}
