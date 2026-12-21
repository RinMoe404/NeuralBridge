use super::{NO_CHILDREN, NO_OPTIONS, NO_POSITIONALS};
use crate::args::{CommandSpec, OptionSpec, PositionalSpec};

const HW_OPTIONS: &[OptionSpec] = &[];

const HW_DETECT: CommandSpec = CommandSpec {
    name: "detect",
    about: "cmd.hw.detect",
    group: None,
    children: NO_CHILDREN,
    options: HW_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge hw detect --json"],
};

const HW_SHOW: CommandSpec = CommandSpec {
    name: "show",
    about: "cmd.hw.show",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge hw show"],
};

const HW_CHILDREN: &[CommandSpec] = &[HW_DETECT, HW_SHOW];
pub(super) const HW_SPEC: CommandSpec = CommandSpec {
    name: "hw",
    about: "cmd.hw",
    group: Some("cli.group.environment"),
    children: HW_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge hw detect", "neuralbridge hw show --json"],
};

const COMPAT_CHECK: CommandSpec = CommandSpec {
    name: "check",
    about: "cmd.compat.check",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "feature",
        help: "cli.option.feature",
        required: true,
    }],
    examples: &["neuralbridge compat check dlss5_nr"],
};

const COMPAT_LIST: CommandSpec = CommandSpec {
    name: "list",
    about: "cmd.compat.list",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge compat list --json"],
};

const COMPAT_CHILDREN: &[CommandSpec] = &[COMPAT_LIST, COMPAT_CHECK];
pub(super) const COMPAT_SPEC: CommandSpec = CommandSpec {
    name: "compat",
    about: "cmd.compat",
    group: Some("cli.group.environment"),
    children: COMPAT_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge compat list"],
};

pub(super) const DOCTOR_SPEC: CommandSpec = CommandSpec {
    name: "doctor",
    about: "cmd.doctor",
    group: Some("cli.group.environment"),
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge doctor --json"],
};
