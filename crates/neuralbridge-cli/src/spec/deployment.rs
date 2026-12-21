use super::{NO_CHILDREN, NO_OPTIONS, NO_POSITIONALS};
use crate::args::{CommandSpec, OptionSpec, PositionalSpec};

const DEPLOY_TARGET_OPTIONS: &[OptionSpec] = &[
    OptionSpec {
        long: "game",
        short: None,
        takes_value: true,
        value_name: "gameId",
        help: "cli.option.game",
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

const DEPLOY_PLAN_OPTIONS: &[OptionSpec] = &[
    DEPLOY_TARGET_OPTIONS[0],
    DEPLOY_TARGET_OPTIONS[1],
    OptionSpec {
        long: "proxy",
        short: None,
        takes_value: true,
        value_name: "dllName",
        help: "cli.option.proxy",
        global: false,
    },
];

const DEPLOY_PLAN: CommandSpec = CommandSpec {
    name: "plan",
    about: "cmd.deploy.plan",
    group: None,
    children: NO_CHILDREN,
    options: DEPLOY_PLAN_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge deploy plan --game steam:1091500 --provider optiscaler"],
};

const DEPLOY_APPLY: CommandSpec = CommandSpec {
    name: "apply",
    about: "cmd.deploy.apply",
    group: None,
    children: NO_CHILDREN,
    options: DEPLOY_PLAN_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge deploy apply --game steam:1091500 --provider optiscaler --yes"],
};

const DEPLOY_STATUS: CommandSpec = CommandSpec {
    name: "status",
    about: "cmd.deploy.status",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge deploy status --json"],
};

const DEPLOY_ROLLBACK: CommandSpec = CommandSpec {
    name: "rollback",
    about: "cmd.deploy.rollback",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "transactionId",
        help: "cli.arg.transactionId",
        required: true,
    }],
    examples: &["neuralbridge deploy rollback 7a0c..."],
};

const DEPLOY_CHILDREN: &[CommandSpec] =
    &[DEPLOY_PLAN, DEPLOY_APPLY, DEPLOY_STATUS, DEPLOY_ROLLBACK];
pub(super) const DEPLOY_SPEC: CommandSpec = CommandSpec {
    name: "deploy",
    about: "cmd.deploy",
    group: Some("cli.group.deployment"),
    children: DEPLOY_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge deploy plan --game steam:1091500 --provider optiscaler"],
};

const TXN_LIST: CommandSpec = CommandSpec {
    name: "list",
    about: "cmd.txn.list",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge transactions list --json"],
};

const TXN_SHOW: CommandSpec = CommandSpec {
    name: "show",
    about: "cmd.txn.show",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "transactionId",
        help: "cli.arg.transactionId",
        required: true,
    }],
    examples: &["neuralbridge transactions show 7a0c..."],
};

const TXN_RECOVER: CommandSpec = CommandSpec {
    name: "recover",
    about: "cmd.txn.recover",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge transactions recover --dry-run"],
};

const TXN_ROLLBACK: CommandSpec = CommandSpec {
    name: "rollback",
    about: "cmd.txn.rollback",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "transactionId",
        help: "cli.arg.transactionId",
        required: true,
    }],
    examples: &["neuralbridge transactions rollback 7a0c..."],
};

const TXN_CHILDREN: &[CommandSpec] = &[TXN_LIST, TXN_SHOW, TXN_RECOVER, TXN_ROLLBACK];
pub(super) const TXN_SPEC: CommandSpec = CommandSpec {
    name: "transactions",
    about: "cmd.transactions",
    group: Some("cli.group.deployment"),
    children: TXN_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge transactions list"],
};

const JOBS_LIST: CommandSpec = CommandSpec {
    name: "list",
    about: "cmd.jobs.list",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge jobs list --json"],
};

const JOBS_STATUS: CommandSpec = CommandSpec {
    name: "status",
    about: "cmd.jobs.status",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "jobId",
        help: "cli.arg.jobId",
        required: true,
    }],
    examples: &["neuralbridge jobs status 7a0c..."],
};

const JOBS_CANCEL: CommandSpec = CommandSpec {
    name: "cancel",
    about: "cmd.jobs.cancel",
    group: None,
    children: NO_CHILDREN,
    options: NO_OPTIONS,
    positionals: &[PositionalSpec {
        name: "jobId",
        help: "cli.arg.jobId",
        required: true,
    }],
    examples: &["neuralbridge jobs cancel 7a0c..."],
};

const JOBS_CHILDREN: &[CommandSpec] = &[JOBS_LIST, JOBS_STATUS, JOBS_CANCEL];
pub(super) const JOBS_SPEC: CommandSpec = CommandSpec {
    name: "jobs",
    about: "cmd.jobs",
    group: Some("cli.group.operations"),
    children: JOBS_CHILDREN,
    options: NO_OPTIONS,
    positionals: NO_POSITIONALS,
    examples: &["neuralbridge jobs list"],
};
