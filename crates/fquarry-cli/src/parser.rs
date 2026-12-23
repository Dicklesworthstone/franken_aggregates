//! Strict argv parsing over the same admitted rows used by robot documentation.

use std::collections::{BTreeMap, BTreeSet};

use crate::registry::{Registry, VerbSpec};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UsageRefusalCode {
    pub code: &'static str,
    pub exit: u8,
}

/// Bootstrap constant until BD-007 supplies the generated refusal registry.
pub const CLI_USAGE: UsageRefusalCode = UsageRefusalCode {
    code: "FQUARRY-REF-492",
    exit: 2,
};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParsedCommand {
    pub id: String,
    pub path: String,
    pub options: BTreeMap<String, String>,
    pub flags: BTreeSet<String>,
    pub positional: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParseError {
    pub message: String,
    /// When the verb path matched an active verb before argument parsing failed,
    /// holds the canonical verb path so the renderer emits
    /// `fquarry robot-docs verb <words...>` (§12.5, BD-024.02, BD-024.03).
    pub matched_verb: Option<String>,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ParseError {}

impl Registry {
    pub fn parse(&self, args: &[String]) -> Result<ParsedCommand, String> {
        self.parse_detailed(args).map_err(|err| err.message)
    }

    pub fn parse_detailed(&self, args: &[String]) -> Result<ParsedCommand, ParseError> {
        if args.len() > 128
            || args
                .iter()
                .any(|arg| arg.len() > 4_096 || arg.chars().any(char::is_control))
            || args.iter().map(String::len).sum::<usize>() > 65_536
        {
            return Err(ParseError {
                message: "command exceeds argv limits or contains control characters".into(),
                matched_verb: None,
            });
        }
        let mut matched: Option<(&VerbSpec, usize)> = None;
        for verb in self.verbs() {
            for path in std::iter::once(&verb.path).chain(&verb.aliases) {
                let words: Vec<_> = path.split(' ').collect();
                if args.len() >= words.len()
                    && args
                        .iter()
                        .zip(&words)
                        .all(|(arg, word)| arg.as_str() == *word)
                    && matched.is_none_or(|(_, previous)| words.len() > previous)
                {
                    matched = Some((verb, words.len()));
                }
            }
        }
        // A bare invocation, with optional global presentation flags, is triage.
        if matched.is_none() && args.first().is_none_or(|first| first.starts_with('-')) {
            matched = self.find("triage").map(|verb| (verb, 0));
        }
        let (verb, consumed) = matched.ok_or_else(|| ParseError {
            message: "unknown or unavailable command path".into(),
            matched_verb: None,
        })?;
        parse_arguments(verb, &args[consumed..]).map_err(|message| ParseError {
            message,
            matched_verb: Some(verb.path.clone()),
        })
    }
}

fn parse_arguments(verb: &VerbSpec, args: &[String]) -> Result<ParsedCommand, String> {
    let mut parsed = ParsedCommand {
        id: verb.id.clone(),
        path: verb.path.clone(),
        options: BTreeMap::new(),
        flags: BTreeSet::new(),
        positional: Vec::new(),
    };
    let mut index = 0;
    let mut end_of_options = false;
    while let Some(argument) = args.get(index) {
        index += 1;
        if !end_of_options && argument == "--" {
            end_of_options = true;
            continue;
        }
        if !end_of_options && argument.starts_with('-') {
            let body = argument
                .strip_prefix("--")
                .ok_or_else(|| format!("unknown flag for '{}': {argument}", verb.path))?;
            let (name, inline) = match body.split_once('=') {
                Some((name, value)) => (name, Some(value)),
                None => (body, None),
            };
            if verb
                .flags
                .iter()
                .any(|flag| flag.strip_prefix("--") == Some(name))
            {
                if inline.is_some() || !parsed.flags.insert(name.to_owned()) {
                    return Err(format!(
                        "repeated or valued boolean flag --{name} for '{}'",
                        verb.path
                    ));
                }
                continue;
            }
            let option = verb
                .options
                .iter()
                .find(|option| option.name == name || option.aliases.iter().any(|a| a == name))
                .ok_or_else(|| format!("unknown flag --{name} for '{}'", verb.path))?;
            let value = if let Some(value) = inline {
                value
            } else {
                let value = args
                    .get(index)
                    .filter(|value| value.as_str() == "-" || !value.starts_with('-'))
                    .ok_or_else(|| {
                        format!(
                            "--{name} requires {} for '{}'",
                            option.value_name, verb.path
                        )
                    })?;
                index += 1;
                value
            };
            if value.is_empty() {
                return Err(format!("empty value for --{name}"));
            }
            if parsed
                .options
                .insert(option.name.clone(), value.to_owned())
                .is_some()
            {
                return Err(format!(
                    "repeated single-valued --{} for '{}'",
                    option.name, verb.path
                ));
            }
        } else {
            if argument.is_empty() {
                return Err("empty positional argument".into());
            }
            parsed.positional.push(argument.clone());
        }
    }
    let positionals = &verb.positionals;
    let help = parsed.flags.contains("help");
    if (!help && parsed.positional.len() < usize::from(positionals.minimum))
        || parsed.positional.len() > usize::from(positionals.maximum)
    {
        return Err(format!(
            "unexpected or missing positional argument for '{}'",
            verb.path
        ));
    }
    if let Some(option) = &positionals.bind_option
        && let Some(value) = parsed.positional.pop()
        && parsed.options.insert(option.clone(), value).is_some()
    {
        return Err(format!(
            "reference supplied more than once for '{}'",
            verb.path
        ));
    }
    for option in &verb.options {
        if !help && option.required && !parsed.options.contains_key(&option.name) {
            return Err(format!("missing --{} for '{}'", option.name, verb.path));
        }
        if let (Some(value), Some(allowed)) = (parsed.options.get(&option.name), &option.values)
            && !allowed.iter().any(|item| &item.value == value)
        {
            return Err(format!(
                "unavailable value for --{} at the active milestone",
                option.name
            ));
        }
    }
    for group in &verb.mutually_exclusive {
        let selected = group
            .iter()
            .filter(|name| parsed.flags.contains(*name) || parsed.options.contains_key(*name))
            .count();
        if selected > 1 {
            return Err(format!(
                "mutually exclusive arguments for '{}': {}",
                verb.path,
                group.join(", ")
            ));
        }
    }
    Ok(parsed)
}
