use std::collections::{HashMap, HashSet};
use std::ffi::{OsStr, OsString};
use std::io::{self, Write};

use crate::command::{name_has_prefix, name_matches, subcommand_matches};
use crate::{Command, Flag};

/// A completion candidate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Candidate {
    value: String,
    description: Option<String>,
}

impl Candidate {
    /// Creates a candidate with no description.
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            description: None,
        }
    }

    /// Creates a candidate with a description.
    pub fn with_description(value: impl Into<String>, description: impl Into<String>) -> Self {
        Self {
            value: value.into(),
            description: Some(description.into()),
        }
    }

    /// Returns the completion value.
    pub fn value(&self) -> &str {
        &self.value
    }

    /// Returns the optional description.
    pub fn description(&self) -> Option<&str> {
        self.description.as_deref()
    }
}

/// How the shell should treat the completion candidates.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Directive {
    /// Allow the shell's default completion, usually file completion.
    Default,
    /// Do not fall back to file completion.
    NoFileComp,
    /// Do not append a space after a completion.
    NoSpace,
    /// Keep the candidate order.
    KeepOrder,
    /// Treat completion as failed with a message.
    Error(String),
}

impl Directive {
    fn as_protocol(&self) -> String {
        match self {
            Self::Default => ":default".to_owned(),
            Self::NoFileComp => ":nofilecomp".to_owned(),
            Self::NoSpace => ":nospace".to_owned(),
            Self::KeepOrder => ":keeporder".to_owned(),
            Self::Error(message) => format!(":error {message}"),
        }
    }
}

/// The result of a completion request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompletionResult {
    candidates: Vec<Candidate>,
    directive: Directive,
    active_help: Vec<String>,
}

impl CompletionResult {
    /// Builds a completion result.
    pub fn new(candidates: Vec<Candidate>, directive: Directive) -> Self {
        Self {
            candidates,
            directive,
            active_help: Vec::new(),
        }
    }

    /// Adds an active help message for the shell to display.
    pub fn with_active_help(mut self, message: impl Into<String>) -> Self {
        self.active_help.push(message.into());
        self
    }

    /// Returns the active help messages.
    pub fn active_help(&self) -> &[String] {
        &self.active_help
    }

    /// Removes descriptions from all candidates.
    pub fn without_descriptions(mut self) -> Self {
        for candidate in &mut self.candidates {
            candidate.description = None;
        }
        self
    }

    /// Returns the completion candidates.
    pub fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    /// Returns the directive for the shell.
    pub fn directive(&self) -> &Directive {
        &self.directive
    }

    /// Renders the protocol representation to `writer`.
    pub fn render_to(&self, writer: &mut dyn Write) -> io::Result<()> {
        for candidate in &self.candidates {
            match &candidate.description {
                Some(description) if !description.is_empty() => {
                    writeln!(writer, "{}\t{}", candidate.value, description)?;
                }
                _ => writeln!(writer, "{}", candidate.value)?,
            }
        }
        for message in &self.active_help {
            writeln!(writer, ":activehelp {message}")?;
        }
        writeln!(writer, "{}", self.directive.as_protocol())?;
        Ok(())
    }
}

impl From<Vec<Candidate>> for CompletionResult {
    fn from(candidates: Vec<Candidate>) -> Self {
        Self::new(candidates, Directive::Default)
    }
}

/// The context passed to dynamic completion callbacks.
pub struct CompletionCtx<'a> {
    pub(crate) command_path: &'a [String],
    pub(crate) partial: &'a str,
    pub(crate) prior_args: &'a [OsString],
    pub(crate) values: &'a HashMap<String, Vec<OsString>>,
    pub(crate) present: &'a HashSet<String>,
}

impl CompletionCtx<'_> {
    /// Returns the command path from the root command to the target command.
    pub fn command_path(&self) -> &[String] {
        self.command_path
    }

    /// Returns the partial token being completed.
    pub fn partial(&self) -> &str {
        self.partial
    }

    /// Returns the command-line tokens before the partial token.
    pub fn prior_args(&self) -> &[OsString] {
        self.prior_args
    }

    /// Returns the last value recorded for a flag before the partial token.
    ///
    /// This is a best-effort view: completion runs before full parsing, so
    /// defaults and validation are not applied.
    pub fn flag_value(&self, flag: &str) -> Option<&OsStr> {
        self.values
            .get(flag)
            .and_then(|values| values.last())
            .map(OsString::as_os_str)
    }

    /// Returns every value recorded for a flag before the partial token.
    ///
    /// This is a best-effort view: completion runs before full parsing, so
    /// defaults and validation are not applied.
    pub fn flag_values(&self, flag: &str) -> &[OsString] {
        self.values.get(flag).map(Vec::as_slice).unwrap_or_default()
    }

    /// Returns whether a flag appeared before the partial token.
    pub fn flag_present(&self, flag: &str) -> bool {
        self.present.contains(flag)
    }
}

pub(crate) type CompleteFn = Box<dyn for<'a, 'b> Fn(&'b CompletionCtx<'a>) -> CompletionResult>;

/// A supported completion shell.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shell {
    /// Bash.
    Bash,
    /// Zsh.
    Zsh,
    /// Fish.
    Fish,
    /// PowerShell.
    PowerShell,
}

impl Shell {
    /// Parses a shell name, case-insensitively.
    pub fn from_name(name: &str) -> Option<Self> {
        match name.to_ascii_lowercase().as_str() {
            "bash" => Some(Self::Bash),
            "zsh" => Some(Self::Zsh),
            "fish" => Some(Self::Fish),
            "powershell" => Some(Self::PowerShell),
            _ => None,
        }
    }

    /// Returns the canonical shell name.
    pub fn name(self) -> &'static str {
        match self {
            Self::Bash => "bash",
            Self::Zsh => "zsh",
            Self::Fish => "fish",
            Self::PowerShell => "powershell",
        }
    }
}

impl Command {
    /// Renders help for the built-in `completion` subcommand to `writer`.
    pub fn render_completion_help_to(&self, writer: &mut dyn Write) -> io::Result<()> {
        let bin = self.bin_name.as_deref().unwrap_or(&self.name);
        let no_descriptions = if self.no_desc_flag_enabled {
            " [--no-descriptions]"
        } else {
            ""
        };
        writeln!(writer, "Generate shell completion scripts.")?;
        writeln!(writer)?;
        writeln!(writer, "Usage:")?;
        writeln!(writer, "  {bin} completion <shell>{no_descriptions}")?;
        writeln!(writer)?;
        writeln!(writer, "Shells:")?;
        for shell in [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::PowerShell] {
            writeln!(writer, "  {}", shell.name())?;
        }
        Ok(())
    }

    /// Renders a completion script for `shell` to `writer`.
    pub fn render_completion_script_to(
        &self,
        shell: Shell,
        no_descriptions: bool,
        writer: &mut dyn Write,
    ) -> io::Result<()> {
        let bin = self.bin_name.as_deref().unwrap_or(&self.name);
        let script = match shell {
            Shell::Bash => bash_script(bin, no_descriptions),
            Shell::Zsh => zsh_script(bin, no_descriptions),
            Shell::Fish => fish_script(bin, no_descriptions),
            Shell::PowerShell => powershell_script(bin, no_descriptions),
        };
        writer.write_all(script.as_bytes())
    }
}

const BASH_SCRIPT: &str = r#"_ZORA_FUNC_() {
    local cur="${COMP_WORDS[COMP_CWORD]}"
    local -a args
    args=("${COMP_WORDS[@]:1:COMP_CWORD-1}" "$cur")
    local out line
    local -a candidates
    out=$(command "_ZORA_BIN_" _ZORA_COMPLETE_ "${args[@]}" 2>/dev/null)
    while IFS= read -r line; do
        case "$line" in
            ':nospace') compopt -o nospace ;;
            ':keeporder') compopt -o nosort ;;
            ':nofilecomp') compopt +o default ;;
            ':default') compopt -o default ;;
            ':error '*) printf '%s\n' "${line#:error }" >&2 ;;
            ':activehelp '*) printf '%s\n' "${line#:activehelp }" >&2 ;;
            :*) ;;
            *) candidates+=("${line%%$'\t'*}") ;;
        esac
    done <<< "$out"
    COMPREPLY=($(compgen -W "${candidates[*]}" -- "$cur"))
}
complete -F _ZORA_FUNC_ _ZORA_BIN_
"#;

const ZSH_SCRIPT: &str = r#"_ZORA_FUNC_() {
    local -a args values descriptions
    local out line value
    local nospace=0 keeporder=0
    args=("${words[@]:1:CURRENT-2}" "${words[CURRENT]}")
    out=$("_ZORA_BIN_" _ZORA_COMPLETE_ "${args[@]}" 2>/dev/null)
    while IFS= read -r line; do
        case "$line" in
            ':nospace') nospace=1 ;;
            ':keeporder') keeporder=1 ;;
            ':error '*) print -u2 -- "${line#:error }" ;;
            ':activehelp '*) _message -r "${line#:activehelp }" ;;
            :*) ;;
            *)
                value="${line%%$'\t'*}"
                values+=("$value")
                if [[ "$line" == *$'\t'* ]]; then
                    descriptions+=("${line#*$'\t'}")
                else
                    descriptions+=("")
                fi
                ;;
        esac
    done <<< "$out"
    local -a compadd_args
    (( nospace )) && compadd_args+=(-S '')
    (( keeporder )) && compadd_args+=(-V _zora_values)
    compadd "${compadd_args[@]}" -d descriptions -- "${values[@]}"
}
compdef _ZORA_FUNC_ _ZORA_BIN_
"#;

const FISH_SCRIPT: &str = r#"function _ZORA_FUNC_
    set -l tokens (commandline -opc)
    set -l current (commandline -ct)
    set -l args $tokens[2..-1] $current
    for line in ("_ZORA_BIN_" _ZORA_COMPLETE_ $args 2>/dev/null)
        if string match -q ':error *' -- $line
            echo (string replace -r '^:error ' '' -- $line) >&2
            continue
        end
        if string match -q ':activehelp *' -- $line
            echo (string replace -r '^:activehelp ' '' -- $line) >&2
            continue
        end
        if string match -q ':*' -- $line
            continue
        end
        printf '%s\n' $line
    end
end
complete -c _ZORA_BIN_ -f -a '(_ZORA_FUNC_)'
"#;

const POWERSHELL_SCRIPT: &str = r#"Register-ArgumentCompleter -Native -CommandName '_ZORA_BIN_' -ScriptBlock {
    param($wordToComplete, $commandAst, $cursorPosition)
    $elements = $commandAst.CommandElements | Select-Object -Skip 1 | ForEach-Object { $_.ToString() }
    $out = & '_ZORA_BIN_' _ZORA_COMPLETE_ @elements $wordToComplete 2>$null
    foreach ($line in $out) {
        if ($line.StartsWith(':error ')) {
            Write-Error ($line.Substring(7))
            continue
        }
        if ($line.StartsWith(':activehelp ')) {
            Write-Host ($line.Substring(12))
            continue
        }
        if ($line.StartsWith(':')) { continue }
        $parts = $line -split "`t", 2
        $description = _ZORA_DESC_
        [System.Management.Automation.CompletionResult]::new($parts[0], $parts[0], 'ParameterValue', $description)
    }
}
"#;

fn bash_script(bin: &str, no_descriptions: bool) -> String {
    let function = completion_function(bin);
    BASH_SCRIPT
        .replace("_ZORA_FUNC_", &function)
        .replace("_ZORA_COMPLETE_", completion_command(no_descriptions))
        .replace("_ZORA_BIN_", bin)
}

fn zsh_script(bin: &str, no_descriptions: bool) -> String {
    let function = completion_function(bin);
    ZSH_SCRIPT
        .replace("_ZORA_FUNC_", &function)
        .replace("_ZORA_COMPLETE_", completion_command(no_descriptions))
        .replace("_ZORA_BIN_", bin)
}

fn fish_script(bin: &str, no_descriptions: bool) -> String {
    let function = completion_function(bin);
    FISH_SCRIPT
        .replace("_ZORA_FUNC_", &function)
        .replace("_ZORA_COMPLETE_", completion_command(no_descriptions))
        .replace("_ZORA_BIN_", bin)
}

fn powershell_script(bin: &str, no_descriptions: bool) -> String {
    let description = if no_descriptions {
        "''"
    } else {
        "$(if ($parts.Length -gt 1) { $parts[1] } else { '' })"
    };
    POWERSHELL_SCRIPT
        .replace("_ZORA_DESC_", description)
        .replace("_ZORA_COMPLETE_", completion_command(no_descriptions))
        .replace("_ZORA_BIN_", bin)
}

fn completion_command(no_descriptions: bool) -> &'static str {
    if no_descriptions {
        "__completeNoDesc"
    } else {
        "__complete"
    }
}

fn completion_function(bin: &str) -> String {
    let sanitized: String = bin
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() {
                character
            } else {
                '_'
            }
        })
        .collect();
    format!("_zora_{sanitized}_complete")
}

impl Command {
    /// Produces completion candidates for the given command-line tokens.
    ///
    /// The tokens exclude the program name and the internal `__complete`
    /// marker. The last token is treated as the possibly empty partial token
    /// being completed.
    pub fn complete_from<'a, I>(&'a self, args: I) -> CompletionResult
    where
        I: IntoIterator<Item = OsString>,
    {
        let mut tokens: Vec<OsString> = args.into_iter().collect();
        let partial = tokens.pop().unwrap_or_default();
        let partial = partial.to_string_lossy().into_owned();

        let mut current: &'a Command = self;
        let mut inherited: Vec<&'a Flag> = Vec::new();
        let mut path: Vec<String> = vec![self.name.clone()];
        let mut positional_count = 0usize;
        let mut after_terminator = false;
        let mut pending_flag: Option<&'a Flag> = None;
        let mut values: HashMap<String, Vec<OsString>> = HashMap::new();
        let mut present: HashSet<String> = HashSet::new();
        let mut builtin_completion = false;
        let mut builtin_completion_shell_seen = false;
        let mut builtin_help = false;

        for token in &tokens {
            if let Some(flag) = pending_flag.take() {
                values
                    .entry(flag.name.clone())
                    .or_default()
                    .push(token.clone());
                continue;
            }
            if current.disable_flag_parsing {
                positional_count += 1;
                continue;
            }
            if after_terminator {
                positional_count += 1;
                continue;
            }
            let Some(text) = token.to_str() else {
                positional_count += 1;
                continue;
            };

            if text == "--" {
                after_terminator = true;
                continue;
            }

            if let Some(long) = text.strip_prefix("--") {
                let (name, inline) = match long.split_once('=') {
                    Some((name, value)) => (name, Some(value)),
                    None => (long, None),
                };
                if let Some(flag) = all_flags(current, &inherited)
                    .into_iter()
                    .find(|flag| flag.matches_long_name(name, current.normalize_flag_names))
                {
                    present.insert(flag.name.clone());
                    if flag.parser.takes_value {
                        match inline {
                            Some(value) => values
                                .entry(flag.name.clone())
                                .or_default()
                                .push(OsString::from(value)),
                            None if flag.require_equals => {
                                if let Some(value) = &flag.default_missing_value {
                                    values
                                        .entry(flag.name.clone())
                                        .or_default()
                                        .push(value.clone());
                                }
                            }
                            None => match &flag.default_missing_value {
                                Some(value) => values
                                    .entry(flag.name.clone())
                                    .or_default()
                                    .push(value.clone()),
                                None => pending_flag = Some(flag),
                            },
                        }
                    }
                }
                continue;
            }

            if text.starts_with('-') && text.len() > 1 {
                let body = &text[1..];
                for (index, short) in body.char_indices() {
                    let Some(flag) = all_flags(current, &inherited)
                        .into_iter()
                        .find(|flag| flag.short == Some(short))
                    else {
                        continue;
                    };
                    present.insert(flag.name.clone());
                    if flag.parser.takes_value {
                        let rest = &body[index + short.len_utf8()..];
                        if rest.is_empty() {
                            match &flag.default_missing_value {
                                Some(value) => values
                                    .entry(flag.name.clone())
                                    .or_default()
                                    .push(value.clone()),
                                None if flag.require_equals => {}
                                None => pending_flag = Some(flag),
                            }
                        } else {
                            let value = rest.strip_prefix('=').unwrap_or(rest);
                            values
                                .entry(flag.name.clone())
                                .or_default()
                                .push(OsString::from(value));
                        }
                        break;
                    }
                }
                continue;
            }

            if positional_count == 0 && !builtin_completion && !builtin_help {
                if name_matches(current.case_insensitive, "completion", text)
                    && completion_builtin_available(current)
                {
                    builtin_completion = true;
                    continue;
                }
                if name_matches(current.case_insensitive, "help", text)
                    && help_builtin_available(current)
                {
                    builtin_help = true;
                    continue;
                }
                if let Some(subcommand) = find_subcommand(current, text) {
                    if current.traverse_children {
                        inherited.extend(current.flags.iter());
                    }
                    inherited.extend(current.persistent_flags.iter());
                    path.push(subcommand.name.clone());
                    current = subcommand;
                    continue;
                }
            }

            if builtin_completion {
                if !text.starts_with('-') && Shell::from_name(text).is_some() {
                    builtin_completion_shell_seen = true;
                }
                continue;
            }

            if builtin_help {
                if let Some(subcommand) = find_subcommand(current, text) {
                    path.push(subcommand.name.clone());
                    current = subcommand;
                }
                continue;
            }

            positional_count += 1;
        }

        let context = CompletionCtx {
            command_path: &path,
            partial: &partial,
            prior_args: &tokens,
            values: &values,
            present: &present,
        };

        if builtin_completion {
            return complete_builtin_completion(
                &partial,
                after_terminator,
                builtin_completion_shell_seen,
                self.no_desc_flag_enabled,
            );
        }

        if builtin_help {
            return complete_help_targets(current, &partial);
        }

        let complete_value = |flag: &Flag, value_partial: &str| -> CompletionResult {
            let value_context = CompletionCtx {
                command_path: &path,
                partial: value_partial,
                prior_args: &tokens,
                values: &values,
                present: &present,
            };
            match &flag.complete_values {
                Some(complete) => complete(&value_context),
                None => {
                    let candidates = flag
                        .possible_values
                        .iter()
                        .filter(|value| value.starts_with(value_partial))
                        .map(|value| Candidate::new(value.clone()))
                        .collect();
                    CompletionResult::new(candidates, Directive::Default)
                }
            }
        };

        if let Some(flag) = pending_flag {
            return complete_value(flag, &partial);
        }

        if !after_terminator
            && !current.disable_flag_parsing
            && let Some((name, value_partial)) = partial
                .strip_prefix("--")
                .and_then(|rest| rest.split_once('='))
            && let Some(flag) = all_flags(current, &inherited)
                .into_iter()
                .find(|flag| flag.matches_long_name(name, current.normalize_flag_names))
            && flag.parser.takes_value
        {
            return complete_value(flag, value_partial);
        }

        if !after_terminator
            && !current.disable_flag_parsing
            && let Some(body) = partial.strip_prefix('-')
            && !body.starts_with('-')
            && let Some((flag, value_partial)) = short_inline_value(body, current, &inherited)
        {
            return complete_value(flag, value_partial);
        }

        if !after_terminator && !current.disable_flag_parsing && partial.starts_with("--") {
            let mut candidates = Vec::new();
            for flag in all_flags(current, &inherited) {
                if flag.deprecated.is_some() || flag.hidden {
                    continue;
                }
                let description = flag.help.clone().unwrap_or_default();
                let canonical = format!("--{}", flag.name);
                if flag_prefix_matches(current.normalize_flag_names, &canonical, &partial) {
                    candidates.push(Candidate::with_description(canonical, description.clone()));
                }
                for alias in &flag.aliases {
                    let value = format!("--{alias}");
                    if flag_prefix_matches(current.normalize_flag_names, &value, &partial) {
                        candidates.push(Candidate::with_description(value, description.clone()));
                    }
                }
            }
            return CompletionResult::new(candidates, Directive::Default);
        }

        if !after_terminator
            && !current.disable_flag_parsing
            && partial.starts_with('-')
            && !partial.starts_with("--")
        {
            let mut candidates = Vec::new();
            for flag in all_flags(current, &inherited) {
                if flag.deprecated.is_some() || flag.hidden {
                    continue;
                }
                if let Some(short) = flag.short {
                    let value = format!("-{short}");
                    if value.starts_with(&partial) {
                        candidates.push(Candidate::with_description(
                            value,
                            flag.help.clone().unwrap_or_default(),
                        ));
                    }
                }
            }
            return CompletionResult::new(candidates, Directive::Default);
        }

        if positional_count == 0 {
            if let Some(complete) = &current.complete_children {
                return complete(&context);
            }
            if !current.subcommands.is_empty() {
                let mut candidates: Vec<Candidate> = current
                    .subcommands
                    .iter()
                    .filter(|command| !command.hidden && command.deprecated.is_none())
                    .map(|command| {
                        Candidate::with_description(
                            command.name.clone(),
                            command.about.clone().unwrap_or_default(),
                        )
                    })
                    .filter(|candidate| {
                        name_has_prefix(current.case_insensitive, candidate.value(), &partial)
                    })
                    .collect();

                if help_builtin_available(current) {
                    let candidate = Candidate::with_description("help", "Print this help message");
                    if name_has_prefix(current.case_insensitive, candidate.value(), &partial) {
                        candidates.push(candidate);
                    }
                }
                if completion_builtin_available(current) && !current.completion_command_hidden {
                    let candidate = Candidate::with_description(
                        "completion",
                        "Generate shell completion scripts",
                    );
                    if name_has_prefix(current.case_insensitive, candidate.value(), &partial) {
                        candidates.push(candidate);
                    }
                }
                if current.sort_commands {
                    candidates.sort_by(|left, right| left.value().cmp(right.value()));
                }

                return CompletionResult::new(candidates, Directive::Default);
            }
        }

        let positional = current
            .positionals
            .get(positional_count)
            .or_else(|| current.positionals.last().filter(|arg| arg.max.is_none()));
        if let Some(complete) =
            positional.and_then(|positional| positional.complete_values.as_ref())
        {
            return complete(&context);
        }
        let candidates = positional
            .map(|positional| {
                positional
                    .possible_values
                    .iter()
                    .filter(|value| value.starts_with(&partial))
                    .map(|value| Candidate::new(value.clone()))
                    .collect()
            })
            .unwrap_or_default();
        CompletionResult::new(candidates, Directive::Default)
    }
}

fn flag_prefix_matches(normalize: bool, candidate: &str, partial: &str) -> bool {
    if normalize {
        candidate
            .replace('_', "-")
            .starts_with(&partial.replace('_', "-"))
    } else {
        candidate.starts_with(partial)
    }
}

fn all_flags<'a>(current: &'a Command, inherited: &[&'a Flag]) -> Vec<&'a Flag> {
    current
        .flags
        .iter()
        .chain(current.persistent_flags.iter())
        .chain(inherited.iter().copied())
        .collect()
}

fn find_subcommand<'a>(current: &'a Command, name: &str) -> Option<&'a Command> {
    current
        .subcommands
        .iter()
        .find(|command| subcommand_matches(current, command, name))
}

fn has_command_named(command: &Command, name: &str) -> bool {
    command
        .subcommands
        .iter()
        .any(|subcommand| subcommand_matches(command, subcommand, name))
}

fn help_builtin_available(command: &Command) -> bool {
    command.help_command_enabled
        && !command.subcommands.is_empty()
        && !has_command_named(command, "help")
}

fn completion_builtin_available(command: &Command) -> bool {
    command.completion_command_enabled && !has_command_named(command, "completion")
}

fn complete_builtin_completion(
    partial: &str,
    after_terminator: bool,
    shell_seen: bool,
    no_desc_flag_enabled: bool,
) -> CompletionResult {
    if after_terminator {
        return CompletionResult::new(Vec::new(), crate::Directive::Default);
    }

    if partial.starts_with("--") {
        let mut flags = vec!["--help"];
        if no_desc_flag_enabled {
            flags.push("--no-descriptions");
        }
        let candidates = flags
            .into_iter()
            .filter(|value| value.starts_with(partial))
            .map(Candidate::new)
            .collect();
        return CompletionResult::new(candidates, crate::Directive::Default);
    }

    if partial.starts_with('-') {
        let candidates = ["-h"]
            .into_iter()
            .filter(|value| value.starts_with(partial))
            .map(Candidate::new)
            .collect();
        return CompletionResult::new(candidates, crate::Directive::Default);
    }

    if shell_seen {
        return CompletionResult::new(Vec::new(), crate::Directive::Default);
    }

    let candidates = [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::PowerShell]
        .into_iter()
        .map(Shell::name)
        .filter(|value| value.starts_with(partial))
        .map(Candidate::new)
        .collect();
    CompletionResult::new(candidates, crate::Directive::Default)
}

fn complete_help_targets(current: &Command, partial: &str) -> CompletionResult {
    let mut candidates: Vec<Candidate> = current
        .subcommands
        .iter()
        .filter(|command| !command.hidden && command.deprecated.is_none())
        .map(|command| {
            Candidate::with_description(
                command.name.clone(),
                command.about.clone().unwrap_or_default(),
            )
        })
        .filter(|candidate| name_has_prefix(current.case_insensitive, candidate.value(), partial))
        .collect();
    if current.sort_commands {
        candidates.sort_by(|left, right| left.value().cmp(right.value()));
    }
    CompletionResult::new(candidates, crate::Directive::Default)
}

fn short_inline_value<'a, 'b>(
    body: &'b str,
    current: &'a Command,
    inherited: &[&'a Flag],
) -> Option<(&'a Flag, &'b str)> {
    for (index, short) in body.char_indices() {
        let flag = all_flags(current, inherited)
            .into_iter()
            .find(|flag| flag.short == Some(short))?;
        if flag.parser.takes_value {
            let rest = &body[index + short.len_utf8()..];
            if rest.is_empty() {
                return None;
            }
            return Some((flag, rest.strip_prefix('=').unwrap_or(rest)));
        }
    }
    None
}
