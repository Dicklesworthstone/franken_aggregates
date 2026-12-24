#![forbid(unsafe_code)]
//! GATE-DATA-01 M0, all of it (BD-019, §38.9): every row of Appendix F.4 whose gate column names the gate, with the
//! cases of BD-019.02 and BD-019.03 that test it, for `tests/e2e/lib/battery.sh` and for the verifier's rerun.
//!
//! `gate-data-01-suite/controls.toml` assigns the cases to the rows. Each is a step of its own, so the verifier refuses
//! a bundle without one of them or with another answer. The last step, `by-guard`, runs them all and counts for each
//! row what was cleared and what was refused. `readers` describes `--pins` and `--archives`, and
//! `xtask::external_case` the other options.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::process::ExitCode;

use serde::Deserialize;
use serde_json::{Value, json};
use xtask::canonical::canonical_json_digest;
use xtask::external_case::{self, Cases, Finding, Options};

#[allow(dead_code, reason = "the module has a command line of its own")]
#[path = "data_01_case.rs"]
mod licences;
#[allow(dead_code, reason = "this gate has no pinned sibling program")]
mod pins;
#[allow(dead_code, reason = "the module has a command line of its own")]
mod readers;
#[allow(dead_code, reason = "this gate has no ledger to damage")]
mod shipped;

const CONTROLS: &str =
    "crates/fquarry-verify/fixtures/known_answers/gate-data-01-suite/controls.toml";
const BY_GUARD: &str = "by-guard";

/// The cases of BD-019.03.
struct Corpus;

impl readers::Stage for Corpus {
    const MODE: &'static str = Suite::MODE;
    const GIVEN: &'static str =
        "crates/fquarry-verify/fixtures/known_answers/gate-data-03/cases.toml";
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Given {
    rows: Vec<Row>,
}

/// A row of Appendix F.4. The fixture says what each field is.
#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    name: String,
    guards: Vec<String>,
    refusals: BTreeSet<String>,
    clears: Vec<String>,
    refuses: Vec<String>,
}

impl Row {
    fn controls(&self) -> impl Iterator<Item = &String> {
        self.clears.iter().chain(&self.refuses)
    }
}

/// How a control ended.
#[derive(Clone, Debug)]
struct End {
    exit_code: i32,
    refusal_code: Option<String>,
    holds: bool,
}

struct Suite {
    licences: licences::Data,
    corpus: readers::Readers<Corpus>,
    rows: Vec<Row>,
    ended: RefCell<BTreeMap<String, End>>,
}

impl Suite {
    fn open(options: Options) -> Result<Self, String> {
        let path = options.tree.join(CONTROLS);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let given: Given = toml::from_str(&text).map_err(|e| e.to_string())?;
        let licences = licences::Data::open(&options.tree)?;
        let corpus = readers::Readers::<Corpus>::open(options)?;
        assembled(&given.rows, &licences.names(), &corpus.names())?;
        Ok(Self {
            licences,
            corpus,
            rows: given.rows,
            ended: RefCell::default(),
        })
    }

    fn control(&self, name: &str) -> Result<Finding, String> {
        let finding = if self.licences.names().iter().any(|each| each == name) {
            self.licences.run(name)?
        } else {
            self.corpus.run(name)?
        };
        let end = End {
            exit_code: finding.exit_code,
            refusal_code: finding.refusal_code.clone(),
            holds: finding.holds,
        };
        self.ended.borrow_mut().insert(name.to_owned(), end);
        Ok(finding)
    }
}

/// Every control is a case of exactly one battery and has one place, and no case of the licence battery is left out.
/// That of the corpus also has cases that belong to GATE-DATA-03 alone.
fn assembled(rows: &[Row], licences: &[String], corpus: &[String]) -> Result<(), String> {
    let mut placed = BTreeSet::new();
    for (row, control) in rows
        .iter()
        .flat_map(|row| row.controls().map(move |control| (row, control)))
    {
        if licences.contains(control) == corpus.contains(control) {
            return Err(format!(
                "{}: `{control}` is not a case of exactly one battery",
                row.name
            ));
        }
        if !placed.insert(control) {
            return Err(format!("{}: `{control}` is there twice", row.name));
        }
    }
    match licences.iter().find(|case| !placed.contains(case)) {
        Some(case) => Err(format!("no row has `{case}`")),
        None => Ok(()),
    }
}

/// What the controls of each row came to, with a digest of them all that does not depend on their order, and whether
/// every one came to what its row says: no planted negative passed, each code of the row was seen, and nothing that has
/// to pass was refused.
fn by_guard(rows: &[Row], ended: &BTreeMap<String, End>) -> Result<(String, bool), String> {
    let (mut counts, mut ends, mut holds) = (Vec::new(), BTreeMap::new(), true);
    for row in rows {
        let mut codes: BTreeMap<&str, usize> = BTreeMap::new();
        for control in row.controls() {
            let end = ended
                .get(control)
                .ok_or_else(|| format!("{}: `{control}` did not run", row.name))?;
            holds &= end.holds;
            ends.insert(control, json!([row.name, end.exit_code, end.refusal_code]));
        }
        let cleared = row.clears.iter().filter(|name| ended[*name].exit_code == 0);
        let cleared = cleared.count();
        for code in row.refuses.iter().filter_map(|name| {
            let end = &ended[name];
            end.refusal_code.as_deref().filter(|_| end.exit_code != 0)
        }) {
            *codes.entry(code).or_default() += 1;
        }
        let refused: usize = codes.values().sum();
        holds &= cleared == row.clears.len() && refused == row.refuses.len();
        holds &= codes
            .keys()
            .copied()
            .eq(row.refusals.iter().map(String::as_str));
        let codes: Vec<String> = codes
            .iter()
            .map(|(code, n)| format!("{code} {n}"))
            .collect();
        counts.push(format!(
            "{} ({}): {cleared} of {} cleared, {refused} of {} refused, {}",
            row.name,
            row.guards.join(", "),
            row.clears.len(),
            row.refuses.len(),
            codes.join(", ")
        ));
    }
    let digest = canonical_json_digest(&ends)?;
    counts.push(format!("{} controls {digest}", ends.len()));
    Ok((counts.join("; "), holds))
}

impl Cases for Suite {
    const MODE: &'static str = "gate-data-01-suite-m0-v1";

    fn names(&self) -> Vec<String> {
        let controls = self.rows.iter().flat_map(Row::controls).cloned();
        controls.chain([BY_GUARD.to_owned()]).collect()
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        if case != BY_GUARD {
            return self.control(case);
        }
        for control in self.rows.iter().flat_map(Row::controls) {
            if !self.ended.borrow().contains_key(control) {
                self.control(control)?;
            }
        }
        let (found, holds) = by_guard(&self.rows, &self.ended.borrow())?;
        Ok(Finding {
            exit_code: 0,
            refusal_code: None,
            found,
            holds,
            report: Value::Null,
        })
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins", "--archives"], |options| {
        Suite::open(options).unwrap_or_else(|message| {
            eprintln!("{message}");
            std::process::exit(5)
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use proptest::prelude::*;

    /// Rows with as many cases to clear and planted negatives as `sizes` says, and how they end if all is well.
    fn suite(sizes: &[(usize, usize)]) -> (Vec<Row>, BTreeMap<String, End>) {
        let (mut rows, mut ended) = (Vec::new(), BTreeMap::new());
        for (number, (clears, refuses)) in sizes.iter().enumerate() {
            let names = |kind: &str, count: usize| -> Vec<String> {
                (0..count).map(|n| format!("{kind}-{number}-{n}")).collect()
            };
            let code = format!("FQUARRY-REF-{}", 251 + number);
            let row = Row {
                name: format!("row-{number}"),
                guards: vec!["G-DATA-LIC".into()],
                refusals: BTreeSet::from([code.clone()]),
                clears: names("clears", *clears),
                refuses: names("refuses", *refuses),
            };
            let end = |refusal_code: Option<String>| End {
                exit_code: if refusal_code.is_some() { 7 } else { 0 },
                refusal_code,
                holds: true,
            };
            ended.extend(row.clears.iter().map(|name| (name.clone(), end(None))));
            let refused = row.refuses.iter();
            ended.extend(refused.map(|name| (name.clone(), end(Some(code.clone())))));
            rows.push(row);
        }
        (rows, ended)
    }

    fn names(words: &str) -> Vec<String> {
        words.split_whitespace().map(str::to_owned).collect()
    }

    #[test]
    fn a_control_has_one_owner_and_one_row() {
        let (rows, _) = suite(&[(1, 1), (1, 1)]);
        let licences = names("clears-0-0 refuses-0-0");
        let corpus = names("clears-1-0 refuses-1-0 of-the-other-gate");
        assert_eq!(assembled(&rows, &licences, &corpus), Ok(()));

        let mut twice = rows.clone();
        twice[1].refuses.push("refuses-0-0".into());
        let mut unknown = rows.clone();
        unknown[0].clears.push("nobody-has-it".into());
        for (rows, licences, corpus, why) in [
            (
                &twice,
                licences.clone(),
                corpus.clone(),
                "`refuses-0-0` is there twice",
            ),
            (
                &unknown,
                licences.clone(),
                corpus.clone(),
                "`nobody-has-it` is not a case",
            ),
            (
                &rows,
                licences.clone(),
                [corpus.clone(), licences.clone()].concat(),
                "exactly one",
            ),
            (
                &rows,
                [licences, names("left-out")].concat(),
                corpus,
                "no row has `left-out`",
            ),
        ] {
            let error = assembled(rows, &licences, &corpus).unwrap_err();
            assert!(error.contains(why), "{error}");
        }
    }

    #[test]
    fn the_counts_say_what_happened() {
        let (rows, mut ended) = suite(&[(1, 2), (2, 1)]);
        let (found, holds) = by_guard(&rows, &ended).unwrap();
        assert!(holds);
        assert!(
            found.starts_with(
                "row-0 (G-DATA-LIC): 1 of 1 cleared, 2 of 2 refused, FQUARRY-REF-251 2; \
                 row-1 (G-DATA-LIC): 2 of 2 cleared, 1 of 1 refused, FQUARRY-REF-252 1; 6 controls "
            ),
            "{found}"
        );

        // A refusal that has to be there under another code, and a case that has to pass but is refused.
        for (name, code) in [
            ("refuses-1-0", "FQUARRY-REF-251"),
            ("clears-1-1", "FQUARRY-REF-252"),
        ] {
            let before = ended.get_mut(name).unwrap();
            let kept = before.clone();
            before.exit_code = 7;
            before.refusal_code = Some(code.into());
            assert!(!by_guard(&rows, &ended).unwrap().1, "{name}");
            ended.insert(name.into(), kept);
        }
    }

    proptest! {
        /// BD-019: a suite without one of its controls, or in which one planted negative passes, does not hold, and the
        /// digest does not depend on the order in which the controls were collected.
        #[test]
        fn nothing_can_be_left_out_and_no_negative_can_pass(
            sizes in prop::collection::vec((1_usize..4, 1_usize..5), 1..7),
            pick in any::<prop::sample::Index>(),
            seed in any::<prop::sample::Index>(),
        ) {
            let (rows, ended) = suite(&sizes);
            let (found, holds) = by_guard(&rows, &ended).unwrap();
            prop_assert!(holds);

            let controls: Vec<&String> = rows.iter().flat_map(Row::controls).collect();
            let gone = controls[pick.index(controls.len())];
            let mut fewer = ended.clone();
            fewer.remove(gone);
            let error = by_guard(&rows, &fewer).unwrap_err();
            prop_assert!(error.ends_with(&format!("`{gone}` did not run")), "{}", error);

            let negatives: Vec<&String> = rows.iter().flat_map(|row| &row.refuses).collect();
            let mut leaky = ended.clone();
            let passed = End { exit_code: 0, refusal_code: None, holds: true };
            leaky.insert(negatives[pick.index(negatives.len())].clone(), passed);
            let (other, holds) = by_guard(&rows, &leaky).unwrap();
            prop_assert!(!holds);
            prop_assert_ne!(&other, &found);

            let mut turned = rows.clone();
            for row in &mut turned {
                let (clears, refuses) = (row.clears.len(), row.refuses.len());
                row.clears.rotate_left(seed.index(clears));
                row.refuses.rotate_left(seed.index(refuses));
            }
            let (same, _) = by_guard(&turned, &ended).unwrap();
            prop_assert_eq!(&same, &found);
            turned.rotate_left(seed.index(rows.len()));
            let digest = |said: &str| said.rsplit(' ').next().map(str::to_owned);
            prop_assert_eq!(digest(&by_guard(&turned, &ended).unwrap().0), digest(&found));
        }
    }
}
