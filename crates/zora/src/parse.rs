use std::collections::{HashMap, HashSet};
use std::ffi::OsString;

use crate::command::{name_has_prefix, name_matches, subcommand_matches};
use crate::matches::{ParsedValue, ValueSource};
use crate::{Command, Error, Flag, Invocation, Matches, UsageError};

/// The result of parsing command-line arguments.
#[derive(Debug)]
pub enum Parsed {
    /// A command was selected and is ready to execute.
    Run(Invocation),
    /// Help was requested for the command at this path.
    Help {
        /// The command path from the root command to the command help was
        /// requested for.
        path: Vec<String>,
    },
    /// Version information was requested.
    Version,
    /// Version information was requested for a subcommand.
    VersionForPath {
        /// The command path from the root command to the target command.
        path: Vec<String>,
    },
    /// Completion protocol output was requested.
    Complete(crate::CompletionResult),
    /// A shell completion script was requested.
    CompletionScript {
        /// The target shell.
        shell: crate::Shell,
        /// Whether descriptions should be omitted from the script.
        no_descriptions: bool,
    },
    /// Help for the built-in `completion` subcommand was requested.
    CompletionHelp,
}

impl Command {
    /// Parses command-line arguments.
    ///
    /// The first item is treated as the program name and is ignored.
    pub fn try_parse_from<'a, I, S>(&'a self, args: I) -> std::result::Result<Parsed, Error>
    where
        I: IntoIterator<Item = S>,
        S: Into<OsString>,
    {
        self.validate().map_err(Error::Build)?;

        let mut argv: Vec<OsString> = args.into_iter().map(Into::into).collect();
        if !argv.is_empty() {
            argv.remove(0);
        }
        if let Some(marker) = argv.first().and_then(|arg| arg.to_str())
            && (marker == "__complete" || marker == "__completeNoDesc")
        {
            let no_descriptions = marker == "__completeNoDesc";
            let tokens = argv.split_off(1);
            let result = self.complete_from(tokens);
            let result = if no_descriptions {
                result.without_descriptions()
            } else {
                result
            };
            return Ok(Parsed::Complete(result));
        }
        if argv.is_empty()
            && let Some(default) = &self.default_subcommand
        {
            argv.push(OsString::from(default));
        }
        let mut argv = argv.into_iter();

        let mut current: &'a Command = self;
        let mut path: Vec<String> = vec![self.name.clone()];
        let mut inherited: Vec<&'a Flag> = Vec::new();
        let mut flag_values: HashMap<String, Vec<ParsedValue>> = HashMap::new();
        let mut positional_tokens: Vec<OsString> = Vec::new();
        let mut warnings: Vec<String> = Vec::new();
        let mut after_terminator = false;
        let mut args_len_at_dash: Option<usize> = None;
        let mut flag_order: HashMap<String, usize> = HashMap::new();
        let mut flag_order_counter = 0usize;
        let mut external_subcommand: Option<(String, Vec<OsString>)> = None;

        while let Some(token) = argv.next() {
            if current.disable_flag_parsing {
                positional_tokens.push(token);
                continue;
            }
            if after_terminator {
                if current.allow_external_subcommands
                    && positional_tokens.is_empty()
                    && let Some(name) = token.to_str()
                {
                    external_subcommand = Some((name.to_owned(), argv.collect()));
                    break;
                }
                positional_tokens.push(token);
                continue;
            }

            let Some(text) = token.to_str() else {
                positional_tokens.push(token);
                continue;
            };

            if text == "--" {
                args_len_at_dash.get_or_insert(positional_tokens.len());
                after_terminator = true;
            } else if let Some(long) = text.strip_prefix("--") {
                let (name, inline_value) = match long.split_once('=') {
                    Some((name, value)) => (name, Some(OsString::from(value))),
                    None => (long, None),
                };
                if name == "help"
                    && current.help_flag_enabled
                    && find_flag(current, &inherited, "help").is_none()
                {
                    return Ok(Parsed::Help { path });
                }
                if name == "version"
                    && current.version_flag_enabled
                    && current.version.is_some()
                    && find_flag(current, &inherited, "version").is_none()
                {
                    return Ok(version_request(&path));
                }
                let Some(flag) = find_flag(current, &inherited, name) else {
                    if positional_allows_hyphens(current, positional_tokens.len()) {
                        positional_tokens.push(OsString::from(text));
                        continue;
                    }
                    if current.allow_unknown_flags {
                        positional_tokens.push(OsString::from(text));
                        continue;
                    }
                    if current.ignore_unknown_flags {
                        continue;
                    }
                    return Err(flag_error(
                        self,
                        &path,
                        current,
                        attach_path(unknown_flag(name, current, &inherited), &path),
                    ));
                };
                let raw = if flag.parser.takes_value {
                    match inline_value {
                        Some(value) => value,
                        None if flag.require_equals => match &flag.default_missing_value {
                            Some(value) => value.clone(),
                            None => {
                                let message = format!(
                                    "the flag '--{}' requires a value in the form '--{}=<value>'",
                                    flag.name, flag.name
                                );
                                return Err(flag_error(
                                    self,
                                    &path,
                                    current,
                                    usage_at(&path, message),
                                ));
                            }
                        },
                        None => {
                            match &flag.default_missing_value {
                                Some(value) => value.clone(),
                                None => argv.next().ok_or_else(|| missing_value(flag)).map_err(
                                    |error| {
                                        flag_error(self, &path, current, attach_path(error, &path))
                                    },
                                )?,
                            }
                        }
                    }
                } else {
                    inline_value.unwrap_or_else(|| OsString::from("true"))
                };
                insert_flag_value(&mut flag_values, flag, raw, ValueSource::CommandLine)
                    .map_err(|error| flag_error(self, &path, current, attach_path(error, &path)))?;
                record_flag_order(&mut flag_order, &mut flag_order_counter, flag);
            } else if text.starts_with('-') && text.len() > 1 {
                if text == "-h"
                    && current.help_flag_enabled
                    && find_shorthand(current, &inherited, 'h').is_none()
                {
                    return Ok(Parsed::Help { path });
                }
                if text == "-V"
                    && current.version_flag_enabled
                    && current.version.is_some()
                    && find_shorthand(current, &inherited, 'V').is_none()
                {
                    return Ok(version_request(&path));
                }
                let first = text[1..].chars().next().expect("checked length");
                let negative = looks_like_negative_number(text)
                    && find_shorthand(current, &inherited, first).is_none();
                let resolvable = shorthands_resolvable(text, current, &inherited);
                if negative
                    || (!resolvable && positional_allows_hyphens(current, positional_tokens.len()))
                    || (current.allow_unknown_flags && !resolvable)
                {
                    positional_tokens.push(token);
                } else if current.ignore_unknown_flags && !resolvable {
                    continue;
                } else {
                    parse_shorthands(
                        text,
                        current,
                        &inherited,
                        &mut argv,
                        &mut flag_values,
                        &mut flag_order,
                        &mut flag_order_counter,
                    )
                    .map_err(|error| flag_error(self, &path, current, attach_path(error, &path)))?;
                }
            } else {
                if positional_tokens.is_empty()
                    && name_matches(current.case_insensitive, "help", text)
                    && current.help_command_enabled
                    && !current.subcommands.is_empty()
                    && !current
                        .subcommands
                        .iter()
                        .any(|command| subcommand_matches(current, command, "help"))
                {
                    let mut help_path = path.clone();
                    let mut node: &'a Command = current;
                    for next in argv.by_ref() {
                        let Some(next_text) = next.to_str() else {
                            return Err(usage_at(&path, "help target is not valid UTF-8"));
                        };
                        let Some(subcommand) = find_subcommand(node, next_text) else {
                            return Err(attach_path(unknown_command(next_text, node), &path));
                        };
                        help_path.push(subcommand.name.clone());
                        node = subcommand;
                    }
                    return Ok(Parsed::Help { path: help_path });
                }
                if positional_tokens.is_empty()
                    && path.len() == 1
                    && self.completion_command_enabled
                    && name_matches(self.case_insensitive, "completion", text)
                    && !current
                        .subcommands
                        .iter()
                        .any(|command| subcommand_matches(current, command, "completion"))
                {
                    let mut shell = None;
                    let mut no_descriptions = false;
                    for next in argv.by_ref() {
                        let Some(next_text) = next.to_str() else {
                            return Err(usage_at(&path, "completion shell is not valid UTF-8"));
                        };
                        if next_text == "--help" || next_text == "-h" {
                            return Ok(Parsed::CompletionHelp);
                        } else if next_text == "--no-descriptions" {
                            if !self.no_desc_flag_enabled {
                                return Err(usage_at(&path, "unknown flag '--no-descriptions'"));
                            }
                            no_descriptions = true;
                        } else if let Some(parsed) = crate::Shell::from_name(next_text) {
                            if shell.replace(parsed).is_some() {
                                return Err(usage_at(
                                    &path,
                                    format!("unexpected argument '{next_text}'"),
                                ));
                            }
                        } else if next_text.starts_with('-') {
                            return Err(usage_at(&path, format!("unknown flag '{next_text}'")));
                        } else {
                            return Err(usage_at(
                                &path,
                                format!("unsupported shell '{next_text}'"),
                            ));
                        }
                    }
                    let Some(shell) = shell else {
                        return Err(usage_at(
                            &path,
                            "the completion command requires a shell name (bash, zsh, fish, or powershell)",
                        ));
                    };
                    return Ok(Parsed::CompletionScript {
                        shell,
                        no_descriptions,
                    });
                }
                if positional_tokens.is_empty()
                    && let Some(subcommand) = find_subcommand(current, text)
                {
                    path.push(subcommand.name.clone());
                    if current.traverse_children {
                        inherited.extend(current.flags.iter());
                    }
                    inherited.extend(current.persistent_flags.iter());
                    current = subcommand;
                    continue;
                }
                if positional_tokens.is_empty() && current.prefix_matching {
                    let candidates: Vec<&'a Command> = current
                        .subcommands
                        .iter()
                        .filter(|command| {
                            !command.hidden
                                && command.deprecated.is_none()
                                && name_has_prefix(current.case_insensitive, &command.name, text)
                        })
                        .collect();
                    match candidates.as_slice() {
                        [single] => {
                            let single = *single;
                            path.push(single.name.clone());
                            if current.traverse_children {
                                inherited.extend(current.flags.iter());
                            }
                            inherited.extend(current.persistent_flags.iter());
                            current = single;
                            continue;
                        }
                        [] => {}
                        many => {
                            let names = many
                                .iter()
                                .map(|command| command.name.as_str())
                                .collect::<Vec<_>>()
                                .join(", ");
                            return Err(usage_at(
                                &path,
                                format!("ambiguous command '{text}' (could be {names})"),
                            ));
                        }
                    }
                }
                if positional_tokens.is_empty() && current.allow_external_subcommands {
                    external_subcommand = Some((text.to_owned(), argv.collect()));
                    break;
                }
                if positional_tokens.is_empty()
                    && !current.subcommands.is_empty()
                    && !current.is_runnable()
                {
                    return Err(attach_path(unknown_command(text, current), &path));
                }
                positional_tokens.push(token);
            }
        }

        let positionals = if external_subcommand.is_none() {
            parse_positionals(current, &positional_tokens, &path)?
        } else {
            HashMap::new()
        };

        let overridden = apply_flag_overrides(current, &inherited, &mut flag_values, &flag_order);
        let visible_flags: Vec<&Flag> = current
            .flags
            .iter()
            .chain(current.persistent_flags.iter())
            .chain(inherited.iter().copied())
            .collect();
        for flag in visible_flags {
            if overridden.contains(&flag.name) {
                continue;
            }
            if flag_values.contains_key(&flag.name) {
                if let Some(message) = &flag.deprecated
                    && flag_values[&flag.name]
                        .iter()
                        .any(|parsed| parsed.source == ValueSource::CommandLine)
                {
                    warnings.push(format!(
                        "warning: flag '--{}' is deprecated: {message}",
                        flag.name
                    ));
                }
                continue;
            }
            if let Some(env) = &flag.env
                && let Some(raw) = std::env::var_os(env)
            {
                insert_flag_value(&mut flag_values, flag, raw, ValueSource::Env)
                    .map_err(|error| flag_error(self, &path, current, attach_path(error, &path)))?;
                continue;
            }
            if flag.required {
                return Err(flag_error(
                    self,
                    &path,
                    current,
                    usage_at(
                        &path,
                        format!("the required flag '--{}' was not provided", flag.name),
                    ),
                ));
            }
            if let Some(default) = &flag.default_value {
                let parsed = (flag.parser.parse)(default).map_err(|message| {
                    flag_error(
                        self,
                        &path,
                        current,
                        usage_at(
                            &path,
                            format!("invalid default value for '--{}': {message}", flag.name),
                        ),
                    )
                })?;
                flag_values.insert(
                    flag.name.clone(),
                    vec![ParsedValue {
                        raw: default.clone(),
                        value: parsed,
                        source: ValueSource::Default,
                    }],
                );
            }
        }

        check_flag_constraints(current, &inherited, &flag_values)
            .map_err(|error| flag_error(self, &path, current, attach_path(error, &path)))?;

        if let Some(message) = &current.deprecated {
            warnings.push(format!(
                "warning: command '{}' is deprecated: {message}",
                current.name
            ));
        }

        let matches = Matches {
            flags: flag_values,
            positionals,
            args_len_at_dash,
            external_subcommand,
        };
        if !current.is_runnable() {
            return Ok(Parsed::Help { path });
        }
        Ok(Parsed::Run(Invocation::new(path, matches, warnings)))
    }
}

fn shorthands_resolvable(text: &str, current: &Command, inherited: &[&Flag]) -> bool {
    for short in text[1..].chars() {
        let Some(flag) = find_shorthand(current, inherited, short) else {
            return false;
        };
        if flag.parser.takes_value {
            return true;
        }
    }
    true
}

fn parse_positionals(
    current: &Command,
    positional_tokens: &[OsString],
    path: &[String],
) -> std::result::Result<HashMap<String, Vec<OsString>>, Error> {
    let strict = current.args_validator.is_none();
    if let Some(validator) = &current.args_validator {
        validator(positional_tokens).map_err(|message| usage_at(path, message))?;
    }

    let mut rest: &[OsString] = positional_tokens;
    let mut positionals: HashMap<String, Vec<OsString>> = HashMap::new();
    for positional in &current.positionals {
        let max = positional.max.unwrap_or(rest.len());
        let take = rest.len().min(max);
        let (taken, remaining) = rest.split_at(take);
        rest = remaining;
        if strict && taken.len() < positional.min {
            return Err(usage_at(
                path,
                format!(
                    "the required argument '<{}>' was not provided",
                    positional.name
                ),
            ));
        }
        positionals.insert(positional.name.clone(), taken.to_vec());
    }
    if strict {
        if let Some(extra) = rest.first() {
            return Err(usage_at(
                path,
                format!("unexpected argument '{}'", extra.to_string_lossy()),
            ));
        }
        for positional in &current.positionals {
            if positional.possible_values.is_empty() {
                continue;
            }
            for value in positionals.get(&positional.name).into_iter().flatten() {
                let text = value.to_string_lossy();
                if !positional
                    .possible_values
                    .iter()
                    .any(|allowed| allowed == text.as_ref())
                {
                    return Err(usage_at(
                        path,
                        format!(
                            "invalid value '{}' for '<{}>', expected one of: {}",
                            text,
                            positional.name,
                            positional.possible_values.join(", ")
                        ),
                    ));
                }
            }
        }
    }

    Ok(positionals)
}

fn version_request(path: &[String]) -> Parsed {
    if path.len() == 1 {
        Parsed::Version
    } else {
        Parsed::VersionForPath {
            path: path.to_vec(),
        }
    }
}

fn check_flag_constraints(
    current: &Command,
    inherited: &[&Flag],
    values: &HashMap<String, Vec<ParsedValue>>,
) -> std::result::Result<(), Error> {
    for group in &current.required_together {
        let provided = provided_count(values, group, current, inherited);
        if provided > 0 && provided < group.len() {
            return Err(usage(format!(
                "the flags {} must be used together",
                format_flag_names(group)
            )));
        }
    }

    for group in &current.one_required {
        if provided_count(values, group, current, inherited) == 0 {
            return Err(usage(format!(
                "one of the flags {} is required",
                format_flag_names(group)
            )));
        }
    }

    for group in &current.mutually_exclusive {
        if provided_count(values, group, current, inherited) > 1 {
            return Err(usage(format!(
                "the flags {} cannot be used together",
                format_flag_names(group)
            )));
        }
    }

    Ok(())
}

fn provided_count(
    values: &HashMap<String, Vec<ParsedValue>>,
    group: &[String],
    current: &Command,
    inherited: &[&Flag],
) -> usize {
    group
        .iter()
        .filter(|name| {
            let canonical = current
                .flags
                .iter()
                .chain(current.persistent_flags.iter())
                .chain(inherited.iter().copied())
                .find(|flag| flag.matches_long_name(name.as_str(), current.normalize_flag_names))
                .map_or_else(|| name.as_str(), |flag| flag.name.as_str());
            values.get(canonical).is_some_and(|parsed| {
                parsed.iter().any(|value| {
                    matches!(value.source, ValueSource::CommandLine | ValueSource::Env)
                })
            })
        })
        .count()
}

fn format_flag_names(names: &[String]) -> String {
    names
        .iter()
        .map(|name| format!("'--{name}'"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn find_subcommand<'a>(current: &'a Command, name: &str) -> Option<&'a Command> {
    current
        .subcommands
        .iter()
        .find(|command| subcommand_matches(current, command, name))
}

fn unknown_command(text: &str, current: &Command) -> Error {
    let mut message = format!("unknown command '{text}'");
    let mut candidates = Vec::new();
    for subcommand in &current.subcommands {
        if subcommand.hidden || subcommand.deprecated.is_some() {
            continue;
        }
        candidates.push((subcommand.name.clone(), subcommand.name.clone()));
        for alias in &subcommand.aliases {
            candidates.push((alias.clone(), subcommand.name.clone()));
        }
        for spelling in &subcommand.suggest_for {
            candidates.push((spelling.clone(), subcommand.name.clone()));
        }
    }
    if let Some(suggestion) = crate::suggest::best(
        text,
        &candidates,
        current.suggestions,
        current.suggestions_min_distance,
    ) {
        message.push_str(&format!("\ntip: did you mean '{suggestion}'?"));
    }
    usage(message)
}

fn unknown_flag(name: &str, current: &Command, inherited: &[&Flag]) -> Error {
    let mut message = format!("unknown flag '--{name}'");
    let mut candidates: Vec<(String, String)> = Vec::new();
    for flag in current
        .flags
        .iter()
        .chain(current.persistent_flags.iter())
        .chain(inherited.iter().copied())
        .filter(|flag| flag.deprecated.is_none())
    {
        candidates.push((flag.name.clone(), format!("--{}", flag.name)));
        for alias in &flag.aliases {
            candidates.push((alias.clone(), format!("--{alias}")));
        }
    }
    if let Some(suggestion) = crate::suggest::best(
        name,
        &candidates,
        current.suggestions,
        current.suggestions_min_distance,
    ) {
        message.push_str(&format!("\ntip: did you mean '{suggestion}'?"));
    }
    usage(message)
}

fn find_flag<'a>(current: &'a Command, inherited: &[&'a Flag], name: &str) -> Option<&'a Flag> {
    current
        .flags
        .iter()
        .chain(current.persistent_flags.iter())
        .chain(inherited.iter().copied())
        .find(|flag| flag.matches_long_name(name, current.normalize_flag_names))
}

fn find_shorthand<'a>(
    current: &'a Command,
    inherited: &[&'a Flag],
    short: char,
) -> Option<&'a Flag> {
    current
        .flags
        .iter()
        .chain(current.persistent_flags.iter())
        .chain(inherited.iter().copied())
        .find(|flag| flag.short == Some(short))
}

fn parse_shorthands<'a, I>(
    text: &str,
    current: &'a Command,
    inherited: &[&'a Flag],
    argv: &mut I,
    values: &mut HashMap<String, Vec<ParsedValue>>,
    order: &mut HashMap<String, usize>,
    order_counter: &mut usize,
) -> std::result::Result<(), Error>
where
    I: Iterator<Item = OsString>,
{
    let body = &text[1..];
    for (index, short) in body.char_indices() {
        let flag = find_shorthand(current, inherited, short)
            .ok_or_else(|| usage(format!("unknown shorthand flag '-{short}'")))?;
        if flag.parser.takes_value {
            let rest = &body[index + short.len_utf8()..];
            let raw = if let Some(value) = rest.strip_prefix('=') {
                OsString::from(value)
            } else if flag.require_equals {
                if rest.is_empty()
                    && let Some(value) = &flag.default_missing_value
                {
                    value.clone()
                } else {
                    return Err(usage(format!(
                        "the flag '-{short}' requires a value in the form '-{short}=<value>'"
                    )));
                }
            } else if !rest.is_empty() {
                OsString::from(rest)
            } else if let Some(value) = &flag.default_missing_value {
                value.clone()
            } else {
                argv.next().ok_or_else(|| missing_value(flag))?
            };
            insert_flag_value(values, flag, raw, ValueSource::CommandLine)?;
            record_flag_order(order, order_counter, flag);
            return Ok(());
        }
        insert_flag_value(
            values,
            flag,
            OsString::from("true"),
            ValueSource::CommandLine,
        )?;
        record_flag_order(order, order_counter, flag);
    }
    Ok(())
}

fn record_flag_order(order: &mut HashMap<String, usize>, counter: &mut usize, flag: &Flag) {
    *counter += 1;
    order.insert(flag.name.clone(), *counter);
}

fn apply_flag_overrides(
    current: &Command,
    inherited: &[&Flag],
    values: &mut HashMap<String, Vec<ParsedValue>>,
    order: &HashMap<String, usize>,
) -> HashSet<String> {
    let mut overridden = HashSet::new();
    let flags: Vec<&Flag> = current
        .flags
        .iter()
        .chain(current.persistent_flags.iter())
        .chain(inherited.iter().copied())
        .collect();
    let mut adjacency: HashMap<&str, Vec<&str>> = HashMap::new();
    for flag in &flags {
        adjacency.entry(flag.name.as_str()).or_default();
        for target in &flag.overrides {
            if let Some(target_flag) = find_flag(current, inherited, target) {
                adjacency
                    .entry(flag.name.as_str())
                    .or_default()
                    .push(target_flag.name.as_str());
                adjacency
                    .entry(target_flag.name.as_str())
                    .or_default()
                    .push(flag.name.as_str());
            }
        }
    }

    let names: Vec<&str> = adjacency.keys().copied().collect();
    let mut visited: HashSet<&str> = HashSet::new();
    for name in names {
        if !visited.insert(name) {
            continue;
        }
        let mut component = Vec::new();
        let mut stack = vec![name];
        while let Some(node) = stack.pop() {
            component.push(node);
            if let Some(neighbors) = adjacency.get(node) {
                for neighbor in neighbors {
                    if visited.insert(neighbor) {
                        stack.push(neighbor);
                    }
                }
            }
        }

        let winner = component
            .iter()
            .filter_map(|node| order.get(*node).map(|position| (*node, *position)))
            .max_by_key(|(_, position)| *position)
            .map(|(node, _)| node);
        let Some(winner) = winner else {
            continue;
        };
        for member in component {
            if member != winner {
                values.remove(member);
                overridden.insert(member.to_owned());
            }
        }
    }

    overridden
}

fn insert_flag_value(
    values: &mut HashMap<String, Vec<ParsedValue>>,
    flag: &Flag,
    raw: OsString,
    source: ValueSource,
) -> std::result::Result<(), Error> {
    let parts: Vec<OsString> = match (flag.value_delimiter, raw.to_str()) {
        (Some(delimiter), Some(text)) => text.split(delimiter).map(OsString::from).collect(),
        _ => vec![raw],
    };
    for part in parts {
        insert_one_flag_value(values, flag, part, source)?;
    }
    Ok(())
}

fn insert_one_flag_value(
    values: &mut HashMap<String, Vec<ParsedValue>>,
    flag: &Flag,
    raw: OsString,
    source: ValueSource,
) -> std::result::Result<(), Error> {
    if !flag.possible_values.is_empty() {
        let text = raw.to_string_lossy();
        if !flag
            .possible_values
            .iter()
            .any(|allowed| allowed == text.as_ref())
        {
            return Err(usage(format!(
                "invalid value '{}' for '--{}', expected one of: {}",
                text,
                flag.name,
                flag.possible_values.join(", ")
            )));
        }
    }
    let parsed = (flag.parser.parse)(&raw).map_err(|message| {
        usage(format!(
            "invalid value '{}' for '--{}': {message}",
            raw.to_string_lossy(),
            flag.name
        ))
    })?;
    values
        .entry(flag.name.clone())
        .or_default()
        .push(ParsedValue {
            raw,
            value: parsed,
            source,
        });
    Ok(())
}

fn positional_allows_hyphens(current: &Command, count: usize) -> bool {
    current
        .positionals
        .get(count)
        .or_else(|| current.positionals.last().filter(|arg| arg.max.is_none()))
        .is_some_and(|arg| arg.allow_hyphen_values)
}

fn flag_error(root: &Command, path: &[String], command: &Command, error: Error) -> Error {
    let handler = command.flag_error_handler.as_ref().or_else(|| {
        root.command_path(path).and_then(|commands| {
            commands
                .iter()
                .rev()
                .skip(1)
                .find_map(|ancestor| ancestor.flag_error_handler.as_ref())
        })
    });
    match handler {
        Some(handler) => handler(command, error),
        None => error,
    }
}

fn missing_value(flag: &Flag) -> Error {
    usage(format!("the flag '--{}' requires a value", flag.name))
}

fn looks_like_negative_number(text: &str) -> bool {
    text.strip_prefix('-').is_some_and(|rest| {
        rest.chars().any(|c| c.is_ascii_digit())
            && rest.chars().all(|c| c.is_ascii_digit() || c == '.')
    })
}

fn usage(message: impl Into<String>) -> Error {
    Error::Usage(UsageError::new(message))
}

fn usage_at(path: &[String], message: impl Into<String>) -> Error {
    Error::Usage(UsageError::new(message).with_path(path))
}

fn attach_path(error: Error, path: &[String]) -> Error {
    match error {
        Error::Usage(usage) => Error::Usage(usage.with_path(path)),
        other => other,
    }
}
