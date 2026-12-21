use std::collections::{BTreeMap, BTreeSet};

use neuralbridge_core::error::{NbError, Result, codes};

use super::{CommandSpec, GlobalOptions, Matches};

/// Parse raw arguments. Command words are matched while walking the spec tree;
/// once a positional appears, later bare tokens are positional values.

pub fn parse(spec: &'static CommandSpec, tokens: &[String]) -> Result<Matches> {
    let mut current = spec;
    let mut path: Vec<&'static str> = Vec::new();
    let mut options: BTreeMap<&'static str, String> = BTreeMap::new();
    let mut flags: BTreeSet<&'static str> = BTreeSet::new();
    let mut positionals = Vec::new();
    let mut global = GlobalOptions::default();
    let mut positional_mode = false;
    let mut literal_mode = false;
    let mut index = 0usize;

    while index < tokens.len() {
        let token = &tokens[index];
        if token == "--" {
            positional_mode = true;
            literal_mode = true;
            index += 1;
            continue;
        }

        if !literal_mode && token.starts_with("--") {
            let (name, inline) = match token[2..].split_once('=') {
                Some((name, value)) => (name, Some(value.to_string())),
                None => (&token[2..], None),
            };
            let option = current.find_option(name).ok_or_else(|| {
                NbError::new(
                    codes::USAGE_UNKNOWN_OPTION,
                    format!("unknown option --{name}"),
                )
                .with_detail("option", format!("--{name}"))
            })?;

            if option.takes_value {
                let value = match inline {
                    Some(value) => value,
                    None => {
                        index += 1;
                        tokens.get(index).cloned().ok_or_else(|| {
                            NbError::new(
                                codes::USAGE_MISSING_ARGUMENT,
                                format!("--{} requires a value", option.long),
                            )
                            .with_detail(
                                "argument",
                                format!("--{} <{}>", option.long, option.value_name),
                            )
                        })?
                    }
                };
                apply_value(&mut global, option.long, &value);
                options.insert(option.long, value);
            } else {
                if inline.is_some() {
                    return Err(NbError::new(
                        codes::USAGE_INVALID_OPTION,
                        format!("--{} does not take a value", option.long),
                    )
                    .with_detail("option", format!("--{}", option.long)));
                }
                apply_flag(&mut global, option.long);
                flags.insert(option.long);
            }
            index += 1;
            continue;
        }

        if !literal_mode && token.starts_with('-') && token.len() > 1 {
            let short = token[1..].chars().next().unwrap_or('-');
            let option = current.find_short(short).ok_or_else(|| {
                NbError::new(
                    codes::USAGE_UNKNOWN_OPTION,
                    format!("unknown option -{short}"),
                )
                .with_detail("option", format!("-{short}"))
            })?;
            if option.takes_value {
                index += 1;
                let value = tokens.get(index).cloned().ok_or_else(|| {
                    NbError::new(
                        codes::USAGE_MISSING_ARGUMENT,
                        format!("-{short} requires a value"),
                    )
                })?;
                apply_value(&mut global, option.long, &value);
                options.insert(option.long, value);
            } else {
                apply_flag(&mut global, option.long);
                flags.insert(option.long);
            }
            index += 1;
            continue;
        }

        if !positional_mode {
            if let Some(child) = current.child(token) {
                current = child;
                path.push(child.name);
                index += 1;
                continue;
            }
            if path.is_empty() {
                return Err(NbError::new(
                    codes::USAGE_UNKNOWN_COMMAND,
                    format!("unknown command: {token}"),
                )
                .with_detail("command", token.clone()));
            }
        }
        positional_mode = true;
        positionals.push(token.clone());
        index += 1;
    }

    let required = current
        .positionals
        .iter()
        .filter(|positional| positional.required)
        .count();
    if positionals.len() < required {
        let missing = current
            .positionals
            .get(positionals.len())
            .map(|positional| positional.name)
            .unwrap_or("argument");
        return Err(NbError::missing_argument(missing));
    }
    let allowed = current.positionals.len();
    if positionals.len() > allowed {
        return Err(NbError::new(
            codes::USAGE_UNEXPECTED_ARGUMENT,
            format!("unexpected argument: {}", positionals[allowed]),
        )
        .with_detail("argument", positionals[allowed].clone()));
    }

    Ok(Matches {
        command: current,
        command_path: path,
        options,
        flags,
        positionals,
        global,
    })
}

fn apply_value(global: &mut GlobalOptions, name: &str, value: &str) {
    match name {
        "lang" => global.lang = Some(value.to_string()),
        "data-dir" => global.data_dir = Some(value.to_string()),
        "timeout" => global.timeout_secs = value.parse().ok(),
        _ => {}
    }
}

fn apply_flag(global: &mut GlobalOptions, name: &str) {
    match name {
        "json" => global.json = true,
        "verbose" => global.verbose = true,
        "quiet" => global.quiet = true,
        "no-color" => global.no_color = true,
        "yes" => global.yes = true,
        "dry-run" => global.dry_run = true,
        "async" => global.asynchronous = true,
        "force" => global.force = true,
        "help" => global.help = true,
        "version" => global.version = true,
        _ => {}
    }
}

/// Best-effort language extraction for errors that happen before full parsing.
pub fn peek_language(tokens: &[String]) -> Option<String> {
    let mut index = 0;
    while index < tokens.len() {
        let token = &tokens[index];
        if let Some(value) = token.strip_prefix("--lang=") {
            return Some(value.to_string());
        }
        if token == "--lang" {
            return tokens.get(index + 1).cloned();
        }
        index += 1;
    }
    None
}
