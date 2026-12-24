#![forbid(unsafe_code)]
//! M0 gates whose cases are commands of shipped programs (GATE-CORE-01, GATE-CLAIM-01), for
//! `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! The cut `cut.m0.<gate>.v1` names the gate. Its `cases.toml` says which program answers a case and with which words,
//! and `--pins` is the folder with these programs and their build records, which the gate's script makes.
//! `xtask::external_case` describes the other options.
//!
//! A case runs its command twice, each time in a new folder that holds only the files the case names, and without any
//! environment. It finds the one line of JSON that the program wrote, and it holds if both runs gave the same bytes and
//! the same exit code. This program does not know the answers. Three things of a line can't be predicted digit by digit,
//! and `cases.toml` says where they are: members that do not count, texts of which only some words count, and enclosures
//! of a number.

#[allow(
    dead_code,
    reason = "these gates start no pinned program of another repository"
)]
mod pins;
#[allow(dead_code, reason = "other gates use the rest")]
mod shipped;

use std::collections::{BTreeMap, BTreeSet};
use std::ffi::OsStr;
use std::fmt::Display;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

use fquarry_wire::canonical::{DecodeBudget, from_strict_json};
use pins::read;
use serde::Deserialize;
use serde_json::{Value, json};
use shipped::Shipped;
use tempfile::TempDir;
use xtask::canonical::to_canonical_json_string;
use xtask::external_case::{self, Cases, Finding, Options};

const KNOWN_ANSWERS: &str = "crates/fquarry-verify/fixtures/known_answers";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    cases: Vec<Case>,
}

/// Every place is a JSON pointer into the line, and a place that is not there is an error.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Case {
    name: String,
    program: String,
    /// The arguments. `@` stands before the path of a file or folder of the commit, which the program finds in its own
    /// folder.
    words: Vec<String>,
    /// Members that do not count.
    #[serde(default)]
    leave_out: Vec<String>,
    /// Of the text at a place only these words count, if they are in it.
    #[serde(default)]
    mentions: BTreeMap<String, Vec<String>>,
    /// Of the enclosure `[lower, upper]` at a place only so many decimals count.
    #[serde(default)]
    decimals: BTreeMap<String, u32>,
}

fn text(error: impl Display) -> String {
    error.to_string()
}

/// The first `places` decimals of the fraction `n/d` with 0 <= n < d.
fn decimals(fraction: &str, places: u32) -> Option<String> {
    let (n, d) = fraction.split_once('/')?;
    let (n, d): (i128, i128) = (n.parse().ok()?, d.parse().ok()?);
    if !(0..d).contains(&n) {
        return None;
    }
    let digits = n.checked_mul(10_i128.checked_pow(places)?)? / d;
    Some(format!("0.{digits:0>width$}", width = places as usize))
}

/// The part of a line that counts.
fn counted(mut line: Value, case: &Case) -> Result<Value, String> {
    for (place, words) in &case.mentions {
        let text = line.pointer_mut(place);
        let text = text.ok_or_else(|| format!("nothing at `{place}`"))?;
        let said = text
            .as_str()
            .ok_or_else(|| format!("no text at `{place}`"))?;
        let found: Vec<&String> = words.iter().filter(|word| said.contains(*word)).collect();
        *text = json!(found);
    }
    for (place, places) in &case.decimals {
        let ends = line.pointer_mut(place);
        let ends = ends.ok_or_else(|| format!("nothing at `{place}`"))?;
        let end = |i: usize| decimals(ends[i].as_str()?, *places);
        let (Some(lower), Some(upper)) = (end(0), end(1)) else {
            return Err(format!("no enclosure of a chance at `{place}`"));
        };
        *ends = if lower == upper {
            json!(lower)
        } else {
            json!([lower, upper])
        };
    }
    for place in &case.leave_out {
        let (parent, member) = place.rsplit_once('/').unwrap_or_default();
        line.pointer_mut(parent)
            .and_then(Value::as_object_mut)
            .and_then(|parent| parent.remove(member))
            .ok_or_else(|| format!("no member `{place}`"))?;
    }
    Ok(line)
}

/// Copies a file, or a folder with all that is in it, to a place where nothing is yet.
fn copy(from: &Path, to: &Path) -> Result<(), String> {
    if !from.is_dir() {
        return fs::write(to, read(from)?).map_err(text);
    }
    fs::create_dir(to).map_err(text)?;
    for entry in fs::read_dir(from).map_err(text)? {
        let entry = entry.map_err(text)?;
        copy(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

/// The arguments of a command that runs in `folder`. The runtime lets a program name only files of its own folder, so
/// each file or folder of the commit is copied there, and the argument is its bare name.
fn arguments(words: &[String], tree: &Path, folder: &Path) -> Result<Vec<String>, String> {
    let argument = |word: &String| {
        let Some(file) = word.strip_prefix('@').map(Path::new) else {
            return Ok(word.clone());
        };
        let name = file.file_name().and_then(OsStr::to_str);
        let name = name.ok_or_else(|| format!("`{word}` names no file"))?;
        copy(&tree.join(file), &folder.join(name))?;
        Ok(name.to_owned())
    };
    words.iter().map(argument).collect()
}

struct Gate {
    options: Options,
    given: Given,
    shipped: Shipped,
}

impl Gate {
    fn open(options: Options) -> Result<Self, String> {
        let gate = options
            .cut
            .strip_prefix("cut.m0.")
            .and_then(|cut| cut.strip_suffix(".v1"));
        let gate = gate.ok_or_else(|| format!("`{}` is no M0 cut of a gate", options.cut))?;
        let path = format!("{KNOWN_ANSWERS}/{}/cases.toml", gate.replace('_', "-"));
        let given = String::from_utf8(read(&options.tree.join(&path))?).map_err(text)?;
        let given: Given = toml::from_str(&given).map_err(|e| format!("{path}: {e}"))?;
        let programs: BTreeSet<&str> = given.cases.iter().map(|c| c.program.as_str()).collect();
        let shipped = Shipped::open(
            options.tree.clone(),
            options.own[0].clone().into(),
            &Vec::from_iter(programs),
        )?;
        Ok(Self {
            options,
            given,
            shipped,
        })
    }

    fn run(&self, name: &str) -> Result<Finding, String> {
        let case = self.given.cases.iter().find(|case| case.name == name);
        let case = case.ok_or_else(|| format!("unknown case `{name}`"))?;
        let once = || {
            let folder = TempDir::new().map_err(text)?;
            let words = arguments(&case.words, &self.options.tree, folder.path())?;
            self.shipped.line(&case.program, folder.path(), &words)
        };
        let (first, again) = (once()?, once()?);
        let holds = first == again;
        let (exit_code, line) = first;
        let (line, _) = from_strict_json::<Value>(&line, DecodeBudget::standard())
            .map_err(|e| format!("`{name}`: {}", e.message))?;
        let refusal_code = ["refusal_code", "refusal"]
            .into_iter()
            .find_map(|member| line[member].as_str())
            .map(str::to_owned);
        let found = counted(line.clone(), case).map_err(|why| format!("`{name}`: {why}"))?;
        Ok(Finding {
            exit_code,
            refusal_code,
            found: to_canonical_json_string(&found)?,
            holds,
            report: line,
        })
    }
}

struct Programs(Result<Gate, String>);

impl Cases for Programs {
    const MODE: &'static str = "shipped-programs-m0-v1";

    fn names(&self) -> Vec<String> {
        // `run` says why a gate that did not open has no cases.
        self.0.as_ref().map_or_else(
            |_| vec!["open".to_owned()],
            |gate| gate.given.cases.iter().map(|c| c.name.clone()).collect(),
        )
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        self.0.as_ref().map_err(String::clone)?.run(case)
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins"], |options| Programs(Gate::open(options)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case(rest: &str) -> Case {
        toml::from_str(&format!(
            "name = \"c\"\nprogram = \"p\"\nwords = []\n{rest}"
        ))
        .unwrap()
    }

    #[test]
    fn only_the_named_parts_of_a_line_do_not_count() {
        let line = json!({"a": {"why": "no x near y", "n": 1}, "p": ["1/3", "334/1000"]});
        let rules = "leave_out = [\"/a/n\"]\nmentions = { \"/a/why\" = [\"x\", \"z\"] }\n\
                     decimals = { \"/p\" = 2 }";
        assert_eq!(
            counted(line.clone(), &case(rules)).unwrap(),
            json!({"a": {"why": ["x"]}, "p": "0.33"})
        );
        // The third decimal differs, so both ends stay in the answer.
        assert_eq!(
            counted(line.clone(), &case("decimals = { \"/p\" = 3 }")).unwrap()["p"],
            json!(["0.333", "0.334"])
        );
        assert_eq!(counted(line.clone(), &case("")).unwrap(), line);
        for missing in [
            "leave_out = [\"/a/m\"]",
            "leave_out = [\"/b/n\"]",
            "mentions = { \"/a/n\" = [\"x\"] }",
            "decimals = { \"/a\" = 2 }",
        ] {
            assert!(counted(line.clone(), &case(missing)).is_err(), "{missing}");
        }
    }

    #[test]
    fn a_program_finds_a_file_of_the_commit_in_its_own_folder() {
        let (tree, folder) = (TempDir::new().unwrap(), TempDir::new().unwrap());
        fs::create_dir_all(tree.path().join("a/d")).unwrap();
        fs::write(tree.path().join("a/b.json"), "{}").unwrap();
        fs::write(tree.path().join("a/d/e.json"), "[]").unwrap();
        let given = |words: &[&str]| {
            let words: Vec<String> = words.iter().map(|&word| word.to_owned()).collect();
            arguments(&words, tree.path(), folder.path())
        };
        assert_eq!(given(&["@a/b.json", "x"]).unwrap(), ["b.json", "x"]);
        assert_eq!(fs::read(folder.path().join("b.json")).unwrap(), b"{}");
        assert_eq!(given(&["@a"]).unwrap(), ["a"], "a whole folder");
        assert_eq!(fs::read(folder.path().join("a/b.json")).unwrap(), b"{}");
        assert_eq!(fs::read(folder.path().join("a/d/e.json")).unwrap(), b"[]");
        assert!(given(&["@a/c.json"]).is_err(), "a file that is not there");
        assert!(given(&["@"]).is_err(), "no name");
    }

    #[test]
    fn decimals_are_cut_off_and_never_rounded() {
        assert_eq!(decimals("2/3", 4).as_deref(), Some("0.6666"));
        assert_eq!(decimals("1/2000", 4).as_deref(), Some("0.0005"));
        assert_eq!(decimals("0/1", 2).as_deref(), Some("0.00"));
        for bad in ["3/3", "-1/3", "1", "1/0", "1/x"] {
            assert_eq!(decimals(bad, 2), None, "{bad}");
        }
        assert_eq!(decimals("1/3", 40), None, "beyond i128");
    }
}
