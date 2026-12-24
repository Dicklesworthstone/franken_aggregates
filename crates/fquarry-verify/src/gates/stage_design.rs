//! §45.3 stage-design registry, power register, and GATE-VERIFY-02 plan lint
//! (`gates::stage_design`, WP-06 / BD-014, ADR-VERIFY-02, INV-VERIFY-3).
//!
//! Keeps `fquarry-verify`'s trusted code base minimal (zero extra crate dependencies):
//! parses §45.3 7-column Markdown tables, computes canonical BLAKE3-256 stage keys
//! byte-identical to `tools/oc/plan_lint.py`, validates `registries/stage_designs.toml`
//! and `registries/power_register.toml`, and verifies all four §S2 `FACT` anchor forms
//! against `MOR_CASE.md`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::known_answers::blake3_wire_digest;

/// One parsed 7-column stage row from `COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md` §45.3.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Section45StageRow {
    pub stage_key: WireDigest,
    pub milestone: String,
    pub gate: String,
    pub scope: String,
    pub treatment: String,
    pub wp: String,
    pub bead: String,
    pub fallback: String,
}

/// Canonical BLAKE3-256 stage key shared byte-for-byte with `tools/oc/plan_lint.py`.
pub fn compute_stage_key(
    milestone: &str,
    gate: &str,
    scope: &str,
    treatment: &str,
    bead: &str,
) -> WireDigest {
    let payload =
        format!("fquarry.stage_key.v1\n{milestone}\n{gate}\n{scope}\n{treatment}\n{bead}");
    blake3_wire_digest(payload.as_bytes())
}

/// Parse all 7-column §45.3 stage rows (`M0`..`M4`, `M0–M1`, `M2–M3`; treatment in
/// `exit | capability | monitor`), ignoring the 5-column summary count table.
pub fn parse_section_45_3_rows(plan_markdown: &str) -> Vec<Section45StageRow> {
    let slice = match plan_markdown.find("### 45.3") {
        Some(start) => {
            let tail = &plan_markdown[start..];
            match tail.find("\n### 45.4") {
                Some(end) => &tail[..end],
                None => tail,
            }
        }
        None => plan_markdown,
    };

    let mut rows = Vec::new();
    for line in slice.lines() {
        let trimmed = line.trim();
        if !trimmed.starts_with("| M") {
            continue;
        }
        let inner = trimmed.trim_matches('|');
        let cells: Vec<&str> = inner.split('|').map(str::trim).collect();
        if cells.len() != 7 {
            continue;
        }
        let (ms, gate, scope, treatment, wp, bead, fallback) = (
            cells[0], cells[1], cells[2], cells[3], cells[4], cells[5], cells[6],
        );
        if !is_valid_milestone_label(ms) {
            continue;
        }
        if !matches!(treatment, "exit" | "capability" | "monitor") {
            continue;
        }
        let stage_key = compute_stage_key(ms, gate, scope, treatment, bead);
        rows.push(Section45StageRow {
            stage_key,
            milestone: ms.to_owned(),
            gate: gate.to_owned(),
            scope: scope.to_owned(),
            treatment: treatment.to_owned(),
            wp: wp.to_owned(),
            bead: bead.to_owned(),
            fallback: fallback.to_owned(),
        });
    }
    rows
}

fn is_valid_milestone_label(s: &str) -> bool {
    matches!(
        s,
        "M0" | "M1"
            | "M2"
            | "M3"
            | "M4"
            | "M0–M1"
            | "M1–M2"
            | "M2–M3"
            | "M3–M4"
            | "M0-M1"
            | "M1-M2"
            | "M2-M3"
            | "M3-M4"
    )
}

/// Design classification for one §45.3 stage key (`registries/stage_designs.toml`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum StageDesignKind {
    Deterministic {
        expected_roster: String,
        mutated_controls: String,
    },
    Statistical {
        sampling_unit: String,
        dependence: String,
        hypotheses: String,
        tail: String,
        threshold: String,
        allocated_error: String,
        p_pass_at_good: String,
        p_pass_at_bad: String,
        script_path: String,
        script_digest: WireDigest,
    },
    ProducerRegistered {
        producer: String,
        expected_roster: String,
        mutated_controls: String,
    },
    ProducerSlot {
        producer: String,
        design_milestone: String,
    },
}

/// One registered stage design row.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct StageDesignEntry {
    pub stage_key: WireDigest,
    pub milestone: String,
    pub gate: String,
    pub treatment: String,
    pub wp: String,
    pub bead: String,
    pub fallback: String,
    pub design: StageDesignKind,
}

/// One `registries/power_register.toml` row (App. H.1, Lesson L8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PowerRegisterRow {
    pub stage_key: WireDigest,
    pub gate: String,
    pub milestone: String,
    pub n_req: String,
    pub mde: String,
    pub rho: String,
    pub tail: String,
    pub projected_date: String,
    pub script_path: String,
    pub script_digest: WireDigest,
}

/// Structured lint failure record.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanLintIssue {
    pub category: String,
    pub target: String,
    pub detail: String,
}

/// Complete GATE-VERIFY-02 lint output.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlanLintSummary {
    pub passed: bool,
    pub exit_code: u8,
    pub milestone: String,
    pub stage_count: usize,
    pub counts_by_milestone: BTreeMap<String, (usize, usize, usize)>,
    pub issues: Vec<PlanLintIssue>,
}

/// Parse the flat `[[stages]]` TOML table format of `registries/stage_designs.toml`.
pub fn parse_stage_designs_toml(text: &str) -> Result<Vec<StageDesignEntry>, String> {
    let tables = parse_array_of_tables(text, "stages")?;
    let mut out = Vec::with_capacity(tables.len());
    for (idx, tbl) in tables.into_iter().enumerate() {
        let req = |k: &str| -> Result<String, String> {
            tbl.get(k)
                .filter(|v| !v.trim().is_empty())
                .cloned()
                .ok_or_else(|| format!("stages[{idx}] missing required field `{k}`"))
        };
        let stage_key = WireDigest::parse_hex(&req("stage_key")?)
            .map_err(|e| format!("stages[{idx}] invalid stage_key: {}", e.message))?;
        let kind = req("kind")?;
        let design = match kind.as_str() {
            "deterministic" => StageDesignKind::Deterministic {
                expected_roster: req("expected_roster")?,
                mutated_controls: req("mutated_controls")?,
            },
            "statistical" => StageDesignKind::Statistical {
                sampling_unit: req("sampling_unit")?,
                dependence: req("dependence")?,
                hypotheses: req("hypotheses")?,
                tail: req("tail")?,
                threshold: req("threshold")?,
                allocated_error: req("allocated_error")?,
                p_pass_at_good: req("p_pass_at_good")?,
                p_pass_at_bad: req("p_pass_at_bad")?,
                script_path: req("script_path")?,
                script_digest: WireDigest::parse_hex(&req("script_digest")?)
                    .map_err(|e| format!("stages[{idx}] invalid script_digest: {}", e.message))?,
            },
            "producer_registered" => StageDesignKind::ProducerRegistered {
                producer: req("producer")?,
                expected_roster: req("expected_roster")?,
                mutated_controls: req("mutated_controls")?,
            },
            "producer_slot" => StageDesignKind::ProducerSlot {
                producer: req("producer")?,
                design_milestone: req("design_milestone")?,
            },
            other => return Err(format!("stages[{idx}] unknown kind `{other}`")),
        };
        out.push(StageDesignEntry {
            stage_key,
            milestone: req("milestone")?,
            gate: req("gate")?,
            treatment: req("treatment")?,
            wp: req("wp")?,
            bead: req("bead")?,
            fallback: req("fallback")?,
            design,
        });
    }
    Ok(out)
}

/// Strictly parse `registries/power_register.toml`, rejecting any row missing
/// `n_req`, `mde`, `rho`, `tail`, `projected_date`, `script_path`, or `script_digest`.
pub fn parse_power_register_toml(text: &str) -> Result<Vec<PowerRegisterRow>, String> {
    let tables = parse_array_of_tables(text, "rows")?;
    let mut out = Vec::with_capacity(tables.len());
    for (idx, tbl) in tables.into_iter().enumerate() {
        let req = |k: &str| -> Result<String, String> {
            tbl.get(k)
                .filter(|v| !v.trim().is_empty())
                .cloned()
                .ok_or_else(|| format!("power_register rows[{idx}] missing required field `{k}`"))
        };
        let stage_key = WireDigest::parse_hex(&req("stage_key")?)
            .map_err(|e| format!("rows[{idx}] invalid stage_key: {}", e.message))?;
        let script_digest = WireDigest::parse_hex(&req("script_digest")?)
            .map_err(|e| format!("rows[{idx}] invalid script_digest: {}", e.message))?;
        out.push(PowerRegisterRow {
            stage_key,
            gate: req("gate")?,
            milestone: req("milestone")?,
            n_req: req("n_req")?,
            mde: req("mde")?,
            rho: req("rho")?,
            tail: req("tail")?,
            projected_date: req("projected_date")?,
            script_path: req("script_path")?,
            script_digest,
        });
    }
    Ok(out)
}

fn parse_array_of_tables(
    text: &str,
    header: &str,
) -> Result<Vec<BTreeMap<String, String>>, String> {
    let expected_hdr = format!("[[{header}]]");
    let mut tables: Vec<BTreeMap<String, String>> = Vec::new();
    let mut current: Option<BTreeMap<String, String>> = None;

    for (line_no, raw_line) in text.lines().enumerate() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        if line == expected_hdr {
            if let Some(tbl) = current.take() {
                tables.push(tbl);
            }
            current = Some(BTreeMap::new());
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            return Err(format!("line {}: expected `key = value`", line_no + 1));
        };
        let key = k.trim();
        let val = parse_toml_string_literal(v.trim())
            .map_err(|e| format!("line {}: {e}", line_no + 1))?;
        if let Some(tbl) = current.as_mut()
            && tbl.insert(key.to_owned(), val).is_some()
        {
            return Err(format!("line {}: duplicate key `{key}`", line_no + 1));
        }
    }
    if let Some(tbl) = current {
        tables.push(tbl);
    }
    Ok(tables)
}

fn parse_toml_string_literal(raw: &str) -> Result<String, String> {
    // Strip trailing inline comment outside quotes if any.
    let bytes = raw.as_bytes();
    if bytes.first() != Some(&b'"') {
        return Err("expected double-quoted TOML string".to_owned());
    }
    let mut out = String::new();
    let mut i = 1;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => {
                i += 1;
                if i >= bytes.len() {
                    return Err("unterminated escape sequence".to_owned());
                }
                match bytes[i] {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'n' => out.push('\n'),
                    b't' => out.push('\t'),
                    other => return Err(format!("unsupported escape `\\{}`", other as char)),
                }
                i += 1;
            }
            b'"' => {
                let rest = raw[i + 1..].trim();
                if rest.is_empty() || rest.starts_with('#') {
                    return Ok(out);
                }
                return Err(format!("unexpected trailing tokens after string: `{rest}`"));
            }
            _ => {
                let ch = raw[i..].chars().next().ok_or("invalid utf-8")?;
                out.push(ch);
                i += ch.len_utf8();
            }
        }
    }
    Err("unterminated TOML string".to_owned())
}

fn target_milestone_matches(row_ms: &str, target_ms: &str) -> bool {
    if row_ms == target_ms {
        return true;
    }
    if let Some((_, end)) = row_ms.split_once('–') {
        return end == target_ms;
    }
    if let Some((_, end)) = row_ms.split_once('-') {
        return end == target_ms;
    }
    false
}

/// The stage registrations behind a design's roster, or why the roster does not hold.
///
/// `expected_roster` names committed step-roster files, separated by commas. Any of them may be a
/// `stage.json`; a row that several beads share has one for each. `mutated_controls` then repeats, in
/// the same order, the digest that each registration gives its controls, and otherwise names steps of
/// those files. `tools/oc/plan_lint.py` applies the same rule.
fn read_roster(
    repo_root: &Path,
    gate: &str,
    expected_roster: &str,
    mutated_controls: &str,
) -> Result<Vec<Value>, String> {
    let mut steps = BTreeSet::new();
    let mut registrations = Vec::new();
    for path in expected_roster.split(',').map(str::trim) {
        let mut roster: Value = fs::read(repo_root.join(path))
            .map_err(|e| e.to_string())
            .and_then(|bytes| serde_json::from_slice(&bytes).map_err(|e| e.to_string()))
            .map_err(|e| format!("cannot read roster `{path}`: {e}"))?;
        if let Some(stage) = roster.get_mut("registration").map(Value::take) {
            if stage["gate"] != gate {
                return Err(format!("`{path}` registers {}", stage["gate"]));
            }
            roster = stage["expected_roster"].clone();
            registrations.push(stage);
        }
        let known = steps.len();
        let listed = roster["steps"].as_array().into_iter().flatten();
        steps.extend(listed.filter_map(|step| step["step"].as_str().map(str::to_owned)));
        if steps.len() == known {
            return Err(format!("`{path}` adds no step"));
        }
    }
    let mut controls = mutated_controls.split(',').map(str::trim);
    if !registrations.is_empty() {
        let digests = registrations.iter().map(|stage| {
            stage["operating_characteristic"]["Deterministic"]["mutated_controls"].as_str()
        });
        if !controls.map(Some).eq(digests) {
            return Err("mutated_controls is not the digest in each registration".into());
        }
    } else if let Some(missing) = controls.find(|name| !steps.contains(*name)) {
        return Err(format!(
            "mutated control `{missing}` is no step of the roster"
        ));
    }
    Ok(registrations)
}

/// Lint all §45.3 stage rows against the stage-design registry, power register, pinned
/// `tools/oc/` scripts on disk, and the stages of a verifier's trust root, if one is given
/// (`GATE-VERIFY-02`).
pub fn lint_plan_stages(
    rows: &[Section45StageRow],
    designs: &[StageDesignEntry],
    power_rows: &[PowerRegisterRow],
    repo_root: &Path,
    milestone: &str,
    trust_root_stages: Option<&[Value]>,
) -> PlanLintSummary {
    let mut issues = Vec::new();
    let mut by_key: BTreeMap<&WireDigest, &StageDesignEntry> = BTreeMap::new();
    for d in designs {
        if by_key.insert(&d.stage_key, d).is_some() {
            issues.push(PlanLintIssue {
                category: "duplicate_stage_design".into(),
                target: d.stage_key.as_str().to_owned(),
                detail: format!("duplicate stage_key for {}", d.gate),
            });
        }
    }
    let power_keys: BTreeSet<&WireDigest> = power_rows.iter().map(|p| &p.stage_key).collect();

    // (full_design, producer_registered, producer_slot) per milestone.
    let mut counts: BTreeMap<String, (usize, usize, usize)> = BTreeMap::new();

    for row in rows {
        let entry_counts = counts.entry(row.milestone.clone()).or_insert((0, 0, 0));
        let Some(design_entry) = by_key.get(&row.stage_key) else {
            issues.push(PlanLintIssue {
                category: "uncovered_stage_key".into(),
                target: row.stage_key.as_str().to_owned(),
                detail: format!(
                    "{} {} ({}) has no registered stage design",
                    row.milestone, row.gate, row.bead
                ),
            });
            continue;
        };

        let is_target = target_milestone_matches(&row.milestone, milestone);
        match &design_entry.design {
            StageDesignKind::Deterministic {
                expected_roster,
                mutated_controls,
            } => {
                // A later milestone may still have only names here; it registers the files at its cut.
                let problem = if is_target {
                    read_roster(repo_root, &row.gate, expected_roster, mutated_controls).err()
                } else {
                    (expected_roster.trim().is_empty() || mutated_controls.trim().is_empty())
                        .then(|| "expected_roster and mutated_controls must be non-empty".into())
                };
                if let Some(detail) = problem {
                    issues.push(PlanLintIssue {
                        category: "invalid_roster".into(),
                        target: row.stage_key.as_str().to_owned(),
                        detail,
                    });
                }
                entry_counts.0 += 1;
            }
            StageDesignKind::Statistical {
                sampling_unit,
                dependence,
                hypotheses,
                tail,
                threshold,
                allocated_error,
                p_pass_at_good,
                p_pass_at_bad,
                script_path,
                script_digest,
            } => {
                for (fname, fval) in [
                    ("sampling_unit", sampling_unit),
                    ("dependence", dependence),
                    ("hypotheses", hypotheses),
                    ("tail", tail),
                    ("threshold", threshold),
                    ("allocated_error", allocated_error),
                    ("p_pass_at_good", p_pass_at_good),
                    ("p_pass_at_bad", p_pass_at_bad),
                ] {
                    if fval.trim().is_empty() {
                        issues.push(PlanLintIssue {
                            category: "invalid_statistical_design".into(),
                            target: row.stage_key.as_str().to_owned(),
                            detail: format!("statistical design missing `{fname}`"),
                        });
                    }
                }
                let full_path = repo_root.join(script_path);
                match fs::read(&full_path) {
                    Ok(bytes) => {
                        let actual = blake3_wire_digest(&bytes);
                        if &actual != script_digest {
                            issues.push(PlanLintIssue {
                                category: "script_digest_mismatch".into(),
                                target: row.stage_key.as_str().to_owned(),
                                detail: format!(
                                    "{script_path} digest mismatch: expected {script_digest}, got {actual}"
                                ),
                            });
                        }
                    }
                    Err(e) => {
                        issues.push(PlanLintIssue {
                            category: "missing_oc_script".into(),
                            target: row.stage_key.as_str().to_owned(),
                            detail: format!("cannot read `{script_path}`: {e}"),
                        });
                    }
                }
                if !power_keys.contains(&row.stage_key) {
                    issues.push(PlanLintIssue {
                        category: "missing_power_register_row".into(),
                        target: row.stage_key.as_str().to_owned(),
                        detail: format!(
                            "statistical stage {} missing row in power_register.toml",
                            row.gate
                        ),
                    });
                }
                entry_counts.0 += 1;
            }
            StageDesignKind::ProducerRegistered {
                producer,
                expected_roster,
                mutated_controls,
            } => {
                let registrations =
                    read_roster(repo_root, &row.gate, expected_roster, mutated_controls)
                        .unwrap_or_else(|detail| {
                            issues.push(PlanLintIssue {
                                category: "invalid_roster".into(),
                                target: row.stage_key.as_str().to_owned(),
                                detail,
                            });
                            Vec::new()
                        });
                if !is_target {
                    issues.push(PlanLintIssue {
                        category: "wrong_milestone_kind".into(),
                        target: row.stage_key.as_str().to_owned(),
                        detail: "producer_registered is valid only at target milestone".into(),
                    });
                }
                if producer.trim().is_empty() {
                    issues.push(PlanLintIssue {
                        category: "missing_producer".into(),
                        target: row.stage_key.as_str().to_owned(),
                        detail: "producer_registered slot requires non-empty producer".into(),
                    });
                }
                let registered = |stages: &[Value]| {
                    !registrations.is_empty()
                        && registrations.iter().all(|registration| {
                            registration.as_object().is_some_and(|fields| {
                                stages.iter().any(|stage| {
                                    fields.iter().all(|(k, v)| stage.get(k) == Some(v))
                                })
                            })
                        })
                };
                if trust_root_stages.is_some_and(|stages| !registered(stages)) {
                    issues.push(PlanLintIssue {
                        category: "missing_producer_registration".into(),
                        target: row.stage_key.as_str().to_owned(),
                        detail: format!(
                            "producer {producer} has not registered {} in trust root",
                            row.gate
                        ),
                    });
                }
                entry_counts.1 += 1;
            }
            StageDesignKind::ProducerSlot {
                producer,
                design_milestone,
            } => {
                if is_target {
                    issues.push(PlanLintIssue {
                        category: "target_stage_lacks_design".into(),
                        target: row.stage_key.as_str().to_owned(),
                        detail: format!(
                            "target milestone {milestone} stage {} cannot remain a bare producer_slot",
                            row.gate
                        ),
                    });
                }
                if producer.trim().is_empty() {
                    issues.push(PlanLintIssue {
                        category: "missing_later_producer".into(),
                        target: row.stage_key.as_str().to_owned(),
                        detail: format!("later stage {} missing producer", row.gate),
                    });
                }
                if design_milestone.trim().is_empty() {
                    issues.push(PlanLintIssue {
                        category: "missing_design_milestone".into(),
                        target: row.stage_key.as_str().to_owned(),
                        detail: format!("later stage {} missing design_milestone", row.gate),
                    });
                }
                entry_counts.2 += 1;
            }
        }
    }

    // Verify every power_register row's pinned script digest against disk.
    for prow in power_rows {
        let full_path = repo_root.join(&prow.script_path);
        match fs::read(&full_path) {
            Ok(bytes) => {
                let actual = blake3_wire_digest(&bytes);
                if actual != prow.script_digest {
                    issues.push(PlanLintIssue {
                        category: "script_digest_mismatch".into(),
                        target: prow.stage_key.as_str().to_owned(),
                        detail: format!(
                            "power_register `{}` digest mismatch: expected {}, got {actual}",
                            prow.script_path, prow.script_digest
                        ),
                    });
                }
            }
            Err(e) => {
                issues.push(PlanLintIssue {
                    category: "missing_oc_script".into(),
                    target: prow.stage_key.as_str().to_owned(),
                    detail: format!("power_register cannot read `{}`: {e}", prow.script_path),
                });
            }
        }
    }

    let passed = issues.is_empty();
    PlanLintSummary {
        passed,
        exit_code: if passed { 0 } else { 8 },
        milestone: milestone.to_owned(),
        stage_count: rows.len(),
        counts_by_milestone: counts,
        issues,
    }
}

/// Extract all indexed `E###` table row IDs from `MOR_CASE.md`.
pub fn parse_mor_case_ids(mor_case_markdown: &str) -> BTreeSet<String> {
    let mut ids = BTreeSet::new();
    for line in mor_case_markdown.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix('|')
            && let Some((first, _)) = rest.split_once('|')
        {
            let cell = first.trim();
            if is_e_id(cell) {
                ids.insert(cell.to_owned());
            }
        }
    }
    ids
}

fn is_e_id(tok: &str) -> bool {
    let b = tok.as_bytes();
    b.len() == 4
        && b[0] == b'E'
        && b[1].is_ascii_digit()
        && b[2].is_ascii_digit()
        && b[3].is_ascii_digit()
}

/// Lint every `FACT`-labelled paragraph in `markdown` for a valid §S2 anchor:
/// 1. `E###` resolving to an indexed row in `mor_ids` (nonexistent `E###` always fails),
/// 2. `path:line@commit` (`>= 7` hex chars),
/// 3. backticked command or `command: ...`,
/// 4. `http(s)://...` URL accompanied by an explicit access date (`YYYY-MM-DD`; undated URL fails).
pub fn lint_fact_anchors(markdown: &str, mor_ids: &BTreeSet<String>) -> Vec<PlanLintIssue> {
    let mut failures = Vec::new();
    let mut in_fence = false;
    let mut para_start: Option<usize> = None;
    let mut para_buf = String::new();

    let mut check_para = |start_line: usize, para: &str| {
        if !paragraph_has_fact_label(para) {
            return;
        }
        let e_refs = extract_e_ids(para);
        let bad_e: Vec<&String> = e_refs.iter().filter(|id| !mor_ids.contains(*id)).collect();
        if !bad_e.is_empty() {
            failures.push(PlanLintIssue {
                category: "invalid_mor_case_anchor".into(),
                target: format!("line:{start_line}"),
                detail: format!(
                    "FACT cites nonexistent MOR_CASE anchor(s): {}",
                    bad_e
                        .iter()
                        .map(|s| s.as_str())
                        .collect::<Vec<_>>()
                        .join(", ")
                ),
            });
            return;
        }

        let has_valid_e = !e_refs.is_empty();
        let has_path_commit = path_line_commit_anchors(para).next().is_some();
        let has_cmd = has_command_anchor(para);
        let has_url = para.contains("https://") || para.contains("http://");
        let has_date = has_iso_or_named_date(para);

        if has_url && !has_date {
            failures.push(PlanLintIssue {
                category: "undated_url_anchor".into(),
                target: format!("line:{start_line}"),
                detail: "FACT contains URL anchor without an access date".into(),
            });
            return;
        }

        if !(has_valid_e || has_path_commit || has_cmd || (has_url && has_date)) {
            failures.push(PlanLintIssue {
                category: "unanchored_fact".into(),
                target: format!("line:{start_line}"),
                detail: "FACT paragraph lacks any valid anchor (E###, path:line@commit, command, or dated URL)".into(),
            });
        }
    };

    for (idx, line) in markdown.lines().enumerate() {
        let trimmed = line.trim();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if trimmed.is_empty() {
            if let Some(start) = para_start.take() {
                check_para(start, &para_buf);
                para_buf.clear();
            }
        } else {
            if para_start.is_none() {
                para_start = Some(idx + 1);
            } else {
                para_buf.push(' ');
            }
            para_buf.push_str(trimmed);
        }
    }
    if let Some(start) = para_start.take() {
        check_para(start, &para_buf);
    }

    failures
}

pub(crate) fn paragraph_has_fact_label(para: &str) -> bool {
    for prefix in [
        "FACT.",
        "FACT:",
        "FACT (",
        "FACT ·",
        "**FACT**",
        "**FACT.**",
        "**FACT (",
        "**FACT ·",
        "- FACT.",
        "- **FACT**",
        "- **FACT.**",
    ] {
        if para.starts_with(prefix) || para.contains(&format!(" {prefix}")) {
            return true;
        }
    }
    false
}

pub(crate) fn extract_e_ids(para: &str) -> Vec<String> {
    let bytes = para.as_bytes();
    let mut out = Vec::new();
    let mut i = 0;
    while i + 4 <= bytes.len() {
        if bytes[i] == b'E'
            && bytes[i + 1].is_ascii_digit()
            && bytes[i + 2].is_ascii_digit()
            && bytes[i + 3].is_ascii_digit()
        {
            let prev_ok = i == 0 || !bytes[i - 1].is_ascii_alphanumeric();
            let next_ok = i + 4 == bytes.len() || !bytes[i + 4].is_ascii_alphanumeric();
            if prev_ok && next_ok {
                out.push(para[i..i + 4].to_owned());
                i += 4;
                continue;
            }
        }
        i += 1;
    }
    out
}

/// Each `path:line@commit` anchor of `para`, as `(path:line, commit)`.
pub(crate) fn path_line_commit_anchors(para: &str) -> impl Iterator<Item = (&str, &str)> {
    para.split(|c: char| {
        c.is_whitespace() || matches!(c, '(' | ')' | '[' | ']' | ',' | ';' | '`' | '"' | '\'')
    })
    .filter_map(|tok| {
        let (place, commit) = tok.trim_end_matches(['.', ':', ';']).split_once('@')?;
        let (path, line) = place.rsplit_once(':')?;
        let is_anchor = (7..=40).contains(&commit.len())
            && commit.bytes().all(|b| b.is_ascii_hexdigit())
            && path.contains('.')
            && !line.is_empty()
            && line.bytes().all(|b| b.is_ascii_digit());
        is_anchor.then_some((place, commit))
    })
}

fn has_command_anchor(para: &str) -> bool {
    if para.contains("command:") {
        return true;
    }
    let mut parts = para.split('`');
    let _ = parts.next();
    while let Some(code) = parts.next() {
        let trimmed = code.trim();
        for cmd_prefix in [
            "cargo ",
            "fquarry ",
            "xtask ",
            "python3 ",
            "git ",
            "br ",
            "sysctl",
            "rg ",
            "rustc ",
            "fa ",
            "bash ",
            "tests/e2e/",
            "tools/oc/",
        ] {
            if trimmed.starts_with(cmd_prefix) {
                return true;
            }
        }
        let _ = parts.next();
    }
    false
}

fn has_iso_or_named_date(para: &str) -> bool {
    let b = para.as_bytes();
    for i in 0..b.len().saturating_sub(9) {
        if b[i] == b'2'
            && b[i + 1] == b'0'
            && b[i + 2].is_ascii_digit()
            && b[i + 3].is_ascii_digit()
            && b[i + 4] == b'-'
            && b[i + 5].is_ascii_digit()
            && b[i + 6].is_ascii_digit()
            && b[i + 7] == b'-'
            && b[i + 8].is_ascii_digit()
            && b[i + 9].is_ascii_digit()
        {
            let month = (b[i + 5] - b'0') * 10 + (b[i + 6] - b'0');
            let day = (b[i + 8] - b'0') * 10 + (b[i + 9] - b'0');
            if (1..=12).contains(&month) && (1..=31).contains(&day) {
                return true;
            }
        }
    }
    // Also recognize named English access dates ("November 28, 2026", "Nov 28, 2026") matching tools/oc/plan_lint.py.
    const MONTHS: &[&str] = &[
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let tokens: Vec<&str> = para.split_whitespace().collect();
    for win in tokens.windows(3) {
        if MONTHS.iter().any(|m| win[0].starts_with(m))
            && let Some(day_s) = win[1].strip_suffix(',')
            && !day_s.is_empty()
            && day_s.bytes().all(|c| c.is_ascii_digit())
            && let Ok(day) = day_s.parse::<u8>()
            && (1..=31).contains(&day)
        {
            let yr = win[2].trim_end_matches(['.', ')', ';', ',']);
            if yr.len() == 4 && yr.starts_with("20") && yr.bytes().all(|c| c.is_ascii_digit()) {
                return true;
            }
        }
    }
    false
}
