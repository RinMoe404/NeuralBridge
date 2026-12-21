use neuralbridge_core::i18n::Localizer;

use crate::args::CommandSpec;
use crate::spec::{ROOT, global_options};

fn option_line(option: &crate::args::OptionSpec, localizer: &Localizer) -> String {
    let mut flags = String::from("  ");
    if let Some(short) = option.short {
        flags.push('-');
        flags.push(short);
        flags.push_str(", ");
    }
    flags.push_str("--");
    flags.push_str(option.long);
    if option.takes_value {
        flags.push_str(&format!(" <{}>", option.value_name));
    }
    format!("{:<42} {}", flags, localizer.t(option.help))
}

pub fn render_root(localizer: &Localizer, version: &str) -> String {
    let mut lines = Vec::new();
    lines.push(localizer.t_args("cli.banner", &[version, &localizer.t("app.tagline")]));
    lines.push(String::new());
    lines.push(localizer.t("cli.usage"));
    lines.push(String::new());
    lines.push(localizer.t("cli.help.description"));
    lines.push(String::new());
    lines.push(localizer.t("cli.help.commands"));

    let mut groups: Vec<&str> = Vec::new();
    for child in ROOT.children {
        if let Some(group) = child.group {
            if !groups.contains(&group) {
                groups.push(group);
            }
        }
    }
    for group in groups {
        lines.push(format!("  {}:", localizer.t(group)));
        for child in ROOT
            .children
            .iter()
            .filter(|child| child.group == Some(group))
        {
            lines.push(format!(
                "    {:<18} {}",
                child.name,
                localizer.t(child.about)
            ));
        }
    }

    lines.push(String::new());
    lines.push(localizer.t("cli.help.options"));
    for option in global_options() {
        lines.push(option_line(option, localizer));
    }

    if !ROOT.examples.is_empty() {
        lines.push(String::new());
        lines.push(localizer.t("cli.help.examples"));
        for example in ROOT.examples {
            lines.push(format!("  {example}"));
        }
    }
    lines.push(String::new());
    lines.push(localizer.t("cli.help.footer"));
    lines.join("\n")
}

pub fn render_command(localizer: &Localizer, spec: &'static CommandSpec, path: &[&str]) -> String {
    let mut lines = Vec::new();
    lines.push(localizer.t(spec.about));
    lines.push(String::new());
    lines.push(format!(
        "{}: {}",
        localizer.t("cli.label.usage"),
        spec.usage(path)
    ));
    lines.push(String::new());

    if !spec.children.is_empty() {
        lines.push(localizer.t("cli.help.commands"));
        for child in spec.children {
            lines.push(format!("  {:<18} {}", child.name, localizer.t(child.about)));
        }
        lines.push(String::new());
    }

    if !spec.positionals.is_empty() {
        lines.push(localizer.t("cli.help.arguments"));
        for positional in spec.positionals {
            lines.push(format!(
                "  {:<18} {}",
                positional.name,
                localizer.t(positional.help)
            ));
        }
        lines.push(String::new());
    }

    let mut options = spec.options.to_vec();
    for option in global_options() {
        if !options.iter().any(|existing| existing.long == option.long) {
            options.push(*option);
        }
    }
    if !options.is_empty() {
        lines.push(localizer.t("cli.label.options"));
        for option in options {
            lines.push(option_line(&option, localizer));
        }
        lines.push(String::new());
    }

    if !spec.examples.is_empty() {
        lines.push(localizer.t("cli.help.examples"));
        for example in spec.examples {
            lines.push(format!("  {example}"));
        }
        lines.push(String::new());
    }

    lines.push(localizer.t("cli.help.footer"));
    lines.join("\n")
}

/// Resolve a `help a b c` word sequence to a spec and render its help.
pub fn render_for_words(localizer: &Localizer, words: &[String]) -> Option<String> {
    let path_words: Vec<&str> = words.iter().map(String::as_str).collect();
    let spec = crate::spec::find_path_words(&path_words)?;
    Some(render_command(localizer, spec, &path_words))
}
