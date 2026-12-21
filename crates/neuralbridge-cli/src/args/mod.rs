use std::collections::{BTreeMap, BTreeSet};

use neuralbridge_core::error::{NbError, Result};

mod parser;
pub use parser::{parse, peek_language};

/// Global flags accepted before or after any command.
#[derive(Debug, Clone, Default)]
pub struct GlobalOptions {
    pub json: bool,
    pub lang: Option<String>,
    pub data_dir: Option<String>,
    pub verbose: bool,
    pub quiet: bool,
    pub no_color: bool,
    pub yes: bool,
    pub dry_run: bool,
    pub asynchronous: bool,
    pub force: bool,
    pub timeout_secs: Option<u64>,
    pub help: bool,
    pub version: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct OptionSpec {
    pub long: &'static str,
    pub short: Option<char>,
    pub takes_value: bool,
    pub value_name: &'static str,
    /// Localization key for the option description.
    pub help: &'static str,
    pub global: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct PositionalSpec {
    pub name: &'static str,
    /// Localization key for the argument description.
    pub help: &'static str,
    pub required: bool,
}

#[derive(Debug, Clone, Copy)]
pub struct CommandSpec {
    pub name: &'static str,
    /// Localization key for the command summary.
    pub about: &'static str,
    pub group: Option<&'static str>,
    pub children: &'static [CommandSpec],
    pub options: &'static [OptionSpec],
    pub positionals: &'static [PositionalSpec],
    pub examples: &'static [&'static str],
}

impl CommandSpec {
    pub fn child(&self, name: &str) -> Option<&'static CommandSpec> {
        self.children
            .iter()
            .find(|child| child.name.eq_ignore_ascii_case(name))
    }

    pub fn is_leaf(&self) -> bool {
        self.children.is_empty()
    }

    pub fn usage(&self, path: &[&str]) -> String {
        let mut usage = format!("neuralbridge {}", path.join(" "));
        for positional in self.positionals {
            usage.push(' ');
            if positional.required {
                usage.push_str(&format!("<{}>", positional.name));
            } else {
                usage.push_str(&format!("[{}]", positional.name));
            }
        }
        if !self.options.is_empty() || !path.is_empty() {
            usage.push_str(" [options]");
        }
        usage
    }

    fn find_option(&self, name: &str) -> Option<OptionSpec> {
        self.options
            .iter()
            .copied()
            .find(|option| option.long == name)
            .or_else(|| {
                GLOBAL_OPTIONS
                    .iter()
                    .copied()
                    .find(|option| option.long == name)
            })
    }

    fn find_short(&self, short: char) -> Option<OptionSpec> {
        self.options
            .iter()
            .copied()
            .find(|option| option.short == Some(short))
            .or_else(|| {
                GLOBAL_OPTIONS
                    .iter()
                    .copied()
                    .find(|option| option.short == Some(short))
            })
    }
}

pub const GLOBAL_OPTIONS: &[OptionSpec] = &[
    OptionSpec {
        long: "json",
        short: None,
        takes_value: false,
        value_name: "",
        help: "cli.option.json",
        global: true,
    },
    OptionSpec {
        long: "lang",
        short: None,
        takes_value: true,
        value_name: "locale",
        help: "cli.option.lang",
        global: true,
    },
    OptionSpec {
        long: "data-dir",
        short: None,
        takes_value: true,
        value_name: "path",
        help: "cli.option.dataDir",
        global: true,
    },
    OptionSpec {
        long: "verbose",
        short: None,
        takes_value: false,
        value_name: "",
        help: "cli.option.verbose",
        global: true,
    },
    OptionSpec {
        long: "quiet",
        short: None,
        takes_value: false,
        value_name: "",
        help: "cli.option.quiet",
        global: true,
    },
    OptionSpec {
        long: "no-color",
        short: None,
        takes_value: false,
        value_name: "",
        help: "cli.option.noColor",
        global: true,
    },
    OptionSpec {
        long: "yes",
        short: Some('y'),
        takes_value: false,
        value_name: "",
        help: "cli.option.yes",
        global: true,
    },
    OptionSpec {
        long: "dry-run",
        short: None,
        takes_value: false,
        value_name: "",
        help: "cli.option.dryRun",
        global: true,
    },
    OptionSpec {
        long: "async",
        short: None,
        takes_value: false,
        value_name: "",
        help: "cli.option.async",
        global: true,
    },
    OptionSpec {
        long: "force",
        short: None,
        takes_value: false,
        value_name: "",
        help: "cli.option.force",
        global: true,
    },
    OptionSpec {
        long: "timeout",
        short: None,
        takes_value: true,
        value_name: "seconds",
        help: "cli.option.timeout",
        global: true,
    },
    OptionSpec {
        long: "help",
        short: Some('h'),
        takes_value: false,
        value_name: "",
        help: "cli.help.commands",
        global: true,
    },
    OptionSpec {
        long: "version",
        short: Some('V'),
        takes_value: false,
        value_name: "",
        help: "app.version",
        global: true,
    },
];

#[derive(Debug, Clone)]
pub struct Matches {
    pub command: &'static CommandSpec,
    pub command_path: Vec<&'static str>,
    pub options: BTreeMap<&'static str, String>,
    pub flags: BTreeSet<&'static str>,
    pub positionals: Vec<String>,
    pub global: GlobalOptions,
}

impl Matches {
    pub fn option(&self, name: &str) -> Option<&str> {
        self.options.get(name).map(String::as_str)
    }

    pub fn flag(&self, name: &str) -> bool {
        self.flags.contains(name)
    }

    pub fn positional(&self, index: usize) -> Option<&str> {
        self.positionals.get(index).map(String::as_str)
    }

    pub fn require_positional(&self, index: usize) -> Result<&str> {
        self.positionals
            .get(index)
            .map(String::as_str)
            .ok_or_else(|| {
                let name = self
                    .command
                    .positionals
                    .get(index)
                    .map(|p| p.name)
                    .unwrap_or("argument");
                NbError::missing_argument(name)
            })
    }
}
