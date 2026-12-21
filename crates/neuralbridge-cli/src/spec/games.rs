use super::{NO_CHILDREN, NO_OPTIONS, NO_POSITIONALS};
use crate::args::{CommandSpec, OptionSpec, PositionalSpec};

const GAMES_SCAN_OPTIONS: &[OptionSpec] = &[OptionSpec {
    long: "platform",
    short: None,
    takes_value: true,
    value_name: "platform",
    help: "cli.option.platform",
    global: false,
}];

const GAMES_SCAN: CommandSpec = CommandSpec {
    name: "scan",
    about: "cmd.games.scan",
    group: None,
    children: NO_CHILDREN,
    options: GAMES_SCAN_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &[
        "neuralbridge games scan",
        "neuralbridge games scan --platform steam --json",
    ],
};

const GAMES_LIST: CommandSpec = CommandSpec {
    name: "list",
    about: "cmd.games.list",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge games list --json"],
};

const GAMES_SHOW: CommandSpec = CommandSpec {
    name: "show",
    about: "cmd.games.show",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "gameId",
        help: "cli.arg.gameId",
        required: true,
    }],
    examples: &["neuralbridge games show steam:739630"],
};

const GAMES_ADD_OPTIONS: &[OptionSpec] = &[OptionSpec {
    long: "name",
    short: None,
    takes_value: true,
    value_name: "name",
    help: "cli.option.name",
    global: false,
}];

const GAMES_ADD: CommandSpec = CommandSpec {
    name: "add",
    about: "cmd.games.add",
    group: None,
    children: NO_CHILDREN,
    options: GAMES_ADD_OPTIONS,
    positionals: &[PositionalSpec {
        name: "path",
        help: "cli.arg.path",
        required: true,
    }],
    examples: &["neuralbridge games add \"D:\\\\Games\\\\MyGame\" --name \"My Game\""],
};

const GAMES_CHILDREN: &[CommandSpec] = &[GAMES_SCAN, GAMES_LIST, GAMES_SHOW, GAMES_ADD];
pub(super) const GAMES_SPEC: CommandSpec = CommandSpec {
    name: "games",
    about: "cmd.games",
    group: Some("cli.group.games"),
    children: GAMES_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge games scan", "neuralbridge games list"],
};
