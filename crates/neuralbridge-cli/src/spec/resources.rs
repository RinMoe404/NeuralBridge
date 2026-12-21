use super::{NO_CHILDREN, NO_OPTIONS, NO_POSITIONALS};
use crate::args::{CommandSpec, OptionSpec, PositionalSpec};

const RESOURCES_LIST_OPTIONS: &[OptionSpec] = &[
    OptionSpec {
        long: "kind",
        short: None,
        takes_value: true,
        value_name: "kind",
        help: "cli.option.kind",
        global: false,
    },
    OptionSpec {
        long: "provider",
        short: None,
        takes_value: true,
        value_name: "providerId",
        help: "cli.option.provider",
        global: false,
    },
];

const RESOURCES_LIST: CommandSpec = CommandSpec {
    name: "list",
    about: "cmd.resources.list",
    group: None,
    children: NO_CHILDREN,
    options: RESOURCES_LIST_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge resources list --kind tool"],
};

const RESOURCES_SHOW: CommandSpec = CommandSpec {
    name: "show",
    about: "cmd.resources.show",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "resourceId",
        help: "cli.arg.resourceId",
        required: true,
    }],
    examples: &["neuralbridge resources show presentmon"],
};

const RESOURCES_INSTALL_OPTIONS: &[OptionSpec] = &[
    OptionSpec {
        long: "local-file",
        short: None,
        takes_value: true,
        value_name: "path",
        help: "cli.option.localFile",
        global: false,
    },
    OptionSpec {
        long: "sha256",
        short: None,
        takes_value: true,
        value_name: "digest",
        help: "cli.option.sha256",
        global: false,
    },
];

const RESOURCES_INSTALL: CommandSpec = CommandSpec {
    name: "install",
    about: "cmd.resources.install",
    group: None,
    children: NO_CHILDREN,
    options: RESOURCES_INSTALL_OPTIONS,
    positionals: &[PositionalSpec {
        name: "resourceId",
        help: "cli.arg.resourceId",
        required: true,
    }],
    examples: &[
        "neuralbridge resources install presentmon",
        "neuralbridge resources install community-dlssnr-runtime --local-file nvngx_dlssnr.dll --sha256 ...",
    ],
};

const RESOURCES_VERIFY: CommandSpec = CommandSpec {
    name: "verify",
    about: "cmd.resources.verify",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "resourceId",
        help: "cli.arg.resourceId",
        required: false,
    }],
    examples: &[
        "neuralbridge resources verify",
        "neuralbridge resources verify presentmon",
    ],
};

const RESOURCES_REMOVE: CommandSpec = CommandSpec {
    name: "remove",
    about: "cmd.resources.remove",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "resourceId",
        help: "cli.arg.resourceId",
        required: true,
    }],
    examples: &["neuralbridge resources remove presentmon"],
};

const RESOURCES_CHILDREN: &[CommandSpec] = &[
    RESOURCES_LIST,
    RESOURCES_SHOW,
    RESOURCES_INSTALL,
    RESOURCES_VERIFY,
    RESOURCES_REMOVE,
];
pub(super) const RESOURCES_SPEC: CommandSpec = CommandSpec {
    name: "resources",
    about: "cmd.resources",
    group: Some("cli.group.resources"),
    children: RESOURCES_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &[
        "neuralbridge resources list",
        "neuralbridge resources install presentmon",
    ],
};

const MODELS_LIST: CommandSpec = CommandSpec {
    name: "list",
    about: "cmd.models.list",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge models list --json"],
};

const MODELS_VERIFY: CommandSpec = CommandSpec {
    name: "verify",
    about: "cmd.models.verify",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "resourceId",
        help: "cli.arg.resourceId",
        required: true,
    }],
    examples: &["neuralbridge models verify dlssnr-pytorch"],
};

const MODELS_CHILDREN: &[CommandSpec] = &[MODELS_LIST, MODELS_VERIFY];
pub(super) const MODELS_SPEC: CommandSpec = CommandSpec {
    name: "models",
    about: "cmd.models",
    group: Some("cli.group.resources"),
    children: MODELS_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge models list"],
};

const ENGINES_LIST: CommandSpec = CommandSpec {
    name: "list",
    about: "cmd.engines.list",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge engines list --json"],
};

const ENGINES_CHILDREN: &[CommandSpec] = &[ENGINES_LIST];
pub(super) const ENGINES_SPEC: CommandSpec = CommandSpec {
    name: "engines",
    about: "cmd.engines",
    group: Some("cli.group.resources"),
    children: ENGINES_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge engines list"],
};
