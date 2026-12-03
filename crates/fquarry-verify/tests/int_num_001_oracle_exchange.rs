#![forbid(unsafe_code)]
//! End-to-end cross-closure oracle exchange verification for `INT-NUM-001` (`BD-021.15` / `fq-qe9`).
//!
//! Pure std-only, zero-float verification consuming ONLY cross-closure exchange artifacts produced
//! by the isolated dev-only `oracle/` closure (`fquarry-oracles`):
//! - `crates/fquarry-verify/fixtures/known_answers/int-num-001/h-rayon-roster.toml` (Part H, 50 cases x 3 threads)
//! - `oracle/fixtures/int-num-001/part-h-report.json` (Part H JCS report)
//! - `oracle/fixtures/int-num-001/part-l-highs-report.json` (Part L, 11 HiGHS LP cases + L-E one-sided checks)
//! - `oracle/fixtures/int-num-001/scipy-diff-report.json` (Parts Z, T, S, R, C, Q: 52 live SciPy cases)
//!
//! Zero producer or oracle crate dependencies enter `fquarry-verify`; all numerical comparisons
//! run through `fquarry_verify::known_answers::int_num` and `fquarry_verify::known_answers::plant`
//! over exact rationals (`ExactRat`) and canonical BLAKE3 `WireDigest`s.
//!
//! Every oracle-supplied metadata field (`plan_places`, `plan_printed`, `tolerance`, `step_id`,
//! `case_id`, residuals, and `max_error_decimal`) is cross-checked against pinned verifier
//! fixtures or independently computed exact/bracket references — never trusted from the oracle.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_verify::known_answers::int_num::{
    ExactRat, FQUARRY_REF_530, FQUARRY_REF_530_EXIT, FQUARRY_REF_531, FQUARRY_REF_531_EXIT,
    INT_NUM_001_GATE_ID, INT_NUM_001_STEP_IDS, NarrowFallbackDisposition, OracleClosureState,
    PINNED_INT_NUM_001_FIXTURES, check_oracle_closure_ready, compare_thread_digests,
    compare_within_tolerance, evaluate_fixture_str,
};
use fquarry_verify::known_answers::plant::{
    BigRat as PlantBigRat, CampaignLpCaseData, CampaignLpProblem, PlantCaseData,
    load_pinned_roster, solve_campaign_lp,
};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use serde::{Deserialize, Serialize};

const PINNED_FSCI_VERSION: &str = "0.5.1";
const PINNED_FSCI_COMMIT: &str = "3056a0dbf7649af593e1787547837eae1bd00edd";
const PINNED_HIGHS_ORACLE_BUILD: &str = "highs-crate=2.4.0+highs-sys=1.16.0+HiGHS=1.16.0";

const REQUIRED_PART_L_CASES: [(&str, &str); 11] = [
    ("L-A", "int-l-a"),
    ("L-B", "int-l-b"),
    ("L-C", "int-l-c"),
    ("L-D", "int-l-d"),
    ("L-E", "int-l-e"),
    ("L-D0", "int-l-d0"),
    ("L-D500", "int-l-d500"),
    ("L-E0", "int-l-e0"),
    ("L-E500", "int-l-e500"),
    ("L-E+", "int-l-e-plus"),
    ("L-E-", "int-l-e-minus"),
];

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize repo root")
}

fn oracle_exchange_dir() -> PathBuf {
    repo_root().join("oracle/fixtures/int-num-001")
}

fn h_rayon_roster_path() -> PathBuf {
    repo_root().join("crates/fquarry-verify/fixtures/known_answers/int-num-001/h-rayon-roster.toml")
}

fn flip_first_hex_nibble(digest: &WireDigest) -> WireDigest {
    let hex = digest.as_str();
    let replacement = if hex.starts_with('0') { '1' } else { '0' };
    let mutated = format!("{replacement}{}", &hex[1..]);
    WireDigest::parse_hex(&mutated).expect("mutated WireDigest must remain valid 64-hex")
}

fn unquote_toml_str(v: &str) -> Result<String, String> {
    let trimmed = v.trim();
    if !(trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2) {
        return Err(format!("expected quoted TOML string, got `{trimmed}`"));
    }
    Ok(trimmed[1..trimmed.len() - 1]
        .replace("\\\"", "\"")
        .replace("\\\\", "\\"))
}

fn parse_rat(raw: &str, label: &str) -> Result<ExactRat, String> {
    ExactRat::parse(raw).map_err(|e| format!("invalid exact rational for {label} (`{raw}`): {e:?}"))
}

fn require_nonneg_bounded(val: &ExactRat, bound: &ExactRat, label: &str) -> Result<(), String> {
    if val.is_negative() {
        return Err(format!(
            "{label} must be non-negative, got `{}`",
            val.to_canonical_string()
        ));
    }
    if val > bound {
        return Err(format!(
            "{label} `{}` exceeds bound `{}`",
            val.to_canonical_string(),
            bound.to_canonical_string()
        ));
    }
    Ok(())
}

fn plant_rat_to_exact_rat(r: &PlantBigRat) -> Result<ExactRat, String> {
    let v: serde_json::Value = serde_json::from_str(&r.to_canonical_json())
        .map_err(|e| format!("PlantBigRat canonical json error: {e}"))?;
    let num = v["num"]
        .as_str()
        .ok_or_else(|| "PlantBigRat missing num".to_string())?;
    let den = v["den"]
        .as_str()
        .ok_or_else(|| "PlantBigRat missing den".to_string())?;
    ExactRat::from_reduced_decimal_strings(num, den)
        .map_err(|e| format!("PlantBigRat exact rational parse error: {e:?}"))
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct ParsedRosterHeader {
    schema_version: String,
    gate_id: String,
    synthetic: bool,
    fsci_version: String,
    fsci_commit: String,
    target_triple: String,
    runner_host: String,
    case_count: usize,
    outputs_per_oracle_build: usize,
    matching_triples: usize,
    bitwise_thread_parity: bool,
    disposition: String,
    roster_digest: WireDigest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct PartHCaseRecord {
    case_id: String,
    step_id: String,
    part: String,
    fsci_crate: String,
    plan_printed: String,
    tolerance: String,
    value_decimal: String,
    thread_1_digest: WireDigest,
    thread_4_digest: WireDigest,
    thread_16_digest: WireDigest,
    triples_match: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct PartHReport {
    schema_version: String,
    gate_id: String,
    oracle_build: String,
    fsci_version: String,
    fsci_commit: String,
    target_triple: String,
    runner_host: String,
    case_count: usize,
    outputs_per_oracle_build: usize,
    observed_threads: [usize; 3],
    matching_triples: usize,
    bitwise_thread_parity: bool,
    disposition: String,
    cases: Vec<PartHCaseRecord>,
    roster_digest: WireDigest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ScipyCaseRecord {
    case_id: String,
    step_id: String,
    part: String,
    oracle_build: String,
    candidate_decimal: String,
    candidate_printed: String,
    plan_printed: String,
    plan_places: u32,
    tolerance_rational: String,
    tolerance_decimal: String,
    residual_decimal: String,
    within_tolerance: bool,
    rounds_to_plan_printed: bool,
    output_digest: WireDigest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct ScipyDiffReport {
    schema_version: String,
    gate_id: String,
    oracle_build: String,
    scipy_version: String,
    numpy_version: String,
    python_version: String,
    target_triple: String,
    runner_host: String,
    case_count: usize,
    owned_only_excluded: Vec<String>,
    all_passed: bool,
    max_error_decimal: String,
    cases: Vec<ScipyCaseRecord>,
    report_digest: WireDigest,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct HighsLpCaseRecord {
    case_id: String,
    step_id: String,
    source_fixture: String,
    oracle_build: String,
    status: String,
    highs_objective_decimal: String,
    owned_objective_rational: String,
    highs_t1_decimal: String,
    owned_t1_rational: String,
    highs_t2_decimal: String,
    owned_t2_rational: String,
    highs_pi_h_decimal: String,
    owned_pi_h_unique_rational: Option<String>,
    degenerate_dual_interval: Option<[String; 2]>,
    dual_check_passed: bool,
    primal_residual_decimal: String,
    dual_residual_decimal: String,
    complementarity_gap_decimal: String,
    objective_rel_err_decimal: String,
    primal_hours_abs_err_decimal: String,
    max_error_decimal: String,
    tolerance_decimal: String,
    passed: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct PartLHighsReport {
    schema_version: String,
    gate_id: String,
    oracle_build: String,
    target_triple: String,
    runner_host: String,
    tolerance_decimal: String,
    case_count: usize,
    all_passed: bool,
    max_error_decimal: String,
    degenerate_le_one_sided_plus_diff_decimal: String,
    degenerate_le_one_sided_minus_diff_decimal: String,
    degenerate_le_one_sided_passed: bool,
    cases: Vec<HighsLpCaseRecord>,
    report_digest: WireDigest,
}

fn parse_h_rayon_roster_str(
    raw: &str,
) -> Result<(ParsedRosterHeader, Vec<PartHCaseRecord>), String> {
    let mut header: BTreeMap<String, String> = BTreeMap::new();
    let mut blocks: Vec<BTreeMap<String, String>> = Vec::new();
    let mut current: Option<BTreeMap<String, String>> = None;

    for line in raw.lines() {
        let t = line.trim();
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t == "[[cases]]" {
            if let Some(prev) = current.take() {
                blocks.push(prev);
            }
            current = Some(BTreeMap::new());
            continue;
        }
        let (k, v) = t
            .split_once('=')
            .ok_or_else(|| format!("expected key=value line in roster, got `{t}`"))?;
        let key = k.trim().to_string();
        let val = v.trim().to_string();
        if let Some(block) = current.as_mut() {
            block.insert(key, val);
        } else {
            header.insert(key, val);
        }
    }
    if let Some(last) = current.take() {
        blocks.push(last);
    }

    let req_h = |k: &str| -> Result<&str, String> {
        header
            .get(k)
            .map(String::as_str)
            .ok_or_else(|| format!("missing header key `{k}` in h-rayon-roster.toml"))
    };

    if req_h("observed_threads")? != "[1, 4, 16]" {
        return Err(format!(
            "unexpected observed_threads `{}`",
            req_h("observed_threads")?
        ));
    }
    let parsed_header = ParsedRosterHeader {
        schema_version: unquote_toml_str(req_h("schema_version")?)?,
        gate_id: unquote_toml_str(req_h("gate_id")?)?,
        synthetic: req_h("synthetic")?
            .parse()
            .map_err(|e| format!("invalid synthetic bool: {e}"))?,
        fsci_version: unquote_toml_str(req_h("fsci_version")?)?,
        fsci_commit: unquote_toml_str(req_h("fsci_commit")?)?,
        target_triple: unquote_toml_str(req_h("target_triple")?)?,
        runner_host: unquote_toml_str(req_h("runner_host")?)?,
        case_count: req_h("case_count")?
            .parse()
            .map_err(|e| format!("invalid case_count: {e}"))?,
        outputs_per_oracle_build: req_h("outputs_per_oracle_build")?
            .parse()
            .map_err(|e| format!("invalid outputs_per_oracle_build: {e}"))?,
        matching_triples: req_h("matching_triples")?
            .parse()
            .map_err(|e| format!("invalid matching_triples: {e}"))?,
        bitwise_thread_parity: req_h("bitwise_thread_parity")?
            .parse()
            .map_err(|e| format!("invalid bitwise_thread_parity: {e}"))?,
        disposition: unquote_toml_str(req_h("disposition")?)?,
        roster_digest: WireDigest::parse_hex(&unquote_toml_str(req_h("roster_digest")?)?)
            .map_err(|e| format!("invalid roster_digest: {e}"))?,
    };

    let mut cases = Vec::with_capacity(blocks.len());
    for b in blocks {
        let req = |k: &str| -> Result<&str, String> {
            b.get(k)
                .map(String::as_str)
                .ok_or_else(|| format!("missing case key `{k}` in h-rayon-roster.toml"))
        };
        cases.push(PartHCaseRecord {
            case_id: unquote_toml_str(req("case_id")?)?,
            step_id: unquote_toml_str(req("step_id")?)?,
            part: unquote_toml_str(req("part")?)?,
            fsci_crate: unquote_toml_str(req("fsci_crate")?)?,
            plan_printed: unquote_toml_str(req("plan_printed")?)?,
            tolerance: unquote_toml_str(req("tolerance")?)?,
            value_decimal: unquote_toml_str(req("value_decimal")?)?,
            thread_1_digest: WireDigest::parse_hex(&unquote_toml_str(req("thread_1_digest")?)?)
                .map_err(|e| format!("invalid thread_1_digest: {e}"))?,
            thread_4_digest: WireDigest::parse_hex(&unquote_toml_str(req("thread_4_digest")?)?)
                .map_err(|e| format!("invalid thread_4_digest: {e}"))?,
            thread_16_digest: WireDigest::parse_hex(&unquote_toml_str(req("thread_16_digest")?)?)
                .map_err(|e| format!("invalid thread_16_digest: {e}"))?,
            triples_match: req("triples_match")?
                .parse()
                .map_err(|e| format!("invalid triples_match: {e}"))?,
        });
    }

    Ok((parsed_header, cases))
}

/// Extract `(section, key) -> raw value` from a simple INT-NUM-001 fixture TOML without a `toml`
/// crate dependency (keeps `fquarry-verify/Cargo.toml` unchanged).
fn extract_fixture_kv(raw: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut section = String::new();
    let mut in_multiline = false;
    for line in raw.lines() {
        let t = line.trim();
        if in_multiline {
            if t.contains("\"\"\"") {
                in_multiline = false;
            }
            continue;
        }
        if t.is_empty() || t.starts_with('#') {
            continue;
        }
        if t.starts_with('[') && t.ends_with(']') {
            section = t[1..t.len() - 1].trim().to_string();
            continue;
        }
        if let Some((k, v)) = t.split_once('=') {
            let val = v.trim();
            if let Some(rest) = val.strip_prefix("\"\"\"") {
                if !rest.contains("\"\"\"") {
                    in_multiline = true;
                }
                continue;
            }
            let full_key = if section.is_empty() {
                k.trim().to_string()
            } else {
                format!("{section}.{}", k.trim())
            };
            out.insert(full_key, val.to_string());
        }
    }
    out
}

/// Pinned verifier fixture metadata read strictly from `PINNED_INT_NUM_001_FIXTURES`.
struct PinnedIntFixtureMeta {
    plan_places: u32,
    plan_printed: String,
    tolerance: ExactRat,
    comparison_class: String,
    verifier_computed_values: BTreeMap<String, String>,
    kv: BTreeMap<String, String>,
}

fn load_pinned_int_fixture_meta(
    step_id: &str,
    expected_case_id: &str,
    expected_part: &str,
    fixture_raw: &str,
) -> Result<PinnedIntFixtureMeta, String> {
    let verifier_report = evaluate_fixture_str(fixture_raw)
        .map_err(|e| format!("verifier evaluate_fixture_str failed on `{step_id}`: {e:?}"))?;
    if verifier_report.step_id != step_id {
        return Err(format!(
            "fixture step_id `{}` != record step_id `{step_id}`",
            verifier_report.step_id
        ));
    }
    if verifier_report.case_id != expected_case_id {
        return Err(format!(
            "fixture case_id `{}` != record case_id `{expected_case_id}` on `{step_id}`",
            verifier_report.case_id
        ));
    }
    if verifier_report.part != expected_part {
        return Err(format!(
            "fixture part `{}` != record part `{expected_part}` on `{step_id}`",
            verifier_report.part
        ));
    }
    let kv = extract_fixture_kv(fixture_raw);
    let plan_places: u32 = kv
        .get("expected.plan_places")
        .ok_or_else(|| format!("missing expected.plan_places in fixture `{step_id}`"))?
        .trim()
        .parse()
        .map_err(|e| format!("invalid expected.plan_places in fixture `{step_id}`: {e}"))?;
    let plan_printed = unquote_toml_str(
        kv.get("expected.plan_printed")
            .ok_or_else(|| format!("missing expected.plan_printed in fixture `{step_id}`"))?,
    )?;
    let tolerance_str = unquote_toml_str(
        kv.get("expected.tolerance")
            .ok_or_else(|| format!("missing expected.tolerance in fixture `{step_id}`"))?,
    )?;
    let tolerance = parse_rat(&tolerance_str, &format!("{step_id}:expected.tolerance"))?;
    Ok(PinnedIntFixtureMeta {
        plan_places,
        plan_printed,
        tolerance,
        comparison_class: verifier_report.comparison_class,
        verifier_computed_values: verifier_report.computed_values,
        kv,
    })
}

/// Compare an oracle candidate decimal strictly against the pinned verifier fixture's exact
/// integer, exact rational (18-dp triangle-inequality certified), or certified bracket reference.
///
/// Returns `(comparison_class, verifier_exact_residual_upper_bound)` using ONLY pinned fixture
/// `plan_places`, `plan_printed`, and `tolerance`.
fn verify_candidate_against_pinned_int_fixture(
    step_id: &str,
    case_id: &str,
    oracle_build: &str,
    candidate_decimal: &str,
    meta: &PinnedIntFixtureMeta,
) -> Result<ExactRat, String> {
    if candidate_decimal.contains(['e', 'E']) {
        return Err(format!(
            "oracle candidate `{candidate_decimal}` on `{step_id}` must not use scientific notation"
        ));
    }
    let candidate = parse_rat(candidate_decimal, &format!("{step_id}:candidate_decimal"))?;
    let r18_eps = parse_rat("5/10000000000000000000", "r18_eps")?;

    match meta.comparison_class.as_str() {
        "exact_integer" => {
            let cutoff_str = meta
                .verifier_computed_values
                .get("cutoff")
                .ok_or_else(|| format!("missing cutoff in verifier report for `{step_id}`"))?;
            if cutoff_str != &meta.plan_printed {
                return Err(format!(
                    "verifier cutoff `{cutoff_str}` != fixture plan_printed `{}` on `{step_id}`",
                    meta.plan_printed
                ));
            }
            let owned = parse_rat(cutoff_str, &format!("{step_id}:cutoff"))?;
            let cmp = compare_within_tolerance(
                case_id,
                oracle_build,
                &owned,
                &candidate,
                &meta.tolerance,
                meta.plan_places,
            )
            .map_err(|e| format!("compare_within_tolerance failed on `{step_id}`: {e:?}"))?;
            if !cmp.within_tolerance {
                return Err(format!(
                    "exact_integer mismatch on `{step_id}`: residual `{}` > tol `{}`",
                    cmp.residual_exact,
                    meta.tolerance.to_canonical_string()
                ));
            }
            if cmp.residual_exact != "0/1" {
                return Err(format!(
                    "exact_integer residual must be 0/1 on `{step_id}`, got `{}`",
                    cmp.residual_exact
                ));
            }
            if !cmp.rounds_to_same_printed || cmp.owned_printed != meta.plan_printed {
                return Err(format!(
                    "exact_integer printed mismatch on `{step_id}`: owned=`{}`, candidate=`{}`, fixture=`{}`",
                    cmp.owned_printed, cmp.candidate_printed, meta.plan_printed
                ));
            }
            Ok(ExactRat::zero())
        }
        "exact_rational" => {
            let verifier_printed = meta
                .verifier_computed_values
                .get("computed_plan_printed")
                .ok_or_else(|| format!("missing computed_plan_printed on `{step_id}`"))?;
            if verifier_printed != &meta.plan_printed {
                return Err(format!(
                    "verifier computed_plan_printed `{verifier_printed}` != fixture `{}` on `{step_id}`",
                    meta.plan_printed
                ));
            }
            let exact_num = unquote_toml_str(
                meta.kv
                    .get("expected.exact_num")
                    .ok_or_else(|| format!("missing expected.exact_num on `{step_id}`"))?,
            )?;
            let exact_den = unquote_toml_str(
                meta.kv
                    .get("expected.exact_den")
                    .ok_or_else(|| format!("missing expected.exact_den on `{step_id}`"))?,
            )?;
            let owned = ExactRat::from_reduced_decimal_strings(&exact_num, &exact_den)
                .map_err(|e| format!("parse exact_num/exact_den on `{step_id}`: {e:?}"))?;

            // Certify 18-dp proxy `r18` encloses `owned` within `5e-19` using cross-multiplication
            // only, then compare against strictly tightened tolerance `fixture_tol - 5e-19`.
            let r18_str = owned.round_half_even_decimal(18);
            let r18 = parse_rat(&r18_str, &format!("{step_id}:r18"))?;
            let lo = r18.sub(&r18_eps);
            let hi = r18.add(&r18_eps);
            if !(lo <= owned && owned <= hi) {
                return Err(format!("certified 18-dp envelope failed on `{step_id}`"));
            }
            let tightened_tol = meta.tolerance.sub(&r18_eps);
            if tightened_tol.is_negative() {
                return Err(format!(
                    "fixture tolerance `{}` smaller than 5e-19 proxy envelope on `{step_id}`",
                    meta.tolerance.to_canonical_string()
                ));
            }
            let cmp = compare_within_tolerance(
                case_id,
                oracle_build,
                &r18,
                &candidate,
                &tightened_tol,
                meta.plan_places,
            )
            .map_err(|e| format!("compare_within_tolerance failed on `{step_id}`: {e:?}"))?;
            if !cmp.within_tolerance {
                return Err(format!(
                    "candidate `{candidate_decimal}` outside exact rational tolerance `{}` on `{step_id}` (residual={})",
                    meta.tolerance.to_canonical_string(),
                    cmp.residual_exact
                ));
            }
            if !cmp.rounds_to_same_printed || cmp.owned_printed != meta.plan_printed {
                return Err(format!(
                    "exact_rational printed mismatch at {} dp on `{step_id}`: owned=`{}`, candidate=`{}`, fixture=`{}`",
                    meta.plan_places, cmp.owned_printed, cmp.candidate_printed, meta.plan_printed
                ));
            }
            let owned_exact_printed = owned.round_half_even_decimal(meta.plan_places);
            if owned_exact_printed != meta.plan_printed
                || owned_exact_printed != cmp.candidate_printed
            {
                return Err(format!(
                    "unrounded owned exact printed `{owned_exact_printed}` != fixture `{}` / candidate `{}` on `{step_id}`",
                    meta.plan_printed, cmp.candidate_printed
                ));
            }
            let r18_res = parse_rat(&cmp.residual_exact, &format!("{step_id}:r18_res"))?;
            Ok(r18_res.add(&r18_eps))
        }
        "certified_rational_bracket" => {
            let verifier_printed = meta
                .verifier_computed_values
                .get("certified_plan_printed")
                .ok_or_else(|| format!("missing certified_plan_printed on `{step_id}`"))?;
            if verifier_printed != &meta.plan_printed {
                return Err(format!(
                    "verifier certified_plan_printed `{verifier_printed}` != fixture `{}` on `{step_id}`",
                    meta.plan_printed
                ));
            }
            let lower = parse_rat(
                meta.verifier_computed_values
                    .get("bracket_lower")
                    .ok_or_else(|| format!("missing bracket_lower on `{step_id}`"))?,
                &format!("{step_id}:bracket_lower"),
            )?;
            let upper = parse_rat(
                meta.verifier_computed_values
                    .get("bracket_upper")
                    .ok_or_else(|| format!("missing bracket_upper on `{step_id}`"))?,
                &format!("{step_id}:bracket_upper"),
            )?;
            let cmp_lo = compare_within_tolerance(
                case_id,
                oracle_build,
                &lower,
                &candidate,
                &meta.tolerance,
                meta.plan_places,
            )
            .map_err(|e| format!("compare_within_tolerance(lower) failed on `{step_id}`: {e:?}"))?;
            let cmp_hi = compare_within_tolerance(
                case_id,
                oracle_build,
                &upper,
                &candidate,
                &meta.tolerance,
                meta.plan_places,
            )
            .map_err(|e| format!("compare_within_tolerance(upper) failed on `{step_id}`: {e:?}"))?;
            if !(cmp_lo.within_tolerance && cmp_hi.within_tolerance) {
                return Err(format!(
                    "candidate `{candidate_decimal}` outside certified bracket tolerance `{}` on `{step_id}`",
                    meta.tolerance.to_canonical_string()
                ));
            }
            if !(cmp_lo.rounds_to_same_printed
                && cmp_hi.rounds_to_same_printed
                && cmp_lo.owned_printed == meta.plan_printed
                && cmp_hi.owned_printed == meta.plan_printed)
            {
                return Err(format!(
                    "certified_rational_bracket printed mismatch at {} dp on `{step_id}`: lo=`{}`, hi=`{}`, cand=`{}`, fixture=`{}`",
                    meta.plan_places,
                    cmp_lo.owned_printed,
                    cmp_hi.owned_printed,
                    cmp_lo.candidate_printed,
                    meta.plan_printed
                ));
            }
            let res_lo = parse_rat(&cmp_lo.residual_exact, &format!("{step_id}:res_lo"))?;
            let res_hi = parse_rat(&cmp_hi.residual_exact, &format!("{step_id}:res_hi"))?;
            Ok(if res_lo >= res_hi { res_lo } else { res_hi })
        }
        other => Err(format!(
            "unexpected comparison_class `{other}` on `{step_id}`"
        )),
    }
}

fn load_plant_lp_map() -> Result<BTreeMap<String, CampaignLpCaseData>, String> {
    let plant_roster =
        load_pinned_roster().map_err(|e| format!("load GATE-PLANT-01 pinned roster: {e:?}"))?;
    let mut lp_by_case_id: BTreeMap<String, CampaignLpCaseData> = BTreeMap::new();
    for fixture in plant_roster {
        if let PlantCaseData::CampaignLp(lp_data) = fixture.data {
            let short_id = match fixture.case_id.as_str() {
                "PLANT-LP-A" => "L-A",
                "PLANT-LP-B" => "L-B",
                "PLANT-LP-C" => "L-C",
                "PLANT-LP-D" => "L-D",
                "PLANT-LP-E" => "L-E",
                other => return Err(format!("unexpected plant LP case_id `{other}`")),
            };
            if lp_by_case_id
                .insert(short_id.to_string(), *lp_data)
                .is_some()
            {
                return Err(format!("duplicate plant LP case `{short_id}` in roster"));
            }
        }
    }
    if lp_by_case_id.len() != 5 {
        return Err(format!(
            "expected 5 base plant LP cases (L-A..L-E), found {}",
            lp_by_case_id.len()
        ));
    }
    Ok(lp_by_case_id)
}

fn build_part_l_problem_and_dual(
    case_id: &str,
    lp_by_case_id: &BTreeMap<String, CampaignLpCaseData>,
) -> Result<(CampaignLpProblem, Option<ExactRat>, bool), String> {
    match case_id {
        "L-A" | "L-B" | "L-C" | "L-D" => {
            let d = lp_by_case_id
                .get(case_id)
                .ok_or_else(|| format!("missing base LP case `{case_id}`"))?;
            if d.expected_pi_h_is_degenerate || d.expected_pi_h_plus != d.expected_pi_h_minus {
                return Err(format!("expected unique pi_H on `{case_id}`"));
            }
            Ok((
                d.problem.clone(),
                Some(plant_rat_to_exact_rat(&d.expected_pi_h_plus)?),
                false,
            ))
        }
        "L-E" => {
            let d = lp_by_case_id
                .get("L-E")
                .ok_or_else(|| "missing L-E".to_string())?;
            if !d.expected_pi_h_is_degenerate {
                return Err("expected degenerate pi_H on L-E".to_string());
            }
            Ok((d.problem.clone(), None, true))
        }
        "L-D0" | "L-D500" => {
            let d = lp_by_case_id
                .get("L-D")
                .ok_or_else(|| "missing L-D".to_string())?;
            let target_cost = if case_id == "L-D0" {
                PlantBigRat::from_int(0)
            } else {
                PlantBigRat::from_int(500)
            };
            let mut p = d.problem.clone();
            p.overflow_costs_usd_per_st = [
                target_cost.clone(),
                target_cost.clone(),
                target_cost.clone(),
                target_cost,
            ];
            Ok((p, None, false))
        }
        "L-E0" | "L-E500" => {
            let d = lp_by_case_id
                .get("L-E")
                .ok_or_else(|| "missing L-E".to_string())?;
            let target_cost = if case_id == "L-E0" {
                PlantBigRat::from_int(0)
            } else {
                PlantBigRat::from_int(500)
            };
            let mut p = d.problem.clone();
            p.overflow_costs_usd_per_st = [
                target_cost.clone(),
                target_cost.clone(),
                target_cost.clone(),
                target_cost,
            ];
            Ok((p, None, false))
        }
        "L-E+" => {
            let d = lp_by_case_id
                .get("L-E")
                .ok_or_else(|| "missing L-E".to_string())?;
            let mut p = d.problem.clone();
            p.hours_limit = PlantBigRat::from_int(2001);
            Ok((p, Some(ExactRat::zero()), false))
        }
        "L-E-" => {
            let d = lp_by_case_id
                .get("L-E")
                .ok_or_else(|| "missing L-E".to_string())?;
            let mut p = d.problem.clone();
            p.hours_limit = PlantBigRat::from_int(1999);
            Ok((p, Some(parse_rat("1950", "L-E- pi_H")?), false))
        }
        other => Err(format!("unexpected Part L case_id `{other}`")),
    }
}

#[derive(Debug)]
struct PartHVerifiedSummary {
    roster_digest: WireDigest,
    cases: Vec<PartHCaseRecord>,
}

/// Strictly verify `h-rayon-roster.toml` and `part-h-report.json` against pinned verifier
/// fixtures, owned `int_num` / `plant` exact references, and `(1, 4, 16)`-thread BLAKE3 parity.
fn verify_part_h_exchange(
    roster_raw: &str,
    part_h_raw: &str,
) -> Result<PartHVerifiedSummary, String> {
    let (header, roster_cases) = parse_h_rayon_roster_str(roster_raw)?;
    if header.schema_version != "fquarry.int_num_001.h_rayon_roster.v1" {
        return Err(format!(
            "unexpected roster schema `{}`",
            header.schema_version
        ));
    }
    if header.gate_id != INT_NUM_001_GATE_ID {
        return Err(format!("unexpected roster gate_id `{}`", header.gate_id));
    }
    if !header.synthetic {
        return Err("H-RAYON roster must declare synthetic = true".to_string());
    }
    if header.fsci_version != PINNED_FSCI_VERSION || header.fsci_commit != PINNED_FSCI_COMMIT {
        return Err(format!(
            "Part H fsci pin mismatch: {}@{}",
            header.fsci_version, header.fsci_commit
        ));
    }
    if header.case_count != 50
        || header.outputs_per_oracle_build != 150
        || header.matching_triples != 50
        || !header.bitwise_thread_parity
        || header.disposition != "BitwiseThreadParityConfirmed"
        || header.target_triple.trim().is_empty()
        || header.runner_host.trim().is_empty()
        || roster_cases.len() != 50
    {
        return Err("Part H roster header counts/disposition invalid".to_string());
    }

    let part_h_val: serde_json::Value =
        serde_json::from_str(part_h_raw).map_err(|e| format!("parse part-h JSON value: {e}"))?;
    let part_h: PartHReport =
        serde_json::from_str(part_h_raw).map_err(|e| format!("parse part-h JSON: {e}"))?;
    if part_h.schema_version != "fquarry.int_num_001.part_h_report.v1"
        || part_h.gate_id != INT_NUM_001_GATE_ID
        || !part_h.oracle_build.contains(PINNED_FSCI_COMMIT)
        || part_h.fsci_version != PINNED_FSCI_VERSION
        || part_h.fsci_commit != PINNED_FSCI_COMMIT
        || part_h.target_triple != header.target_triple
        || part_h.runner_host != header.runner_host
        || part_h.observed_threads != [1, 4, 16]
        || part_h.case_count != 50
        || part_h.outputs_per_oracle_build != 150
        || part_h.matching_triples != header.matching_triples
        || part_h.bitwise_thread_parity != header.bitwise_thread_parity
        || part_h.disposition != header.disposition
        || part_h.cases != roster_cases
        || part_h.roster_digest != header.roster_digest
    {
        return Err("Part H JSON report disagrees with h-rayon-roster.toml".to_string());
    }

    // Independently verify JCS roster digest over the unmodified 50-case JSON payload.
    let roster_jcs = to_jcs_bytes(&part_h_val["cases"], VERIFY_BUDGET)
        .map_err(|e| format!("JCS encode Part H cases: {e}"))?;
    if blake3_wire_digest(&roster_jcs) != header.roster_digest {
        return Err("Part H roster_digest mismatch".to_string());
    }

    let owned_int_steps: BTreeSet<&str> = INT_NUM_001_STEP_IDS
        .iter()
        .copied()
        .filter(|s| *s != "int-r-00")
        .collect();
    let fixtures_by_step: BTreeMap<&str, &str> =
        PINNED_INT_NUM_001_FIXTURES.iter().copied().collect();
    let part_l_by_step: BTreeMap<&str, &str> = REQUIRED_PART_L_CASES
        .iter()
        .map(|(cid, sid)| (*sid, *cid))
        .collect();
    let lp_by_case_id = load_plant_lp_map()?;
    let rel_tol = parse_rat("1/10000000", "G-PLANT-2 1e-7")?;
    let one = ExactRat::one();

    let mut unique_steps: BTreeSet<String> = BTreeSet::new();
    let mut seen_part_l_steps: BTreeSet<String> = BTreeSet::new();
    let mut part_counts: BTreeMap<String, usize> = BTreeMap::new();

    for rec in &roster_cases {
        if !unique_steps.insert(rec.step_id.clone()) {
            return Err(format!(
                "duplicate step_id `{}` in Part H roster",
                rec.step_id
            ));
        }
        if rec.step_id == "int-r-00" {
            return Err(
                "int-r-00 is owned-only and must be excluded from Part H roster".to_string(),
            );
        }
        if rec.fsci_crate != "fsci-opt" && rec.fsci_crate != "fsci-stats" {
            return Err(format!(
                "unexpected fsci_crate `{}` on `{}`",
                rec.fsci_crate, rec.step_id
            ));
        }
        if !rec.triples_match {
            return Err(format!("triples_match=false on `{}`", rec.step_id));
        }
        let triple = compare_thread_digests(
            &rec.case_id,
            rec.thread_1_digest.clone(),
            rec.thread_4_digest.clone(),
            rec.thread_16_digest.clone(),
        );
        if !triple.all_match
            || triple.disposition != NarrowFallbackDisposition::BitwiseThreadParityConfirmed
        {
            return Err(format!("thread triple parity failed on `{}`", rec.case_id));
        }

        // Hole 4: verify step_id membership against owned pool (INT_NUM_001_STEP_IDS \ {int-r-00}
        // plus the 11 Part L step IDs), cross-check plan_printed/tolerance against fixtures, and
        // verify value_decimal against owned int_num/plant references via compare_within_tolerance.
        if let Some(&expected_case_id) = part_l_by_step.get(rec.step_id.as_str()) {
            if rec.part != "L" || rec.case_id != expected_case_id {
                return Err(format!(
                    "Part H Part-L metadata mismatch on `{}` (part=`{}`, case_id=`{}`)",
                    rec.step_id, rec.part, rec.case_id
                ));
            }
            seen_part_l_steps.insert(rec.step_id.clone());
            let rec_tol = parse_rat(&rec.tolerance, &format!("{}:tolerance", rec.step_id))?;
            if !rec_tol.eq_exact(&rel_tol) {
                return Err(format!(
                    "Part H L tolerance `{}` != 1/10000000 on `{}`",
                    rec.tolerance, rec.step_id
                ));
            }
            let (prob, _, _) = build_part_l_problem_and_dual(expected_case_id, &lp_by_case_id)?;
            let exact_sol = solve_campaign_lp(&prob)
                .map_err(|e| format!("exact plant simplex failed on `{}`: {e:?}", rec.case_id))?;
            let exact_obj = plant_rat_to_exact_rat(&exact_sol.witness.objective_usd)?;
            let expected_printed = exact_obj.round_half_even_decimal(2);
            if rec.plan_printed != expected_printed {
                return Err(format!(
                    "Part H L plan_printed `{}` != exact 2-dp `{expected_printed}` on `{}`",
                    rec.plan_printed, rec.case_id
                ));
            }
            let cand = parse_rat(
                &rec.value_decimal,
                &format!("{}:value_decimal", rec.step_id),
            )?;
            let obj_scale = if exact_obj.abs() > one {
                exact_obj.abs()
            } else {
                one.clone()
            };
            let obj_abs_tol = rel_tol.mul(&obj_scale);
            let cmp = compare_within_tolerance(
                &rec.case_id,
                &part_h.oracle_build,
                &exact_obj,
                &cand,
                &obj_abs_tol,
                2,
            )
            .map_err(|e| {
                format!(
                    "compare_within_tolerance failed on `{}`: {e:?}",
                    rec.case_id
                )
            })?;
            if !cmp.within_tolerance || !cmp.rounds_to_same_printed {
                return Err(format!(
                    "Part H L value `{}` failed owned check on `{}` (owned=`{}`, cand_printed=`{}`)",
                    rec.value_decimal, rec.case_id, cmp.owned_printed, cmp.candidate_printed
                ));
            }
        } else if owned_int_steps.contains(rec.step_id.as_str()) {
            let fixture_raw = fixtures_by_step
                .get(rec.step_id.as_str())
                .ok_or_else(|| format!("missing pinned fixture for Part H `{}`", rec.step_id))?;
            let meta =
                load_pinned_int_fixture_meta(&rec.step_id, &rec.case_id, &rec.part, fixture_raw)?;
            if rec.plan_printed != meta.plan_printed {
                return Err(format!(
                    "Part H plan_printed `{}` != fixture `{}` on `{}`",
                    rec.plan_printed, meta.plan_printed, rec.step_id
                ));
            }
            let rec_tol = parse_rat(&rec.tolerance, &format!("{}:tolerance", rec.step_id))?;
            if !rec_tol.eq_exact(&meta.tolerance) {
                return Err(format!(
                    "Part H tolerance `{}` != fixture `{}` on `{}`",
                    rec.tolerance,
                    meta.tolerance.to_canonical_string(),
                    rec.step_id
                ));
            }
            let residual = verify_candidate_against_pinned_int_fixture(
                &rec.step_id,
                &rec.case_id,
                &part_h.oracle_build,
                &rec.value_decimal,
                &meta,
            )?;
            require_nonneg_bounded(
                &residual,
                &meta.tolerance,
                &format!("Part H verifier residual on `{}`", rec.step_id),
            )?;
        } else {
            return Err(format!(
                "Part H step_id `{}` is not a member of owned (INT_NUM_001_STEP_IDS \\ {{int-r-00}}) U Part L",
                rec.step_id
            ));
        }

        *part_counts.entry(rec.part.clone()).or_insert(0) += 1;
    }

    let expected_part_l_steps: BTreeSet<String> = REQUIRED_PART_L_CASES
        .iter()
        .map(|(_, sid)| (*sid).to_string())
        .collect();
    if seen_part_l_steps != expected_part_l_steps {
        return Err(format!(
            "Part H missing required Part L steps: expected 11, got {}",
            seen_part_l_steps.len()
        ));
    }
    if part_counts.get("L").copied() != Some(11)
        || part_counts.get("Z").copied() != Some(8)
        || part_counts.get("T").copied() != Some(7)
        || part_counts.get("S").copied() != Some(6)
        || part_counts.get("R").copied() != Some(3)
        || part_counts.get("C").copied() != Some(6)
        || part_counts.get("Q").copied() != Some(9)
    {
        return Err(format!("unexpected Part H family counts: {part_counts:?}"));
    }

    Ok(PartHVerifiedSummary {
        roster_digest: header.roster_digest,
        cases: roster_cases,
    })
}

#[derive(Debug)]
struct ScipyVerifiedSummary {
    verifier_max_exact_residual: ExactRat,
    reported_max_error: ExactRat,
}

/// Strictly verify `scipy-diff-report.json` against all 53 pinned verifier fixtures (52 SciPy +
/// 1 owned-only `int-r-00`), pinning `plan_places`/`plan_printed`/`tolerance` to the fixtures and
/// checking every oracle-reported residual/max-error field plus independent verifier residuals.
fn verify_scipy_exchange(scipy_raw: &str) -> Result<ScipyVerifiedSummary, String> {
    let raw_val: serde_json::Value =
        serde_json::from_str(scipy_raw).map_err(|e| format!("parse scipy JSON value: {e}"))?;
    let report: ScipyDiffReport =
        serde_json::from_str(scipy_raw).map_err(|e| format!("parse scipy JSON: {e}"))?;

    if report.schema_version != "fquarry.int_num_001.scipy_diff_report.v1"
        || report.gate_id != INT_NUM_001_GATE_ID
        || report.case_count != 52
        || report.cases.len() != 52
        || !report.all_passed
        || report.scipy_version.trim().is_empty()
        || report.numpy_version.trim().is_empty()
        || report.python_version.trim().is_empty()
        || report.oracle_build.trim().is_empty()
        || report.target_triple.trim().is_empty()
        || report.runner_host.trim().is_empty()
    {
        return Err("SciPy report header metadata invalid".to_string());
    }

    // Independently recompute canonical JCS report_digest over the unmodified 52 SciPy records.
    let digest_payload = serde_json::json!({
        "schema_version": &report.schema_version,
        "gate_id": &report.gate_id,
        "oracle_build": &report.oracle_build,
        "target_triple": &report.target_triple,
        "runner_host": &report.runner_host,
        "case_count": report.case_count,
        "cases": &raw_val["cases"],
    });
    let report_jcs = to_jcs_bytes(&digest_payload, VERIFY_BUDGET)
        .map_err(|e| format!("JCS encode SciPy summary: {e}"))?;
    if blake3_wire_digest(&report_jcs) != report.report_digest {
        return Err("SciPy report_digest mismatch".to_string());
    }

    // Hole 2: verify owned_only_excluded uniqueness and exact expected set (`int-r-00`).
    let mut excluded: BTreeSet<String> = BTreeSet::new();
    for ex in &report.owned_only_excluded {
        if !excluded.insert(ex.clone()) {
            return Err(format!("duplicate owned_only_excluded entry `{ex}`"));
        }
    }
    let expected_excluded: BTreeSet<String> = BTreeSet::from(["int-r-00".to_string()]);
    if excluded != expected_excluded {
        return Err(format!(
            "unexpected owned_only_excluded set: {excluded:?} != {expected_excluded:?}"
        ));
    }

    let fixtures_by_step: BTreeMap<&str, &str> =
        PINNED_INT_NUM_001_FIXTURES.iter().copied().collect();

    let mut visited: BTreeSet<String> = BTreeSet::new();
    let mut checked_exact_count = 0usize;
    let mut checked_cutoff_count = 0usize;
    let mut checked_bracket_count = 0usize;
    let mut max_reported_case_residual = ExactRat::zero();
    let mut verifier_max_exact_residual = ExactRat::zero();
    let mut verifier_max_exact_rational_residual = ExactRat::zero();

    for rec in &report.cases {
        // Hole 2: refuse duplicate step_id and overlap with owned_only_excluded.
        if !visited.insert(rec.step_id.clone()) {
            return Err(format!("duplicate SciPy step_id `{}`", rec.step_id));
        }
        if excluded.contains(&rec.step_id) {
            return Err(format!(
                "SciPy step_id `{}` overlaps owned_only_excluded",
                rec.step_id
            ));
        }
        if !rec.within_tolerance || !rec.rounds_to_plan_printed {
            return Err(format!(
                "SciPy case `{}` reported failure flags",
                rec.step_id
            ));
        }
        if rec.output_digest.as_str().is_empty() {
            return Err(format!("empty output_digest on `{}`", rec.step_id));
        }

        let fixture_raw = fixtures_by_step
            .get(rec.step_id.as_str())
            .ok_or_else(|| format!("missing pinned verifier fixture for `{}`", rec.step_id))?;
        let meta =
            load_pinned_int_fixture_meta(&rec.step_id, &rec.case_id, &rec.part, fixture_raw)?;

        // Hole 1: pin plan_places and plan_printed strictly to the verifier fixture.
        if rec.plan_places != meta.plan_places {
            return Err(format!(
                "SciPy plan_places `{}` != fixture `{}` on `{}`",
                rec.plan_places, meta.plan_places, rec.step_id
            ));
        }
        if rec.plan_printed != meta.plan_printed {
            return Err(format!(
                "SciPy plan_printed `{}` != fixture `{}` on `{}`",
                rec.plan_printed, meta.plan_printed, rec.step_id
            ));
        }
        if rec.candidate_printed != meta.plan_printed {
            return Err(format!(
                "SciPy candidate_printed `{}` != fixture `{}` on `{}`",
                rec.candidate_printed, meta.plan_printed, rec.step_id
            ));
        }

        // Hole 6: validate reported tolerance_rational, tolerance_decimal, and residual_decimal.
        let tol_rat = parse_rat(&rec.tolerance_rational, &format!("{}:tol_rat", rec.step_id))?;
        if !tol_rat.eq_exact(&meta.tolerance) {
            return Err(format!(
                "SciPy tolerance_rational `{}` != fixture `{}` on `{}`",
                rec.tolerance_rational,
                meta.tolerance.to_canonical_string(),
                rec.step_id
            ));
        }
        let tol_dec = parse_rat(&rec.tolerance_decimal, &format!("{}:tol_dec", rec.step_id))?;
        if !tol_dec.eq_exact(&meta.tolerance) {
            return Err(format!(
                "SciPy tolerance_decimal `{}` != fixture `{}` on `{}`",
                rec.tolerance_decimal,
                meta.tolerance.to_canonical_string(),
                rec.step_id
            ));
        }
        let res_dec = parse_rat(&rec.residual_decimal, &format!("{}:res_dec", rec.step_id))?;
        require_nonneg_bounded(
            &res_dec,
            &meta.tolerance,
            &format!("SciPy reported residual_decimal on `{}`", rec.step_id),
        )?;
        if res_dec > max_reported_case_residual {
            max_reported_case_residual = res_dec;
        }

        // Independent verifier check against exact integer / exact rational / certified bracket.
        let verifier_res = verify_candidate_against_pinned_int_fixture(
            &rec.step_id,
            &rec.case_id,
            &rec.oracle_build,
            &rec.candidate_decimal,
            &meta,
        )?;
        require_nonneg_bounded(
            &verifier_res,
            &meta.tolerance,
            &format!("SciPy verifier exact/bracket residual on `{}`", rec.step_id),
        )?;
        if verifier_res > verifier_max_exact_residual {
            verifier_max_exact_residual = verifier_res.clone();
        }
        if meta.comparison_class != "certified_rational_bracket"
            && verifier_res > verifier_max_exact_rational_residual
        {
            verifier_max_exact_rational_residual = verifier_res;
        }

        match meta.comparison_class.as_str() {
            "exact_integer" => checked_cutoff_count += 1,
            "exact_rational" => checked_exact_count += 1,
            "certified_rational_bracket" => checked_bracket_count += 1,
            other => {
                return Err(format!(
                    "unexpected comparison_class `{other}` on `{}`",
                    rec.step_id
                ));
            }
        }
    }

    // Hole 2: exact partition visited U excluded == INT_NUM_001_STEP_IDS (all 53 owned cases).
    if !visited.is_disjoint(&excluded) {
        return Err("SciPy visited and owned_only_excluded are not disjoint".to_string());
    }
    let union: BTreeSet<String> = visited.union(&excluded).cloned().collect();
    let expected_all: BTreeSet<String> = INT_NUM_001_STEP_IDS
        .iter()
        .map(|s| (*s).to_string())
        .collect();
    if union != expected_all {
        return Err(format!(
            "SciPy visited U excluded != INT_NUM_001_STEP_IDS (union len={}, expected={})",
            union.len(),
            expected_all.len()
        ));
    }
    if checked_bracket_count != 17 || checked_cutoff_count != 4 || checked_exact_count != 31 {
        return Err(format!(
            "unexpected SciPy class counts: bracket={checked_bracket_count}, cutoff={checked_cutoff_count}, exact={checked_exact_count}"
        ));
    }

    // Hole 6: report-level max_error_decimal must be non-negative and match the exact maximum of
    // per-case reported residual_decimal values (never understated or forged).
    let reported_max_err = parse_rat(&report.max_error_decimal, "scipy:max_error_decimal")?;
    if reported_max_err.is_negative() {
        return Err(format!(
            "SciPy report max_error_decimal must be non-negative, got `{}`",
            report.max_error_decimal
        ));
    }
    if !reported_max_err.eq_exact(&max_reported_case_residual) {
        return Err(format!(
            "SciPy report max_error_decimal `{}` != max per-case residual `{}`",
            reported_max_err.to_canonical_string(),
            max_reported_case_residual.to_canonical_string()
        ));
    }

    // Independently confirm verifier-measured residuals across all 52 live cases are orders of
    // magnitude tighter than printed-figure truncation (4.56e-5):
    // - exact rational / integer cases (35): <= 1e-12
    // - certified rational bracket cases (17, bounded by bracket width ~1.5e-10): <= 1e-9
    let exact_rational_ceiling = parse_rat("1/1000000000000", "exact rational ceiling 1e-12")?;
    require_nonneg_bounded(
        &verifier_max_exact_rational_residual,
        &exact_rational_ceiling,
        "SciPy verifier-measured max exact rational/integer residual",
    )?;
    let bracket_ceiling = parse_rat("1/1000000000", "verifier exact/bracket ceiling 1e-9")?;
    require_nonneg_bounded(
        &verifier_max_exact_residual,
        &bracket_ceiling,
        "SciPy verifier-measured max exact/bracket residual",
    )?;

    Ok(ScipyVerifiedSummary {
        verifier_max_exact_residual,
        reported_max_error: reported_max_err,
    })
}

#[derive(Debug)]
struct PartLVerifiedSummary {
    la_exact_obj: ExactRat,
    la_highs_obj: ExactRat,
    oracle_build: String,
    verifier_max_rel_err: ExactRat,
}

/// Strictly verify `part-l-highs-report.json` against all 11 exact `plant::solve_campaign_lp`
/// solutions, checking exact 11-case uniqueness/coverage, non-negative KKT residuals, and exact
/// tolerance/residual/max-error consistency.
fn verify_part_l_exchange(part_l_raw: &str) -> Result<PartLVerifiedSummary, String> {
    let raw_val: serde_json::Value =
        serde_json::from_str(part_l_raw).map_err(|e| format!("parse part-l JSON value: {e}"))?;
    let report: PartLHighsReport =
        serde_json::from_str(part_l_raw).map_err(|e| format!("parse part-l JSON: {e}"))?;

    if report.schema_version != "fquarry.int_num_001.part_l_highs_report.v1"
        || report.gate_id != INT_NUM_001_GATE_ID
        || report.oracle_build != PINNED_HIGHS_ORACLE_BUILD
        || report.case_count != 11
        || report.cases.len() != 11
        || !report.all_passed
        || !report.degenerate_le_one_sided_passed
        || report.target_triple.trim().is_empty()
        || report.runner_host.trim().is_empty()
    {
        return Err("Part L report header metadata invalid".to_string());
    }

    // Independently recompute canonical JCS report_digest over the unmodified 11 HiGHS LP records.
    let summary_payload = serde_json::json!({
        "schema_version": &report.schema_version,
        "gate_id": &report.gate_id,
        "oracle_build": &report.oracle_build,
        "target_triple": &report.target_triple,
        "runner_host": &report.runner_host,
        "case_count": report.case_count,
        "all_passed": report.all_passed,
        "cases": &raw_val["cases"],
    });
    let report_jcs = to_jcs_bytes(&summary_payload, VERIFY_BUDGET)
        .map_err(|e| format!("JCS encode Part L summary: {e}"))?;
    if blake3_wire_digest(&report_jcs) != report.report_digest {
        return Err("Part L report_digest mismatch".to_string());
    }

    // Hole 6: enforce report-level tolerance_decimal == G-PLANT-2 1e-7 and non-negative bounded
    // report-level error fields.
    let rel_tol = parse_rat("1/10000000", "G-PLANT-2 1e-7")?;
    let one = ExactRat::one();
    let report_tol = parse_rat(&report.tolerance_decimal, "part-l:tolerance_decimal")?;
    if !report_tol.eq_exact(&rel_tol) {
        return Err(format!(
            "Part L report tolerance_decimal `{}` != 1/10000000",
            report.tolerance_decimal
        ));
    }
    let reported_max_err = parse_rat(&report.max_error_decimal, "part-l:max_error_decimal")?;
    require_nonneg_bounded(
        &reported_max_err,
        &rel_tol,
        "Part L report max_error_decimal",
    )?;
    let le_plus_diff = parse_rat(
        &report.degenerate_le_one_sided_plus_diff_decimal,
        "part-l:le_plus_diff",
    )?;
    require_nonneg_bounded(
        &le_plus_diff,
        &rel_tol,
        "Part L degenerate_le_one_sided_plus_diff_decimal",
    )?;
    let le_minus_diff = parse_rat(
        &report.degenerate_le_one_sided_minus_diff_decimal,
        "part-l:le_minus_diff",
    )?;
    require_nonneg_bounded(
        &le_minus_diff,
        &rel_tol,
        "Part L degenerate_le_one_sided_minus_diff_decimal",
    )?;

    let lp_by_case_id = load_plant_lp_map()?;
    let expected_step_by_case: BTreeMap<&str, &str> =
        REQUIRED_PART_L_CASES.iter().copied().collect();

    let mut highs_obj_by_case: BTreeMap<String, ExactRat> = BTreeMap::new();
    let mut exact_obj_by_case: BTreeMap<String, ExactRat> = BTreeMap::new();
    let mut observed_max_case_err = if le_plus_diff >= le_minus_diff {
        le_plus_diff.clone()
    } else {
        le_minus_diff.clone()
    };
    let mut verifier_max_rel_err = ExactRat::zero();

    for rec in &report.cases {
        if rec.status != "Optimal" || !rec.passed || !rec.dual_check_passed {
            return Err(format!(
                "Part L case `{}` failed status/passed/dual_check flags",
                rec.case_id
            ));
        }
        let Some(&expected_step) = expected_step_by_case.get(rec.case_id.as_str()) else {
            return Err(format!("unknown Part L case_id `{}`", rec.case_id));
        };
        if rec.step_id != expected_step {
            return Err(format!(
                "Part L step_id `{}` != expected `{expected_step}` on `{}`",
                rec.step_id, rec.case_id
            ));
        }
        if rec.source_fixture.trim().is_empty() {
            return Err(format!("empty source_fixture on `{}`", rec.case_id));
        }

        // Hole 6: per-case tolerance_decimal == 1e-7 and non-negative bounded reported errors.
        let case_tol = parse_rat(
            &rec.tolerance_decimal,
            &format!("{}:tolerance", rec.case_id),
        )?;
        if !case_tol.eq_exact(&rel_tol) {
            return Err(format!(
                "Part L case tolerance_decimal `{}` != 1/10000000 on `{}`",
                rec.tolerance_decimal, rec.case_id
            ));
        }
        let obj_rel = parse_rat(
            &rec.objective_rel_err_decimal,
            &format!("{}:obj_rel", rec.case_id),
        )?;
        require_nonneg_bounded(
            &obj_rel,
            &rel_tol,
            &format!("Part L objective_rel_err_decimal on `{}`", rec.case_id),
        )?;
        let primal_err = parse_rat(
            &rec.primal_hours_abs_err_decimal,
            &format!("{}:primal_err", rec.case_id),
        )?;
        require_nonneg_bounded(
            &primal_err,
            &rel_tol,
            &format!("Part L primal_hours_abs_err_decimal on `{}`", rec.case_id),
        )?;
        let case_max = parse_rat(&rec.max_error_decimal, &format!("{}:max_err", rec.case_id))?;
        require_nonneg_bounded(
            &case_max,
            &rel_tol,
            &format!("Part L max_error_decimal on `{}`", rec.case_id),
        )?;

        // Hole 5: KKT residuals MUST be non-negative and <= 1e-7.
        let mut case_components_max = if obj_rel >= primal_err {
            obj_rel.clone()
        } else {
            primal_err.clone()
        };
        for (label, val_str) in [
            ("primal_residual", &rec.primal_residual_decimal),
            ("dual_residual", &rec.dual_residual_decimal),
            ("complementarity_gap", &rec.complementarity_gap_decimal),
        ] {
            let v = parse_rat(val_str, &format!("{}:{label}", rec.case_id))?;
            require_nonneg_bounded(
                &v,
                &rel_tol,
                &format!("Part L {label} on `{}`", rec.case_id),
            )?;
            if v > case_components_max {
                case_components_max = v;
            }
        }
        if case_max < case_components_max {
            return Err(format!(
                "Part L case max_error_decimal `{}` < component max `{}` on `{}`",
                case_max.to_canonical_string(),
                case_components_max.to_canonical_string(),
                rec.case_id
            ));
        }
        if case_max > observed_max_case_err {
            observed_max_case_err = case_max;
        }

        if rec.case_id == "L-E" {
            if rec.owned_pi_h_unique_rational.is_some()
                || rec.degenerate_dual_interval != Some(["0".to_string(), "1950".to_string()])
            {
                return Err("degenerate L-E dual metadata invalid".to_string());
            }
        } else if rec.degenerate_dual_interval.is_some() {
            return Err(format!(
                "unexpected degenerate_dual_interval on non-degenerate `{}`",
                rec.case_id
            ));
        }

        let (prob, expected_unique_pi_h, is_degenerate_le) =
            build_part_l_problem_and_dual(&rec.case_id, &lp_by_case_id)?;
        let exact_sol = solve_campaign_lp(&prob)
            .map_err(|e| format!("exact plant simplex failed on `{}`: {e:?}", rec.case_id))?;
        let exact_obj = plant_rat_to_exact_rat(&exact_sol.witness.objective_usd)?;
        let exact_t1 = plant_rat_to_exact_rat(&exact_sol.t1)?;
        let exact_t2 = plant_rat_to_exact_rat(&exact_sol.t2)?;

        if !exact_obj.eq_exact(&parse_rat(&rec.owned_objective_rational, "owned_obj")?)
            || !exact_t1.eq_exact(&parse_rat(&rec.owned_t1_rational, "owned_t1")?)
            || !exact_t2.eq_exact(&parse_rat(&rec.owned_t2_rational, "owned_t2")?)
        {
            return Err(format!(
                "Part L recorded owned rationals disagree with exact plant simplex on `{}`",
                rec.case_id
            ));
        }

        let highs_obj = parse_rat(&rec.highs_objective_decimal, "highs_obj")?;
        let highs_t1 = parse_rat(&rec.highs_t1_decimal, "highs_t1")?;
        let highs_t2 = parse_rat(&rec.highs_t2_decimal, "highs_t2")?;
        let highs_pi_h = parse_rat(&rec.highs_pi_h_decimal, "highs_pi_h")?;

        let obj_scale = if exact_obj.abs() > one {
            exact_obj.abs()
        } else {
            one.clone()
        };
        let obj_abs_tol = rel_tol.mul(&obj_scale);
        let obj_cmp = compare_within_tolerance(
            &rec.case_id,
            &rec.oracle_build,
            &exact_obj,
            &highs_obj,
            &obj_abs_tol,
            2,
        )
        .map_err(|e| format!("compare HiGHS objective on `{}`: {e:?}", rec.case_id))?;
        if !obj_cmp.within_tolerance || !obj_cmp.rounds_to_same_printed {
            return Err(format!(
                "HiGHS objective check failed on `{}` (owned=`{}`, highs=`{}`)",
                rec.case_id, obj_cmp.owned_printed, obj_cmp.candidate_printed
            ));
        }
        // Verifier-measured relative objective residual = |exact_obj - highs_obj| / obj_scale.
        let obj_abs_res = parse_rat(&obj_cmp.residual_exact, "obj_abs_res")?;
        if obj_abs_res > obj_abs_tol {
            return Err(format!(
                "objective residual exceeded 1e-7 on `{}`",
                rec.case_id
            ));
        }
        let approx_rel = obj_abs_res.mul(&ExactRat::new(1, 1_000_000).expect("1e-6"));
        if approx_rel > verifier_max_rel_err {
            verifier_max_rel_err = approx_rel;
        }

        let t1_cmp = compare_within_tolerance(
            &format!("{}:t1", rec.case_id),
            &rec.oracle_build,
            &exact_t1,
            &highs_t1,
            &rel_tol,
            6,
        )
        .map_err(|e| format!("compare t1 on `{}`: {e:?}", rec.case_id))?;
        let t2_cmp = compare_within_tolerance(
            &format!("{}:t2", rec.case_id),
            &rec.oracle_build,
            &exact_t2,
            &highs_t2,
            &rel_tol,
            6,
        )
        .map_err(|e| format!("compare t2 on `{}`: {e:?}", rec.case_id))?;
        if !(t1_cmp.within_tolerance && t2_cmp.within_tolerance) {
            return Err(format!(
                "HiGHS primal hours exceeded 1e-7 on `{}`",
                rec.case_id
            ));
        }

        if let Some(exp_pi) = expected_unique_pi_h {
            let pi_scale = if exp_pi.abs() > one {
                exp_pi.abs()
            } else {
                one.clone()
            };
            let pi_tol = rel_tol.mul(&pi_scale);
            let pi_cmp = compare_within_tolerance(
                &format!("{}:pi_H", rec.case_id),
                &rec.oracle_build,
                &exp_pi,
                &highs_pi_h,
                &pi_tol,
                4,
            )
            .map_err(|e| format!("compare pi_H on `{}`: {e:?}", rec.case_id))?;
            if !pi_cmp.within_tolerance {
                return Err(format!(
                    "HiGHS unique pi_H outside 1e-7 on `{}`",
                    rec.case_id
                ));
            }
        }
        if is_degenerate_le {
            let le_lo = ExactRat::zero().sub(&rel_tol);
            let le_hi = parse_rat("1950", "1950")?.add(&rel_tol);
            if !(le_lo <= highs_pi_h && highs_pi_h <= le_hi) {
                return Err(format!(
                    "degenerate L-E pi_H `{}` outside [0, 1950]",
                    rec.highs_pi_h_decimal
                ));
            }
        }

        // Hole 3: refuse duplicate case_id insertion.
        if highs_obj_by_case
            .insert(rec.case_id.clone(), highs_obj)
            .is_some()
        {
            return Err(format!("duplicate Part L case_id `{}`", rec.case_id));
        }
        exact_obj_by_case.insert(rec.case_id.clone(), exact_obj);
    }

    // Hole 3: exact key-set equality against all 11 required Part L case IDs.
    let observed_keys: BTreeSet<String> = highs_obj_by_case.keys().cloned().collect();
    let required_keys: BTreeSet<String> = REQUIRED_PART_L_CASES
        .iter()
        .map(|(cid, _)| (*cid).to_string())
        .collect();
    if observed_keys != required_keys {
        return Err(format!(
            "Part L case key set mismatch: observed={observed_keys:?}, required={required_keys:?}"
        ));
    }

    // Hole 6: report max_error_decimal must equal max across all 11 cases & L-E one-sided diffs.
    if !reported_max_err.eq_exact(&observed_max_case_err) {
        return Err(format!(
            "Part L report max_error_decimal `{}` != max per-case error `{}`",
            reported_max_err.to_canonical_string(),
            observed_max_case_err.to_canonical_string()
        ));
    }

    // Degenerate L-E one-sided directional derivative check directly from HiGHS objectives:
    // V(2001) - V(2000) == 0 and V(2000) - V(1999) == 1950 within 1e-7, and consistent with
    // reported one-sided diffs.
    let v_le = highs_obj_by_case
        .get("L-E")
        .ok_or_else(|| "missing L-E".to_string())?;
    let v_plus = highs_obj_by_case
        .get("L-E+")
        .ok_or_else(|| "missing L-E+".to_string())?;
    let v_minus = highs_obj_by_case
        .get("L-E-")
        .ok_or_else(|| "missing L-E-".to_string())?;
    let right_deriv = v_plus.sub(v_le);
    let left_deriv = v_le.sub(v_minus);
    let right_cmp = compare_within_tolerance(
        "L-E:pi_H+",
        &report.oracle_build,
        &ExactRat::zero(),
        &right_deriv,
        &rel_tol,
        4,
    )
    .map_err(|e| format!("compare L-E+: {e:?}"))?;
    let left_cmp = compare_within_tolerance(
        "L-E:pi_H-",
        &report.oracle_build,
        &parse_rat("1950", "1950")?,
        &left_deriv,
        &rel_tol,
        4,
    )
    .map_err(|e| format!("compare L-E-: {e:?}"))?;
    if !(right_cmp.within_tolerance && left_cmp.within_tolerance) {
        return Err("degenerate L-E one-sided derivatives outside 1e-7".to_string());
    }
    let true_plus_diff = parse_rat(&right_cmp.residual_exact, "true_plus_diff")?;
    let true_minus_diff = parse_rat(&left_cmp.residual_exact, "true_minus_diff")?;
    if !le_plus_diff.eq_exact(&true_plus_diff) || !le_minus_diff.eq_exact(&true_minus_diff) {
        return Err(format!(
            "reported L-E one-sided diffs ({}, {}) != verifier computed ({}, {})",
            le_plus_diff.to_canonical_string(),
            le_minus_diff.to_canonical_string(),
            true_plus_diff.to_canonical_string(),
            true_minus_diff.to_canonical_string()
        ));
    }

    // Hole 3: explicit lookup of `L-A` by case_id (never `cases[0]`).
    let la_exact_obj = exact_obj_by_case
        .get("L-A")
        .ok_or_else(|| "explicit lookup failed for L-A exact objective".to_string())?
        .clone();
    let la_highs_obj = highs_obj_by_case
        .get("L-A")
        .ok_or_else(|| "explicit lookup failed for L-A HiGHS objective".to_string())?
        .clone();

    Ok(PartLVerifiedSummary {
        la_exact_obj,
        la_highs_obj,
        oracle_build: report.oracle_build,
        verifier_max_rel_err,
    })
}

// ============================================================================
// Mutation Helpers (Recompute Canonical JCS Digests So Semantic Checks Must Catch Bypasses)
// ============================================================================

fn rehash_scipy_json(val: &mut serde_json::Value) -> String {
    let payload = serde_json::json!({
        "schema_version": val["schema_version"].clone(),
        "gate_id": val["gate_id"].clone(),
        "oracle_build": val["oracle_build"].clone(),
        "target_triple": val["target_triple"].clone(),
        "runner_host": val["runner_host"].clone(),
        "case_count": val["case_count"].clone(),
        "cases": val["cases"].clone(),
    });
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET).expect("rehash SciPy JCS");
    let digest = blake3_wire_digest(&jcs);
    val["report_digest"] = serde_json::Value::String(digest.as_str().to_string());
    serde_json::to_string(val).expect("serialize mutated SciPy JSON")
}

fn rehash_part_l_json(val: &mut serde_json::Value) -> String {
    let payload = serde_json::json!({
        "schema_version": val["schema_version"].clone(),
        "gate_id": val["gate_id"].clone(),
        "oracle_build": val["oracle_build"].clone(),
        "target_triple": val["target_triple"].clone(),
        "runner_host": val["runner_host"].clone(),
        "case_count": val["case_count"].clone(),
        "all_passed": val["all_passed"].clone(),
        "cases": val["cases"].clone(),
    });
    let jcs = to_jcs_bytes(&payload, VERIFY_BUDGET).expect("rehash Part L JCS");
    let digest = blake3_wire_digest(&jcs);
    val["report_digest"] = serde_json::Value::String(digest.as_str().to_string());
    serde_json::to_string(val).expect("serialize mutated Part L JSON")
}

fn rehash_part_h_pair(part_h_val: &mut serde_json::Value, roster_raw: &str) -> (String, String) {
    let jcs = to_jcs_bytes(&part_h_val["cases"], VERIFY_BUDGET).expect("rehash Part H JCS");
    let new_digest = blake3_wire_digest(&jcs);
    let old_digest = part_h_val["roster_digest"]
        .as_str()
        .expect("old roster_digest")
        .to_string();
    part_h_val["roster_digest"] = serde_json::Value::String(new_digest.as_str().to_string());
    let updated_roster = roster_raw.replace(&old_digest, new_digest.as_str());
    let updated_json = serde_json::to_string(part_h_val).expect("serialize mutated Part H JSON");
    (updated_roster, updated_json)
}

fn replace_roster_case_field(
    roster_raw: &str,
    target_step_id: &str,
    field: &str,
    new_quoted_value: &str,
) -> String {
    let mut out = String::with_capacity(roster_raw.len() + 32);
    let mut blocks = roster_raw.split("\n[[cases]]\n");
    if let Some(head) = blocks.next() {
        out.push_str(head);
    }
    let marker = format!("step_id = \"{target_step_id}\"");
    let prefix = format!("{field} = ");
    for block in blocks {
        out.push_str("\n[[cases]]\n");
        if block.lines().any(|l| l.trim() == marker) {
            for (idx, line) in block.lines().enumerate() {
                if idx > 0 {
                    out.push('\n');
                }
                if line.trim_start().starts_with(&prefix) {
                    out.push_str(&format!("{field} = \"{new_quoted_value}\""));
                } else {
                    out.push_str(line);
                }
            }
            if block.ends_with('\n') {
                out.push('\n');
            }
        } else {
            out.push_str(block);
        }
    }
    out
}

fn load_live_files(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|e| panic!("read `{}`: {e}", path.display()))
}

// ============================================================================
// Positive Live Exchange Tests
// ============================================================================

#[test]
fn h_rayon_roster_50_triples_feed_verifier_thread_parity_and_t16_mutation() {
    let roster_raw = load_live_files(&h_rayon_roster_path());
    let part_h_raw = load_live_files(&oracle_exchange_dir().join("part-h-report.json"));
    let summary = verify_part_h_exchange(&roster_raw, &part_h_raw)
        .expect("live Part H roster and JSON must pass strict exchange verification");
    assert_eq!(summary.cases.len(), 50);

    // Mutated control (mut-h-rayon-t16-digest): altering thread-16 digest MUST keep the failed
    // parity verdict intact and narrow to serial max_threads = 1 with zero parity claim.
    let first = &summary.cases[0];
    let mutated_t16 = flip_first_hex_nibble(&first.thread_16_digest);
    let diverged = compare_thread_digests(
        &first.case_id,
        first.thread_1_digest.clone(),
        first.thread_4_digest.clone(),
        mutated_t16.clone(),
    );
    assert!(!diverged.all_match);
    match diverged.disposition {
        NarrowFallbackDisposition::SerialOrFixedThread {
            failed_parity_verdict_kept,
            narrowed_to_threads,
            claims_thread_parity,
            claims_parallel_admission,
            ..
        } => {
            assert!(failed_parity_verdict_kept);
            assert_eq!(narrowed_to_threads, 1);
            assert!(!claims_thread_parity);
            assert!(!claims_parallel_admission);
        }
        other => panic!("expected SerialOrFixedThread on t16 mutation, got {other:?}"),
    }

    // Also prove mutated t16 digest fails verify_part_h_exchange even when re-hashed.
    let mut part_h_val: serde_json::Value = serde_json::from_str(&part_h_raw).expect("parse");
    part_h_val["cases"][0]["thread_16_digest"] =
        serde_json::Value::String(mutated_t16.as_str().to_string());
    let mutated_roster = replace_roster_case_field(
        &roster_raw,
        &first.step_id,
        "thread_16_digest",
        mutated_t16.as_str(),
    );
    let (rehashed_roster, rehashed_json) = rehash_part_h_pair(&mut part_h_val, &mutated_roster);
    let err = verify_part_h_exchange(&rehashed_roster, &rehashed_json)
        .expect_err("mutated thread-16 digest must fail verify_part_h_exchange");
    assert!(
        err.contains("parity"),
        "expected parity error on t16 mutation, got: {err}"
    );

    // Confirm verifier pre-dispatch oracle closure gate accepts Ready state and refuses
    // Unavailable (REF-531 exit 4) and PinOrFeatureMismatch (REF-530 exit 8).
    assert!(
        check_oracle_closure_ready(&OracleClosureState::Ready {
            closure: "oracle".into(),
            pin_commit: PINNED_FSCI_COMMIT.into(),
            feature_union: summary.roster_digest.as_str().into(),
        })
        .is_ok()
    );
    let ref_531 = check_oracle_closure_ready(&OracleClosureState::Unavailable {
        closure: "oracle".into(),
        reason: "scipy unavailable".into(),
    })
    .expect_err("Unavailable must refuse REF-531");
    assert_eq!(ref_531.code, FQUARRY_REF_531);
    assert_eq!(ref_531.exit_code, FQUARRY_REF_531_EXIT);

    let ref_530 = check_oracle_closure_ready(&OracleClosureState::PinOrFeatureMismatch {
        closure: "oracle".into(),
        expected_pin: PINNED_FSCI_COMMIT.into(),
        observed_pin: "0000000000000000000000000000000000000000".into(),
    })
    .expect_err("Pin mismatch must refuse REF-530");
    assert_eq!(ref_530.code, FQUARRY_REF_530);
    assert_eq!(ref_530.exit_code, FQUARRY_REF_530_EXIT);
}

#[test]
fn scipy_52_live_oracle_outputs_feed_verifier_exact_rationals_and_brackets() {
    let raw = load_live_files(&oracle_exchange_dir().join("scipy-diff-report.json"));
    let summary = verify_scipy_exchange(&raw)
        .expect("live SciPy 52-case report must pass strict exchange verification");
    assert!(!summary.verifier_max_exact_residual.is_negative());
    assert!(!summary.reported_max_error.is_negative());
    // Verifier exact/bracket residual is strictly smaller than printed-figure truncation.
    assert!(summary.verifier_max_exact_residual <= summary.reported_max_error);

    // Mutated control: shifting int-z-01 candidate past its 1/10000 tolerance MUST fail even when
    // re-hashed.
    let mut val: serde_json::Value = serde_json::from_str(&raw).expect("parse scipy JSON");
    val["cases"][0]["candidate_decimal"] = serde_json::Value::String("0.6318".to_string());
    let mutated = rehash_scipy_json(&mut val);
    let err = verify_scipy_exchange(&mutated)
        .expect_err("candidate shifted past tolerance must fail verify_scipy_exchange");
    assert!(
        err.contains("outside") || err.contains("printed"),
        "expected tolerance/printed error, got: {err}"
    );
}

#[test]
fn part_l_highs_11_live_lp_outputs_feed_verifier_exact_plant_solutions() {
    let raw = load_live_files(&oracle_exchange_dir().join("part-l-highs-report.json"));
    let summary = verify_part_l_exchange(&raw)
        .expect("live Part L 11-case HiGHS report must pass strict exchange verification");
    assert!(!summary.verifier_max_rel_err.is_negative());

    // Mutated control (mut-lp-obj-shift-2e-7): shifting explicit L-A objective by +2e-7 relative
    // MUST fail both compare_within_tolerance and verify_part_l_exchange (even when re-hashed).
    let rel_tol = ExactRat::parse("1/10000000").expect("1e-7");
    let shift_2e7 = ExactRat::parse("2/10000000")
        .expect("2e-7")
        .mul(&summary.la_exact_obj);
    let la_shifted = summary.la_highs_obj.add(&shift_2e7);
    let la_tol = rel_tol.mul(&summary.la_exact_obj);
    let mut_cmp = compare_within_tolerance(
        "mut-lp-obj-shift-2e-7",
        &summary.oracle_build,
        &summary.la_exact_obj,
        &la_shifted,
        &la_tol,
        2,
    )
    .expect("compare shifted L-A");
    assert!(
        !mut_cmp.within_tolerance,
        "2e-7 relative shift on L-A objective MUST fail G-PLANT-2 1e-7 tolerance"
    );

    let mut val: serde_json::Value = serde_json::from_str(&raw).expect("parse part-l JSON");
    let la_entry = val["cases"]
        .as_array_mut()
        .expect("cases array")
        .iter_mut()
        .find(|c| c["case_id"].as_str() == Some("L-A"))
        .expect("explicit L-A lookup");
    la_entry["highs_objective_decimal"] =
        serde_json::Value::String(la_shifted.round_half_even_decimal(10));
    let mutated = rehash_part_l_json(&mut val);
    let err = verify_part_l_exchange(&mutated)
        .expect_err("2e-7 shifted L-A objective must fail verify_part_l_exchange");
    assert!(
        err.contains("objective"),
        "expected objective check error, got: {err}"
    );
}

// ============================================================================
// Planted Negatives for All 6 Verification Holes (#42772 / #42825)
// Every negative mutates the REAL live exchange artifact AND re-hashes its canonical JCS digest
// so the test proves the semantic check catches a validly-hashed tampered payload.
// ============================================================================

#[test]
fn planted_negatives_hole_1_untrusted_plan_places_and_printed_bypass() {
    let raw = load_live_files(&oracle_exchange_dir().join("scipy-diff-report.json"));

    // 1a. Concrete bypass from #42772: shift int-t-01 (plan 0.92681 at 5 dp, tol 1e-5) to
    // 0.926818 (within 1e-5, rounds to 0.92682 != 0.92681 at 5 dp) while forging plan_places=2,
    // plan_printed=candidate_printed="0.93". Must FAIL on pinned fixture plan_places/plan_printed.
    let mut val_bypass: serde_json::Value = serde_json::from_str(&raw).expect("parse");
    let t01 = val_bypass["cases"]
        .as_array_mut()
        .expect("cases")
        .iter_mut()
        .find(|c| c["step_id"].as_str() == Some("int-t-01"))
        .expect("int-t-01");
    t01["candidate_decimal"] = serde_json::Value::String("0.926818".to_string());
    t01["plan_places"] = serde_json::json!(2);
    t01["plan_printed"] = serde_json::Value::String("0.93".to_string());
    t01["candidate_printed"] = serde_json::Value::String("0.93".to_string());
    let mutated_1a = rehash_scipy_json(&mut val_bypass);
    let err_1a = verify_scipy_exchange(&mutated_1a)
        .expect_err("forged plan_places=2 / plan_printed=0.93 bypass must fail");
    assert!(
        err_1a.contains("plan_places"),
        "expected plan_places refusal, got: {err_1a}"
    );

    // 1b. Honest plan_places=5 & plan_printed="0.92681", but candidate_decimal="0.926818"
    // (still within 1e-5 tol, rounds to 0.92682 != 0.92681 at 5 dp). Must FAIL printed rounding.
    let mut val_round: serde_json::Value = serde_json::from_str(&raw).expect("parse");
    let t01_r = val_round["cases"]
        .as_array_mut()
        .expect("cases")
        .iter_mut()
        .find(|c| c["step_id"].as_str() == Some("int-t-01"))
        .expect("int-t-01");
    t01_r["candidate_decimal"] = serde_json::Value::String("0.926818".to_string());
    let mutated_1b = rehash_scipy_json(&mut val_round);
    let err_1b = verify_scipy_exchange(&mutated_1b)
        .expect_err("candidate rounding to 0.92682 != 0.92681 at 5 dp must fail");
    assert!(
        err_1b.contains("printed mismatch"),
        "expected printed mismatch refusal, got: {err_1b}"
    );
}

#[test]
fn planted_negatives_hole_2_scipy_duplicate_drop_and_excluded_overlap() {
    let raw = load_live_files(&oracle_exchange_dir().join("scipy-diff-report.json"));

    // 2a. Duplicate int-t-01 in place of int-t-02 (keeps len=52 and class counts 31/4/17).
    let mut val_dup: serde_json::Value = serde_json::from_str(&raw).expect("parse");
    let cases = val_dup["cases"].as_array_mut().expect("cases");
    let t01_clone = cases
        .iter()
        .find(|c| c["step_id"].as_str() == Some("int-t-01"))
        .expect("int-t-01")
        .clone();
    let t02_slot = cases
        .iter_mut()
        .find(|c| c["step_id"].as_str() == Some("int-t-02"))
        .expect("int-t-02");
    *t02_slot = t01_clone;
    let mutated_2a = rehash_scipy_json(&mut val_dup);
    let err_2a = verify_scipy_exchange(&mutated_2a)
        .expect_err("duplicated int-t-01 omitting int-t-02 must fail");
    assert!(
        err_2a.contains("duplicate SciPy step_id"),
        "expected duplicate step_id refusal, got: {err_2a}"
    );

    // 2b. Include owned-only excluded `int-r-00` in place of `int-t-02` (keeps len=52 and exact
    // class counts 31/4/17). Must fail disjointness against owned_only_excluded.
    let mut val_ov: serde_json::Value = serde_json::from_str(&raw).expect("parse");
    let t02_ov = val_ov["cases"]
        .as_array_mut()
        .expect("cases")
        .iter_mut()
        .find(|c| c["step_id"].as_str() == Some("int-t-02"))
        .expect("int-t-02");
    t02_ov["step_id"] = serde_json::Value::String("int-r-00".to_string());
    t02_ov["case_id"] = serde_json::Value::String("INT-R-00".to_string());
    t02_ov["part"] = serde_json::Value::String("R".to_string());
    let mutated_2b = rehash_scipy_json(&mut val_ov);
    let err_2b = verify_scipy_exchange(&mutated_2b)
        .expect_err("including owned_only_excluded int-r-00 must fail");
    assert!(
        err_2b.contains("overlaps owned_only_excluded"),
        "expected excluded-overlap refusal, got: {err_2b}"
    );
}

#[test]
fn planted_negatives_hole_3_part_l_duplicate_omission_and_explicit_la_lookup() {
    let raw = load_live_files(&oracle_exchange_dir().join("part-l-highs-report.json"));

    // 3a. Duplicate L-A in place of L-B (keeps len=11). Must fail duplicate refusal.
    let mut val_dup: serde_json::Value = serde_json::from_str(&raw).expect("parse");
    let cases = val_dup["cases"].as_array_mut().expect("cases");
    let la_clone = cases
        .iter()
        .find(|c| c["case_id"].as_str() == Some("L-A"))
        .expect("L-A")
        .clone();
    let lb_slot = cases
        .iter_mut()
        .find(|c| c["case_id"].as_str() == Some("L-B"))
        .expect("L-B");
    *lb_slot = la_clone;
    let mutated_3a = rehash_part_l_json(&mut val_dup);
    let err_3a =
        verify_part_l_exchange(&mutated_3a).expect_err("duplicated L-A omitting L-B must fail");
    assert!(
        err_3a.contains("duplicate Part L case_id"),
        "expected duplicate Part L case_id refusal, got: {err_3a}"
    );

    // 3b. Reordering L-A away from index 0 MUST still verify cleanly (proving explicit lookup
    // by case_id rather than positional `cases[0]`).
    let mut val_swap: serde_json::Value = serde_json::from_str(&raw).expect("parse");
    let swap_cases = val_swap["cases"].as_array_mut().expect("cases");
    swap_cases.swap(0, 1);
    assert_eq!(swap_cases[0]["case_id"].as_str(), Some("L-B"));
    assert_eq!(swap_cases[1]["case_id"].as_str(), Some("L-A"));
    let reordered = rehash_part_l_json(&mut val_swap);
    let summary = verify_part_l_exchange(&reordered)
        .expect("reordered valid 11-case Part L report must pass explicit L-A lookup");
    assert_eq!(summary.la_exact_obj.to_canonical_string(), "59900000/13");
}

#[test]
fn planted_negatives_hole_4_part_h_constant_value_forged_step_and_wrong_fixture() {
    let roster_raw = load_live_files(&h_rayon_roster_path());
    let part_h_raw = load_live_files(&oracle_exchange_dir().join("part-h-report.json"));

    // 4a. Constant wrong value "0" on non-L case `int-t-01` across identical t1/t4/t16 digests.
    let mut val_const: serde_json::Value = serde_json::from_str(&part_h_raw).expect("parse");
    let t01 = val_const["cases"]
        .as_array_mut()
        .expect("cases")
        .iter_mut()
        .find(|c| c["step_id"].as_str() == Some("int-t-01"))
        .expect("int-t-01");
    t01["value_decimal"] = serde_json::Value::String("0".to_string());
    let roster_const = replace_roster_case_field(&roster_raw, "int-t-01", "value_decimal", "0");
    let (r_4a, j_4a) = rehash_part_h_pair(&mut val_const, &roster_const);
    let err_4a = verify_part_h_exchange(&r_4a, &j_4a)
        .expect_err("constant wrong value_decimal=0 on int-t-01 must fail Part H");
    assert!(
        err_4a.contains("outside exact rational tolerance"),
        "expected tolerance failure on constant value, got: {err_4a}"
    );

    // 4b. Constant wrong value "0" on Part L case `int-l-a` across identical t1/t4/t16 digests.
    let mut val_l_const: serde_json::Value = serde_json::from_str(&part_h_raw).expect("parse");
    let la = val_l_const["cases"]
        .as_array_mut()
        .expect("cases")
        .iter_mut()
        .find(|c| c["step_id"].as_str() == Some("int-l-a"))
        .expect("int-l-a");
    la["value_decimal"] = serde_json::Value::String("0".to_string());
    let roster_l_const = replace_roster_case_field(&roster_raw, "int-l-a", "value_decimal", "0");
    let (r_4b, j_4b) = rehash_part_h_pair(&mut val_l_const, &roster_l_const);
    let err_4b = verify_part_h_exchange(&r_4b, &j_4b)
        .expect_err("constant wrong value_decimal=0 on Part H L-A must fail");
    assert!(
        err_4b.contains("failed owned check"),
        "expected Part H L owned check failure, got: {err_4b}"
    );

    // 4c. Forged step_id outside owned pool with matching part="T".
    let mut val_fake: serde_json::Value = serde_json::from_str(&part_h_raw).expect("parse");
    let t01_f = val_fake["cases"]
        .as_array_mut()
        .expect("cases")
        .iter_mut()
        .find(|c| c["step_id"].as_str() == Some("int-t-01"))
        .expect("int-t-01");
    t01_f["step_id"] = serde_json::Value::String("int-fake-99".to_string());
    let roster_fake = replace_roster_case_field(&roster_raw, "int-t-01", "step_id", "int-fake-99");
    let (r_4c, j_4c) = rehash_part_h_pair(&mut val_fake, &roster_fake);
    let err_4c = verify_part_h_exchange(&r_4c, &j_4c)
        .expect_err("forged step_id int-fake-99 must fail Part H membership check");
    assert!(
        err_4c.contains("not a member of owned"),
        "expected owned membership failure, got: {err_4c}"
    );

    // 4d. Tampered tolerance in Part H roster/JSON (`1/10` instead of fixture `1/100000`).
    let mut val_tol: serde_json::Value = serde_json::from_str(&part_h_raw).expect("parse");
    let t01_t = val_tol["cases"]
        .as_array_mut()
        .expect("cases")
        .iter_mut()
        .find(|c| c["step_id"].as_str() == Some("int-t-01"))
        .expect("int-t-01");
    t01_t["tolerance"] = serde_json::Value::String("1/10".to_string());
    let roster_tol = replace_roster_case_field(&roster_raw, "int-t-01", "tolerance", "1/10");
    let (r_4d, j_4d) = rehash_part_h_pair(&mut val_tol, &roster_tol);
    let err_4d = verify_part_h_exchange(&r_4d, &j_4d)
        .expect_err("tampered Part H tolerance must fail fixture cross-check");
    assert!(
        err_4d.contains("tolerance"),
        "expected tolerance mismatch refusal, got: {err_4d}"
    );
}

#[test]
fn planted_negatives_hole_5_negative_kkt_residuals() {
    let raw = load_live_files(&oracle_exchange_dir().join("part-l-highs-report.json"));

    for field in [
        "primal_residual_decimal",
        "dual_residual_decimal",
        "complementarity_gap_decimal",
    ] {
        let mut val: serde_json::Value = serde_json::from_str(&raw).expect("parse");
        let la = val["cases"]
            .as_array_mut()
            .expect("cases")
            .iter_mut()
            .find(|c| c["case_id"].as_str() == Some("L-A"))
            .expect("L-A");
        la[field] = serde_json::Value::String("-100".to_string());
        let mutated = rehash_part_l_json(&mut val);
        let Err(err) = verify_part_l_exchange(&mutated) else {
            panic!("negative {field} must fail verify_part_l_exchange");
        };
        assert!(
            err.contains("must be non-negative"),
            "expected non-negative refusal for {field}, got: {err}"
        );
    }
}

#[test]
fn planted_negatives_hole_6_reported_tolerance_residual_and_max_error_tampering() {
    let scipy_raw = load_live_files(&oracle_exchange_dir().join("scipy-diff-report.json"));
    let part_l_raw = load_live_files(&oracle_exchange_dir().join("part-l-highs-report.json"));

    // 6a. SciPy tolerance_decimal forged to "0.1" (disagrees with fixture 1/10000).
    let mut s_tol: serde_json::Value = serde_json::from_str(&scipy_raw).expect("parse");
    s_tol["cases"][0]["tolerance_decimal"] = serde_json::Value::String("0.1".to_string());
    let err_6a = verify_scipy_exchange(&rehash_scipy_json(&mut s_tol))
        .expect_err("forged SciPy tolerance_decimal must fail");
    assert!(
        err_6a.contains("tolerance_decimal"),
        "expected tolerance_decimal refusal, got: {err_6a}"
    );

    // 6b. SciPy negative residual_decimal "-0.00001".
    let mut s_neg: serde_json::Value = serde_json::from_str(&scipy_raw).expect("parse");
    s_neg["cases"][0]["residual_decimal"] = serde_json::Value::String("-0.00001".to_string());
    let err_6b = verify_scipy_exchange(&rehash_scipy_json(&mut s_neg))
        .expect_err("negative SciPy residual_decimal must fail");
    assert!(
        err_6b.contains("must be non-negative"),
        "expected non-negative residual refusal, got: {err_6b}"
    );

    // 6c. SciPy understated report max_error_decimal "0" (hides real case residuals).
    let mut s_max: serde_json::Value = serde_json::from_str(&scipy_raw).expect("parse");
    s_max["max_error_decimal"] = serde_json::Value::String("0".to_string());
    let err_6c = verify_scipy_exchange(&rehash_scipy_json(&mut s_max))
        .expect_err("understated SciPy max_error_decimal must fail");
    assert!(
        err_6c.contains("max_error_decimal"),
        "expected max_error_decimal mismatch refusal, got: {err_6c}"
    );

    // 6d. Part L forged case tolerance_decimal "0.1".
    let mut l_tol: serde_json::Value = serde_json::from_str(&part_l_raw).expect("parse");
    l_tol["cases"][0]["tolerance_decimal"] = serde_json::Value::String("0.1".to_string());
    let err_6d = verify_part_l_exchange(&rehash_part_l_json(&mut l_tol))
        .expect_err("forged Part L tolerance_decimal must fail");
    assert!(
        err_6d.contains("tolerance_decimal"),
        "expected Part L tolerance_decimal refusal, got: {err_6d}"
    );

    // 6e. Part L negative objective_rel_err_decimal "-0.00000001".
    let mut l_neg: serde_json::Value = serde_json::from_str(&part_l_raw).expect("parse");
    l_neg["cases"][0]["objective_rel_err_decimal"] =
        serde_json::Value::String("-0.00000001".to_string());
    let err_6e = verify_part_l_exchange(&rehash_part_l_json(&mut l_neg))
        .expect_err("negative Part L objective_rel_err_decimal must fail");
    assert!(
        err_6e.contains("must be non-negative"),
        "expected non-negative objective_rel_err refusal, got: {err_6e}"
    );

    // 6f. Part L understated report max_error_decimal "0".
    let mut l_max: serde_json::Value = serde_json::from_str(&part_l_raw).expect("parse");
    l_max["max_error_decimal"] = serde_json::Value::String("0".to_string());
    let err_6f = verify_part_l_exchange(&rehash_part_l_json(&mut l_max))
        .expect_err("understated Part L report max_error_decimal must fail");
    assert!(
        err_6f.contains("max_error_decimal"),
        "expected Part L max_error_decimal refusal, got: {err_6f}"
    );

    // 6g. Part L negative degenerate_le_one_sided_plus_diff_decimal "-1".
    let mut l_le: serde_json::Value = serde_json::from_str(&part_l_raw).expect("parse");
    l_le["degenerate_le_one_sided_plus_diff_decimal"] = serde_json::Value::String("-1".to_string());
    let err_6g = verify_part_l_exchange(&rehash_part_l_json(&mut l_le))
        .expect_err("negative L-E+ one-sided diff must fail");
    assert!(
        err_6g.contains("must be non-negative"),
        "expected non-negative L-E+ diff refusal, got: {err_6g}"
    );
}
