use super::{NO_CHILDREN, NO_OPTIONS, NO_POSITIONALS};
use crate::args::{CommandSpec, PositionalSpec};

const CONFIG_GET: CommandSpec = CommandSpec {
    name: "get",
    about: "cmd.config.get",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "key",
        help: "cli.arg.key",
        required: true,
    }],
    examples: &["neuralbridge config get language"],
};

const CONFIG_SET: CommandSpec = CommandSpec {
    name: "set",
    about: "cmd.config.set",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[
        PositionalSpec {
            name: "key",
            help: "cli.arg.key",
            required: true,
        },
        PositionalSpec {
            name: "value",
            help: "cli.arg.value",
            required: true,
        },
    ],
    examples: &["neuralbridge config set language zh-CN"],
};

const CONFIG_LIST: CommandSpec = CommandSpec {
    name: "list",
    about: "cmd.config.list",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge config list --json"],
};

const CONFIG_CHILDREN: &[CommandSpec] = &[CONFIG_GET, CONFIG_SET, CONFIG_LIST];
pub(super) const CONFIG_SPEC: CommandSpec = CommandSpec {
    name: "config",
    about: "cmd.config",
    group: Some("cli.group.maintenance"),
    children: CONFIG_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge config list"],
};

const I18N_LIST: CommandSpec = CommandSpec {
    name: "list",
    about: "cmd.i18n.list",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge i18n list --json"],
};

const I18N_CHECK: CommandSpec = CommandSpec {
    name: "check",
    about: "cmd.i18n.check",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "locale",
        help: "cli.arg.locale",
        required: false,
    }],
    examples: &["neuralbridge i18n check"],
};

const I18N_CHILDREN: &[CommandSpec] = &[I18N_LIST, I18N_CHECK];
pub(super) const I18N_SPEC: CommandSpec = CommandSpec {
    name: "i18n",
    about: "cmd.i18n",
    group: Some("cli.group.maintenance"),
    children: I18N_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge i18n check"],
};

pub(super) const MCP_SPEC: CommandSpec = CommandSpec {
    name: "mcp",
    about: "cmd.mcp",
    group: Some("cli.group.interop"),
    children: &[CommandSpec {
        name: "serve",
        about: "cmd.mcp.serve",
        group: None,
        children: NO_CHILDREN,
        options: NO_OPTIONS,
        positionals: NO_POSITIONALS,
        examples: &["neuralbridge mcp serve"],
    }],
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge mcp serve"],
};

pub(super) const HELP_SPEC: CommandSpec = CommandSpec {
    name: "help",
    about: "cmd.help",
    group: Some("cli.group.maintenance"),
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "command",
        help: "cli.arg.command",
        required: false,
    }],
    examples: &["neuralbridge help games scan", "neuralbridge games --help"],
};
