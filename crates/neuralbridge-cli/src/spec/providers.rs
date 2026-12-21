use super::{NO_CHILDREN, NO_OPTIONS, NO_POSITIONALS};
use crate::args::{CommandSpec, OptionSpec, PositionalSpec};

const PROVIDERS_INSTALL_OPTIONS: &[OptionSpec] = &[OptionSpec {
    long: "reinstall",
    short: None,
    takes_value: false,
    value_name: "",
    help: "cli.option.reinstall",
    global: false,
}];

const PROVIDERS_INSTALL: CommandSpec = CommandSpec {
    name: "install",
    about: "cmd.providers.install",
    group: None,
    children: NO_CHILDREN,
    options: PROVIDERS_INSTALL_OPTIONS,
    positionals: &[PositionalSpec {
        name: "providerId",
        help: "cli.arg.providerId",
        required: true,
    }],
    examples: &["neuralbridge providers install optiscaler"],
};

const PROVIDERS_LIST: CommandSpec = CommandSpec {
    name: "list",
    about: "cmd.providers.list",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge providers list --json"],
};

const PROVIDERS_HEALTH: CommandSpec = CommandSpec {
    name: "health",
    about: "cmd.providers.health",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "providerId",
        help: "cli.arg.providerId",
        required: false,
    }],
    examples: &["neuralbridge providers health optiscaler"],
};

const PROVIDERS_REMOVE: CommandSpec = CommandSpec {
    name: "remove",
    about: "cmd.providers.remove",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "providerId",
        help: "cli.arg.providerId",
        required: true,
    }],
    examples: &["neuralbridge providers remove optiscaler"],
};

const PROVIDERS_CHILDREN: &[CommandSpec] = &[
    PROVIDERS_LIST,
    PROVIDERS_INSTALL,
    PROVIDERS_HEALTH,
    PROVIDERS_REMOVE,
];
pub(super) const PROVIDERS_SPEC: CommandSpec = CommandSpec {
    name: "providers",
    about: "cmd.providers",
    group: Some("cli.group.providers"),
    children: PROVIDERS_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &[
        "neuralbridge providers list",
        "neuralbridge providers install optiscaler",
    ],
};
