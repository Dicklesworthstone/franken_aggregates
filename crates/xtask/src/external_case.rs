//! The command line of a gate's case program that the verifier reruns itself (`external_binary` entry point).
//!
//! `tests/e2e/lib/battery.sh` calls it for one case and the verifier for all of them:
//! `--fixtures <tree> --runner-kind <kind> --runner-host <host> --cut <cut> [<flag of the gate> <value>]...`, then
//! - `--output <file> case|control <case>`: run that case, print its report, save its answer and end with the exit code
//!   of the check;
//! - `--mode <mode>`: run every case and print the digest of each answer.
//!
//! An answer is the JCS object `{case, cut, exit_code, found, holds, refusal_code}`.

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::ExitCode;

use serde_json::{Value, json};

use crate::canonical::{canonical_json_digest, to_canonical_json_bytes};

/// What one case gave.
pub struct Finding {
    pub exit_code: i32,
    pub refusal_code: Option<String>,
    /// What the check found, in the words of the gate's `stage.json`.
    pub found: String,
    /// Whether everything else about the case holds as well.
    pub holds: bool,
    /// The whole report, for people. No digest covers it.
    pub report: Value,
}

/// The options that every such program gets.
pub struct Options {
    /// The exported commit under test.
    pub tree: PathBuf,
    pub cut: String,
    pub runner_kind: String,
    pub runner_host: String,
    /// The values of the gate's own flags, in the order that [`run`] names them.
    pub own: Vec<String>,
}

/// The cases of one gate.
pub trait Cases {
    /// The `--mode` of the verifier's rerun.
    const MODE: &'static str;
    /// Every registered case, in order.
    fn names(&self) -> Vec<String>;
    fn run(&self, case: &str) -> Result<Finding, String>;
}

fn answer(case: &str, cut: &str, finding: &Finding) -> Value {
    json!({
        "case": case,
        "cut": cut,
        "exit_code": finding.exit_code,
        "found": finding.found,
        "holds": finding.holds,
        "refusal_code": finding.refusal_code,
    })
}

/// Read the command line, whose gate has the flags `own` besides the common ones, and do what it asks.
pub fn run<C: Cases>(own: &[&str], open: impl FnOnce(Options) -> C) -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (options, case) = match args.as_slice() {
        [options @ .., kind, case] if kind == "case" || kind == "control" => (options, Some(case)),
        options => (options, None),
    };
    let parsed = parse(options, own).filter(|(_, output, mode)| match case {
        Some(_) => mode.is_none(),
        None => output.is_none() && mode.as_deref() == Some(C::MODE),
    });
    let Some((options, output, _)) = parsed else {
        eprintln!(
            "usage: --fixtures <tree> --cut <cut> --runner-kind <kind> --runner-host <host> {}(--mode {} | \
             [--output <file>] case|control <case>)",
            own.iter()
                .map(|flag| format!("{flag} <value> "))
                .collect::<String>(),
            C::MODE
        );
        return ExitCode::from(2);
    };
    let cut = options.cut.clone();
    let cases = open(options);
    let done = match case {
        Some(case) => one(&cases, case, &cut, output),
        None => all(&cases, &cut),
    };
    done.unwrap_or_else(|message| {
        eprintln!("{message}");
        ExitCode::from(5)
    })
}

type Parsed = (Options, Option<String>, Option<String>);

/// The options, `--output` and `--mode`. `None` for a missing, repeated or unknown flag.
fn parse(words: &[String], own: &[&str]) -> Option<Parsed> {
    let (pairs, []) = words.as_chunks::<2>() else {
        return None;
    };
    let mut given: BTreeMap<&str, &String> = BTreeMap::new();
    for [flag, value] in pairs {
        if given.insert(flag.as_str(), value).is_some() {
            return None;
        }
    }
    let mut take = |flag: &str| given.remove(flag).cloned();
    let options = Options {
        tree: take("--fixtures")?.into(),
        cut: take("--cut")?,
        runner_kind: take("--runner-kind")?,
        runner_host: take("--runner-host")?,
        own: own.iter().map(|flag| take(flag)).collect::<Option<_>>()?,
    };
    let (output, mode) = (take("--output"), take("--mode"));
    given.is_empty().then_some((options, output, mode))
}

fn one<C: Cases>(
    cases: &C,
    case: &str,
    cut: &str,
    output: Option<String>,
) -> Result<ExitCode, String> {
    let finding = cases.run(case)?;
    if let Some(path) = output {
        std::fs::write(
            &path,
            to_canonical_json_bytes(&answer(case, cut, &finding))?,
        )
        .map_err(|e| format!("cannot write `{path}`: {e}"))?;
    }
    println!(
        "{}",
        json!({ "case": case, "found": finding.found, "refusal_code": finding.refusal_code, "report": finding.report })
    );
    Ok(ExitCode::from(u8::try_from(finding.exit_code).unwrap_or(5)))
}

fn all<C: Cases>(cases: &C, cut: &str) -> Result<ExitCode, String> {
    let mut outputs = Vec::new();
    for case in cases.names() {
        let digest = canonical_json_digest(&answer(&case, cut, &cases.run(&case)?))?;
        outputs.push(json!({ "name": case, "digest": digest }));
    }
    println!(
        "{}",
        String::from_utf8_lossy(&to_canonical_json_bytes(&outputs)?)
    );
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::parse;

    fn words(text: &str) -> Vec<String> {
        text.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn every_flag_is_known_and_given_once() {
        let common = "--fixtures t --cut c --runner-kind k --runner-host h";
        let (options, output, mode) = parse(
            &words(&format!("--pins p --output o {common}")),
            &["--pins"],
        )
        .unwrap();
        assert_eq!(options.own, ["p"]);
        assert_eq!(
            (options.tree.to_str(), options.cut.as_str()),
            (Some("t"), "c")
        );
        assert_eq!((output.as_deref(), mode), (Some("o"), None));

        assert!(parse(&words(common), &[]).is_some());
        for bad in [
            common.to_owned(),
            format!("{common} --pins"),
            format!("{common} --pins p --pins p"),
            format!("{common} --pins p --other o"),
            "--pins p --cut c --runner-kind k --runner-host h".into(),
        ] {
            assert!(parse(&words(&bad), &["--pins"]).is_none(), "{bad}");
        }
    }
}
