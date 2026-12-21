pub mod capture;
pub mod config;
pub mod deploy;
pub mod doctor;
pub mod engines;
pub mod env;
pub mod games;
pub mod helpcmd;
pub mod i18n;
pub mod jobs;
pub mod mcp;
pub mod models;
pub mod perf;
mod progress;
pub mod providers;
pub mod quality;
pub mod resources;
pub mod transactions;

use neuralbridge_core::Result;
use neuralbridge_core::error::{NbError, codes};

use crate::context::CliContext;
use crate::output::CommandOutput;

pub async fn dispatch(ctx: &CliContext, matches: &crate::args::Matches) -> Result<CommandOutput> {
    let path = matches.command_path.clone();
    match path.as_slice() {
        ["doctor"] => doctor::run(ctx),
        ["engines", "list"] => engines::list(ctx),
        ["models", "list"] => models::list(ctx),
        ["models", "verify"] => models::verify(ctx, matches),
        ["hw", "show"] => env::hw_show(ctx),
        ["compat", "list"] => env::compat_list(ctx),
        ["compat", "check"] => env::compat_check(ctx, matches),
        ["games", "scan"] => games::scan(ctx, matches).await,
        ["games", "list"] => games::list(ctx),
        ["games", "show"] => games::show(ctx, matches),
        ["games", "add"] => games::add(ctx, matches).await,
        ["resources", "list"] => resources::list(ctx, matches),
        ["resources", "show"] => resources::show(ctx, matches),
        ["resources", "install"] => resources::install(ctx, matches).await,
        ["resources", "verify"] => resources::verify(ctx, matches),
        ["resources", "remove"] => resources::remove(ctx, matches),
        ["providers", "list"] => providers::list(ctx),
        ["providers", "install"] => providers::install(ctx, matches).await,
        ["providers", "health"] => providers::health(ctx, matches),
        ["providers", "remove"] => providers::remove(ctx, matches),
        ["deploy", "plan"] => deploy::plan(ctx, matches),
        ["deploy", "apply"] => deploy::apply(ctx, matches),
        ["deploy", "status"] => deploy::status(ctx),
        ["deploy", "rollback"] => deploy::rollback(ctx, matches),
        ["transactions", "list"] => transactions::list(ctx),
        ["transactions", "show"] => transactions::show(ctx, matches),
        ["transactions", "recover"] => transactions::recover(ctx),
        ["transactions", "rollback"] => transactions::rollback(ctx, matches),
        ["jobs", "list"] => jobs::list(ctx),
        ["jobs", "status"] => jobs::status(ctx, matches),
        ["jobs", "cancel"] => jobs::cancel(ctx, matches),
        ["perf", "analyze"] => perf::analyze(ctx, matches),
        ["perf", "capture"] => perf::capture(ctx, matches).await,
        ["quality", "compare"] => quality::compare(ctx, matches),
        ["capture", "desktop"] => capture::desktop(ctx, matches).await,
        ["capture", "window"] => capture::window(ctx, matches).await,
        ["config", "get"] => config::get(ctx, matches),
        ["config", "set"] => config::set(ctx, matches),
        ["config", "list"] => config::list(ctx),
        ["i18n", "list"] => i18n::list(ctx),
        ["i18n", "check"] => i18n::check(ctx, matches),
        ["help"] => helpcmd::run(ctx, matches),
        _ => Err(NbError::new(
            codes::USAGE_UNKNOWN_COMMAND,
            format!("unknown command: neuralbridge {}", path.join(" ")),
        )
        .with_detail("command", format!("neuralbridge {}", path.join(" ")))),
    }
}
