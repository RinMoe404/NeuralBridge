use super::{NO_CHILDREN, NO_OPTIONS, NO_POSITIONALS};
use crate::args::{CommandSpec, OptionSpec, PositionalSpec};

const PERF_ANALYZE_OPTIONS: &[OptionSpec] = &[OptionSpec {
    long: "csv",
    short: None,
    takes_value: true,
    value_name: "path",
    help: "cli.option.csv",
    global: false,
}];

const PERF_ANALYZE: CommandSpec = CommandSpec {
    name: "analyze",
    about: "cmd.perf.analyze",
    group: None,
    children: NO_CHILDREN,
    options: PERF_ANALYZE_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge perf analyze --csv capture.csv --json"],
};

const PERF_CAPTURE_OPTIONS: &[OptionSpec] = &[
    OptionSpec {
        long: "game",
        short: None,
        takes_value: true,
        value_name: "gameId",
        help: "cli.option.game",
        global: false,
    },
    OptionSpec {
        long: "seconds",
        short: None,
        takes_value: true,
        value_name: "seconds",
        help: "cli.option.seconds",
        global: false,
    },
    OptionSpec {
        long: "output",
        short: None,
        takes_value: true,
        value_name: "path",
        help: "cli.option.output",
        global: false,
    },
];

const PERF_CAPTURE: CommandSpec = CommandSpec {
    name: "capture",
    about: "cmd.perf.capture",
    group: None,
    children: NO_CHILDREN,
    options: PERF_CAPTURE_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge perf capture --game steam:1091500 --seconds 60"],
};

const PERF_CHILDREN: &[CommandSpec] = &[PERF_ANALYZE, PERF_CAPTURE];
pub(super) const PERF_SPEC: CommandSpec = CommandSpec {
    name: "perf",
    about: "cmd.perf",
    group: Some("cli.group.operations"),
    children: PERF_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge perf analyze --csv capture.csv"],
};

const QUALITY_COMPARE_OPTIONS: &[OptionSpec] = &[OptionSpec {
    long: "output",
    short: None,
    takes_value: true,
    value_name: "path",
    help: "cli.option.output",
    global: false,
}];

const QUALITY_COMPARE: CommandSpec = CommandSpec {
    name: "compare",
    about: "cmd.quality.compare",
    group: None,
    children: NO_CHILDREN,
    options: QUALITY_COMPARE_OPTIONS,
    positionals: &[
        PositionalSpec {
            name: "imageA",
            help: "cli.arg.imageA",
            required: true,
        },
        PositionalSpec {
            name: "imageB",
            help: "cli.arg.imageB",
            required: true,
        },
    ],
    examples: &["neuralbridge quality compare before.png after.png --json"],
};

const QUALITY_CHILDREN: &[CommandSpec] = &[QUALITY_COMPARE];
pub(super) const QUALITY_SPEC: CommandSpec = CommandSpec {
    name: "quality",
    about: "cmd.quality",
    group: Some("cli.group.operations"),
    children: QUALITY_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge quality compare a.png b.png"],
};

const CAPTURE_DESKTOP_OPTIONS: &[OptionSpec] = &[
    OptionSpec {
        long: "output",
        short: None,
        takes_value: true,
        value_name: "dir",
        help: "cli.option.output",
        global: false,
    },
    OptionSpec {
        long: "frames",
        short: None,
        takes_value: true,
        value_name: "count",
        help: "cli.option.frames",
        global: false,
    },
    OptionSpec {
        long: "interval",
        short: None,
        takes_value: true,
        value_name: "seconds",
        help: "cli.option.interval",
        global: false,
    },
];

const CAPTURE_WINDOW_OPTIONS: &[OptionSpec] = &[
    OptionSpec {
        long: "title",
        short: None,
        takes_value: true,
        value_name: "substring",
        help: "cli.option.title",
        global: false,
    },
    CAPTURE_DESKTOP_OPTIONS[0],
    CAPTURE_DESKTOP_OPTIONS[1],
    CAPTURE_DESKTOP_OPTIONS[2],
];

const CAPTURE_DESKTOP: CommandSpec = CommandSpec {
    name: "desktop",
    about: "cmd.capture.desktop",
    group: None,
    children: NO_CHILDREN,
    options: CAPTURE_DESKTOP_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge capture desktop --frames 10 --interval 0.5"],
};

const CAPTURE_WINDOW: CommandSpec = CommandSpec {
    name: "window",
    about: "cmd.capture.window",
    group: None,
    children: NO_CHILDREN,
    options: CAPTURE_WINDOW_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge capture window --title \"Cyberpunk 2077\""],
};

const CAPTURE_CHILDREN: &[CommandSpec] = &[CAPTURE_DESKTOP, CAPTURE_WINDOW];
pub(super) const CAPTURE_SPEC: CommandSpec = CommandSpec {
    name: "capture",
    about: "cmd.capture",
    group: Some("cli.group.operations"),
    children: CAPTURE_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge capture desktop --frames 5"],
};
