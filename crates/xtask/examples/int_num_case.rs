#![forbid(unsafe_code)]
//! INT-NUM-001 at M0 (BD-021.15) for `tests/e2e/lib/battery.sh` and for the verifier's rerun. `xtask::external_case`
//! describes the common options.
//!
//! `--pins` is the folder that `tests/e2e/lib/ship.sh` filled with `fquarry-oracles`, the program of the `oracle`
//! closure. It links the pinned `fsci-*` crates and HiGHS and starts SciPy. The cases:
//! - `oracle-builds`: which builds of the three answer;
//! - `<case>-t1`, `-t4` and `-t16` (part H): the figure of the `fsci-*` crates, and the digest of all that they gave
//!   with that many threads;
//! - `<case>-highs` (part L): the exact best campaign of `known_answers::plant`, which HiGHS has to meet;
//! - `int-z-…` to `int-q-…`: the exact answers of `known_answers::int_num`, and after each part `scipy-<part>` with
//!   SciPy's figures for it;
//! - `int-p-00-…`: M0 proposes no parallel kernel;
//! - `mut-…` and `ref-…`: the controls, each of which has to be refused.

#[allow(dead_code, reason = "this gate has no registered sibling program")]
mod pins;
#[allow(dead_code, reason = "this gate does not run `fquarry`")]
mod shipped;

use std::cell::OnceCell;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use fquarry_verify::known_answers::int_num::{
    ExactRat, FQUARRY_REF_439, FQUARRY_REF_439_EXIT, INT_NUM_001_STEP_IDS, IntNumRefusal,
    NarrowFallbackDisposition, ToleranceComparisonResult, compare_thread_digests,
    compare_within_tolerance, part_p_m0_serial_disposition, run_case, run_control,
};
use fquarry_verify::known_answers::plant::{
    BigRat, PlantCaseData, PlantRefusal, SensitivityObjectiveSource,
    certify_campaign_lp_sensitivities, load_fixture_from_path,
};
use fquarry_wire::WireDigest;
use pins::{once, read};
use serde::Serialize;
use serde_json::{Value, json};
use shipped::{Shipped, replace};
use xtask::canonical::to_canonical_json_bytes;
use xtask::external_case::{self, Cases, Finding, Options};

const GIVEN: &str = "crates/fquarry-verify/fixtures/known_answers/int-num-001";
const CAMPAIGNS: &str = "crates/fquarry-verify/fixtures/known_answers/gate-plant-01";
const LOCK: &str = "oracle/Cargo.lock";
const ORACLES: &str = "fquarry-oracles";
const THREADS: [&str; 3] = ["1", "4", "16"];
const PARTS: [&str; 6] = ["z", "t", "s", "r", "c", "q"];
const SERIAL: &str = "int-p-00-serial-reference-retained";
/// The controls of `known_answers::int_num` for its own answers.
const OWN_CONTROLS: [&str; 4] = [
    "mut-tail-p-089",
    "mut-dropped-case",
    "mut-duplicated-step",
    "mut-tolerance-exceeded",
];
/// The controls for the answers of the oracles.
const ORACLE_CONTROLS: [&str; 4] = [
    "mut-thread-16-digest",
    "mut-lp-objective",
    "ref-oracle-unavailable",
    "ref-oracle-pin",
];
/// §16 and §35.7: the share of the dollars, the hours, an hour's price and each residual by which HiGHS may be off.
const LP_TOLERANCE: &str = "1/10000000";

struct IntNum {
    tree: PathBuf,
    oracles: Result<Shipped, String>,
    threads: OnceCell<Value>,
    programs: OnceCell<Value>,
    scipy: OnceCell<Value>,
}

fn why(refusal: IntNumRefusal) -> String {
    refusal.to_string()
}

fn why_not(refusal: PlantRefusal) -> String {
    format!("{}: {}", refusal.code, refusal.detail)
}

fn text<'a>(row: &'a Value, key: &str) -> Result<&'a str, String> {
    row[key].as_str().ok_or_else(|| format!("no text `{key}`"))
}

fn number(row: &Value, key: &str) -> Result<ExactRat, String> {
    ExactRat::parse(text(row, key)?).map_err(why)
}

fn exact(number: &BigRat) -> Result<ExactRat, String> {
    let ratio: Value =
        serde_json::from_str(&number.to_canonical_json()).map_err(|e| e.to_string())?;
    ExactRat::parse(&format!(
        "{}/{}",
        text(&ratio, "num")?,
        text(&ratio, "den")?
    ))
    .map_err(why)
}

/// The rows of a report.
fn rows(report: &Value) -> &[Value] {
    report["cases"].as_array().map_or(&[], Vec::as_slice)
}

/// The one row of a report for this step.
fn row<'a>(report: &'a Value, step: &str) -> Result<&'a Value, String> {
    let found: Vec<_> = rows(report)
        .iter()
        .filter(|row| row["step_id"] == step)
        .collect();
    match found[..] {
        [row] => Ok(row),
        _ => Err(format!("the oracle gave {} rows for {step}", found.len())),
    }
}

/// A case that ends as its refusal says. The log's record of it copies the three fields of `report`.
fn finding(refusal: Option<(&str, u8)>, found: String, holds: bool, report: Value) -> Finding {
    Finding {
        exit_code: refusal.map_or(0, |(_, exit)| exit.into()),
        refusal_code: refusal.map(|(code, _)| code.to_owned()),
        found,
        holds,
        report,
    }
}

fn shown(threads: Option<&str>, build: &Value, comparisons: impl Serialize) -> Value {
    json!({ "threads": threads, "target": null, "oracle_build": build, "comparisons": comparisons })
}

fn answer(answer: &impl Serialize) -> Result<String, String> {
    String::from_utf8(to_canonical_json_bytes(answer)?).map_err(|e| e.to_string())
}

impl IntNum {
    /// Run the oracle program in `folder`: its exit code, and what it wrote to stdout and to stderr.
    fn ask(&self, folder: &Path, words: &str) -> Result<(i32, Vec<u8>, Vec<u8>), String> {
        let words: Vec<String> = words.split(' ').map(str::to_owned).collect();
        let oracles = self.oracles.as_ref().map_err(Clone::clone)?;
        oracles.output(ORACLES, folder, &words)
    }

    /// A report of the oracle program, which one process asks for only once.
    fn report<'a>(&self, cell: &'a OnceCell<Value>, words: &str) -> Result<&'a Value, String> {
        once(cell, || {
            let (exit, stdout, stderr) = self.ask(&self.tree, words)?;
            if exit != 0 {
                let said = String::from_utf8_lossy(&stderr);
                return Err(format!("`{ORACLES} {words}` ended with {exit}: {said}"));
            }
            serde_json::from_slice(&stdout).map_err(|e| format!("`{ORACLES} {words}`: {e}"))
        })
    }

    fn part_h(&self) -> Result<&Value, String> {
        let words =
            format!("part-h --int-fixtures {GIVEN} --plant-fixtures {CAMPAIGNS} --lock {LOCK}");
        self.report(&self.threads, &words)
    }

    fn part_l(&self) -> Result<&Value, String> {
        let words = format!("part-l --plant-fixtures {CAMPAIGNS} --lock {LOCK}");
        self.report(&self.programs, &words)
    }

    fn scipy(&self) -> Result<&Value, String> {
        self.report(&self.scipy, &format!("scipy-diff --int-fixtures {GIVEN}"))
    }

    fn builds(&self) -> Result<Finding, String> {
        let builds = [self.part_h()?, self.part_l()?, self.scipy()?]
            .map(|report| text(report, "oracle_build"));
        let found = builds
            .into_iter()
            .collect::<Result<Vec<_>, _>>()?
            .join(", ");
        let mut shown = shown(None, &json!(found), Value::Null);
        shown["target"] = self.part_h()?["target_triple"].clone();
        Ok(finding(None, found, true, shown))
    }

    fn threads(&self, step: &str, threads: &str) -> Result<Finding, String> {
        let report = self.part_h()?;
        let row = row(report, step)?;
        let places = text(row, "plan_printed")?
            .split_once('.')
            .map_or(0, |(_, decimals)| decimals.len() as u32);
        let figure = number(row, "value_decimal")?.round_half_even_decimal(places);
        let digest = text(row, &format!("thread_{threads}_digest"))?;
        let mut shown = shown(Some(threads), &report["oracle_build"], Value::Null);
        shown["target"] = report["target_triple"].clone();
        let holds = report["observed_threads"] == json!([1, 4, 16]);
        Ok(finding(None, format!("{figure} {digest}"), holds, shown))
    }

    /// The exact best campaign of a case, and how far each number that HiGHS gives in `row` is from it.
    fn campaign(
        &self,
        step: &str,
        row: &Value,
    ) -> Result<(String, Vec<ToleranceComparisonResult>), String> {
        let (base, cost, hours) = match step.trim_start_matches("int-l-") {
            "d0" => ("d", Some(0), None),
            "d500" => ("d", Some(500), None),
            "e0" => ("e", Some(0), None),
            "e500" => ("e", Some(500), None),
            "e-plus" => ("e", None, Some(2001)),
            "e-minus" => ("e", None, Some(1999)),
            base => (base, None, None),
        };
        let path = self
            .tree
            .join(CAMPAIGNS)
            .join(format!("lp-case-{base}.toml"));
        let fixture = load_fixture_from_path(&path).map_err(why_not)?;
        let PlantCaseData::CampaignLp(mut given) = fixture.data else {
            return Err(format!("{} is no campaign", path.display()));
        };
        if let Some(cost) = cost {
            given.problem.overflow_costs_usd_per_st =
                std::array::from_fn(|_| BigRat::from_int(cost));
        }
        if let Some(hours) = hours {
            given.problem.hours_limit = BigRat::from_int(hours);
        }
        let best = certify_campaign_lp_sensitivities(
            &given.problem,
            &given.sensitivity_delta_native,
            SensitivityObjectiveSource::UnroundedExactWitness,
        )
        .map_err(why_not)?;
        let money = exact(&best.base.witness.objective_usd)?;
        let (hours_1, hours_2) = (exact(&best.base.t1)?, exact(&best.base.t2)?);
        let more = exact(&best.pi_h.plus_usd_per_unit)?;
        let less = exact(&best.pi_h.minus_usd_per_unit)?;
        // Between what one more hour is worth and what one less is, every price of an hour is right.
        let price = number(row, "highs_pi_h_decimal")?
            .max(more.clone())
            .min(less.clone());

        let (zero, tolerance) = (
            ExactRat::zero(),
            ExactRat::parse(LP_TOLERANCE).map_err(why)?,
        );
        let share = money.abs().mul(&tolerance);
        let comparisons = [
            ("objective_usd", &money, "highs_objective_decimal", &share),
            ("t1_hours", &hours_1, "highs_t1_decimal", &tolerance),
            ("t2_hours", &hours_2, "highs_t2_decimal", &tolerance),
            ("usd_per_hour", &price, "highs_pi_h_decimal", &tolerance),
            (
                "primal_residual",
                &zero,
                "primal_residual_decimal",
                &tolerance,
            ),
            ("dual_residual", &zero, "dual_residual_decimal", &tolerance),
            (
                "complementarity_gap",
                &zero,
                "complementarity_gap_decimal",
                &tolerance,
            ),
        ]
        .into_iter()
        .map(|(name, owned, key, tolerance)| {
            let build = text(row, "oracle_build")?;
            let name = format!("{step} {name}");
            compare_within_tolerance(&name, build, owned, &number(row, key)?, tolerance, 2)
                .map_err(why)
        })
        .collect::<Result<Vec<_>, String>>()?;
        let found = format!(
            "{money} USD in {hours_1} h and {hours_2} h; one more hour is worth {more} USD, one less {less} USD; \
             HiGHS within {LP_TOLERANCE}"
        );
        Ok((found, comparisons))
    }

    fn highs(&self, step: &str) -> Result<Finding, String> {
        let row = row(self.part_l()?, step)?;
        let (found, comparisons) = self.campaign(step, row)?;
        let holds = row["status"] == "Optimal" && comparisons.iter().all(|c| c.within_tolerance);
        let shown = shown(None, &row["oracle_build"], comparisons);
        Ok(finding(None, found, holds, shown))
    }

    fn scipy_figures(&self, part: &str) -> Result<Finding, String> {
        let report = self.scipy()?;
        let (mut figures, mut comparisons, mut holds) = (Vec::new(), Vec::new(), true);
        for row in rows(report).iter().filter(|row| {
            row["part"]
                .as_str()
                .is_some_and(|of| of.eq_ignore_ascii_case(part))
        }) {
            let case = text(row, "step_id")?;
            let residual = number(row, "residual_decimal")?;
            holds &= residual <= number(row, "tolerance_rational")?;
            figures.push(format!("{case} {}", text(row, "candidate_printed")?));
            comparisons.push(json!({
                "case_id": case,
                "oracle_build": row["oracle_build"],
                "tolerance_exact": row["tolerance_rational"],
                "residual_exact": residual.to_canonical_string(),
                "max_error_exact": residual.to_canonical_string(),
            }));
        }
        let shown = shown(None, &report["oracle_build"], comparisons);
        Ok(finding(None, figures.join(", "), holds, shown))
    }

    /// The digest that 16 threads gave, with its first digit changed.
    fn altered_thread_digest(&self) -> Result<Finding, String> {
        let step = "int-l-a";
        let row = row(self.part_h()?, step)?;
        let mut altered = text(row, "thread_16_digest")?.to_owned();
        let digit = if altered.starts_with('0') { "1" } else { "0" };
        altered.replace_range(..1, digit);
        let digest = |text: &str| WireDigest::parse_hex(text).map_err(|e| e.to_string());
        let seen = compare_thread_digests(
            step,
            digest(text(row, "thread_1_digest")?)?,
            digest(text(row, "thread_4_digest")?)?,
            digest(&altered)?,
        );
        let (refusal, found) = match &seen.disposition {
            NarrowFallbackDisposition::SerialOrFixedThread {
                narrowed_to_threads,
                claims_thread_parity: false,
                ..
            } => (
                Some((FQUARRY_REF_439, FQUARRY_REF_439_EXIT)),
                format!("{step} holds for {narrowed_to_threads} thread only"),
            ),
            _ => (None, "accepted".to_owned()),
        };
        let shown = shown(Some("16"), &self.part_h()?["oracle_build"], &seen);
        Ok(finding(refusal, found, true, shown))
    }

    /// The dollars that HiGHS gave, 2e-7 of them higher.
    fn shifted_objective(&self) -> Result<Finding, String> {
        let step = "int-l-a";
        let mut row = row(self.part_l()?, step)?.clone();
        let shift = ExactRat::parse("1.0000002").map_err(why)?;
        let shifted = number(&row, "highs_objective_decimal")?.mul(&shift);
        row["highs_objective_decimal"] = json!(shifted.round_half_even_decimal(12));
        let (_, comparisons) = self.campaign(step, &row)?;
        let off: Vec<&str> = comparisons
            .iter()
            .filter(|c| !c.within_tolerance)
            .map(|c| c.case_id.as_str())
            .collect();
        let refusal = (!off.is_empty()).then_some((FQUARRY_REF_439, FQUARRY_REF_439_EXIT));
        let found = off.join(", ");
        let shown = shown(None, &row["oracle_build"], &comparisons);
        Ok(finding(refusal, found, true, shown))
    }

    /// What the oracle program itself refuses. It says so on stderr and must not print a comparison.
    fn refused(&self, folder: &Path, words: &str) -> Result<Finding, String> {
        let (exit_code, stdout, stderr) = self.ask(folder, words)?;
        let said = String::from_utf8_lossy(&stderr);
        let code = said
            .split(' ')
            .next()
            .filter(|word| word.starts_with("FQUARRY-REF-"));
        let found = if stdout.is_empty() {
            "no comparison"
        } else {
            "a comparison"
        };
        Ok(Finding {
            exit_code,
            refusal_code: code.map(str::to_owned),
            found: found.to_owned(),
            holds: true,
            report: shown(None, &Value::Null, Value::Null),
        })
    }

    /// Part H with a lock file that names another version of one `fsci-*` crate.
    fn other_pin(&self) -> Result<Finding, String> {
        let lock = String::from_utf8(read(&self.tree.join(LOCK))?).map_err(|e| e.to_string())?;
        let pin = |version: &str| format!("name = \"fsci-stats\"\nversion = \"{version}\"");
        let folder = tempfile::tempdir().map_err(|e| e.to_string())?;
        let other = replace(&lock, &pin("0.5.1"), &pin("0.5.2"))?;
        fs::write(folder.path().join("Cargo.lock"), other).map_err(|e| e.to_string())?;
        let words = "part-h --int-fixtures . --plant-fixtures . --lock Cargo.lock";
        self.refused(folder.path(), words)
    }
}

impl Cases for IntNum {
    const MODE: &'static str = "int-num-001-m0-v2";

    fn names(&self) -> Vec<String> {
        let steps = |report: Result<&Value, String>| -> Vec<String> {
            let steps = report.map(|report| rows(report).iter().map(|row| text(row, "step_id")));
            steps.map_or(Vec::new(), |steps| {
                steps.flatten().map(str::to_owned).collect()
            })
        };
        let mut names = vec!["oracle-builds".to_owned()];
        for step in steps(self.part_h()) {
            names.extend(THREADS.map(|threads| format!("{step}-t{threads}")));
        }
        names.extend(
            steps(self.part_l())
                .iter()
                .map(|step| format!("{step}-highs")),
        );
        for part in PARTS {
            let of_part = format!("int-{part}-");
            let own = INT_NUM_001_STEP_IDS
                .iter()
                .filter(|step| step.starts_with(&of_part));
            names.extend(own.map(|step| (*step).to_owned()));
            names.push(format!("scipy-{part}"));
        }
        names.push(SERIAL.to_owned());
        names.extend(OWN_CONTROLS.map(str::to_owned));
        names.extend(ORACLE_CONTROLS.map(str::to_owned));
        names
    }

    fn run(&self, case: &str) -> Result<Finding, String> {
        if let Some((step, threads)) = case.rsplit_once("-t")
            && THREADS.contains(&threads)
        {
            return self.threads(step, threads);
        }
        if let Some(step) = case.strip_suffix("-highs") {
            return self.highs(step);
        }
        if let Some(part) = case.strip_prefix("scipy-") {
            return self.scipy_figures(part);
        }
        let none = shown(None, &Value::Null, Value::Null);
        let given = self.tree.join(GIVEN);
        if INT_NUM_001_STEP_IDS.contains(&case) {
            let report = run_case(&given, case).map_err(why)?;
            return Ok(finding(None, answer(&report)?, true, none));
        }
        if OWN_CONTROLS.contains(&case) {
            let report = run_control(&given, case).map_err(why)?;
            let refusal = report.observed_refusal_code.as_deref();
            let refusal = refusal.map(|code| (code, report.observed_exit_code));
            let holds = report.passed_as_expected;
            return Ok(finding(refusal, answer(&report)?, holds, none));
        }
        match case {
            "oracle-builds" => self.builds(),
            SERIAL => {
                let found = answer(&part_p_m0_serial_disposition())?;
                Ok(finding(None, found, true, none))
            }
            "mut-thread-16-digest" => self.altered_thread_digest(),
            "mut-lp-objective" => self.shifted_objective(),
            "ref-oracle-unavailable" => {
                let words = format!("scipy-diff --int-fixtures {GIVEN} --python no-python-here");
                self.refused(&self.tree, &words)
            }
            "ref-oracle-pin" => self.other_pin(),
            other => Err(format!("no case `{other}`")),
        }
    }
}

fn main() -> ExitCode {
    external_case::run(&["--pins"], |mut options: Options| {
        let dir = options.own.remove(0).into();
        IntNum {
            oracles: Shipped::open(options.tree.clone(), dir, &[ORACLES]),
            tree: options.tree,
            threads: OnceCell::new(),
            programs: OnceCell::new(),
            scipy: OnceCell::new(),
        }
    })
}
