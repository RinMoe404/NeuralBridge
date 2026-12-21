use crate::args::{CommandSpec, GLOBAL_OPTIONS, OptionSpec, PositionalSpec};

mod deployment;
mod environment;
mod experiments;
mod games;
mod maintenance;
mod providers;
mod resources;

pub(super) const NO_OPTIONS: &[OptionSpec] = &[];
pub(super) const NO_POSITIONALS: &[PositionalSpec] = &[];
pub(super) const NO_CHILDREN: &[CommandSpec] = &[];

const ROOT_CHILDREN: &[CommandSpec] = &[
    environment::DOCTOR_SPEC,
    environment::HW_SPEC,
    environment::COMPAT_SPEC,
    games::GAMES_SPEC,
    resources::RESOURCES_SPEC,
    resources::MODELS_SPEC,
    resources::ENGINES_SPEC,
    providers::PROVIDERS_SPEC,
    deployment::DEPLOY_SPEC,
    deployment::TXN_SPEC,
    deployment::JOBS_SPEC,
    experiments::PERF_SPEC,
    experiments::QUALITY_SPEC,
    experiments::CAPTURE_SPEC,
    maintenance::CONFIG_SPEC,
    maintenance::I18N_SPEC,
    maintenance::MCP_SPEC,
    maintenance::HELP_SPEC,
];

pub static ROOT: CommandSpec = CommandSpec {
    name: "neuralbridge",
    about: "app.description",
    group: None,
    children: ROOT_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &[
        "neuralbridge hw detect",
        "neuralbridge games scan",
        "neuralbridge help",
    ],
};

pub fn global_options() -> &'static [OptionSpec] {
    GLOBAL_OPTIONS
}

pub fn find_path_words(words: &[&str]) -> Option<&'static CommandSpec> {
    let mut current = &ROOT;
    for word in words {
        current = current.child(word)?;
    }
    Some(current)
}
