//! M0 `fquarry forecast` route handlers (`register`, `due`, `show`, `score`, `resolve`,
//! `audit`) backed by `fquarry-ledger::forecast_registry` (BD-020, §11.6).
//!
//! Agents cannot edit witness or outcome records: these routes strictly read, verify,
//! import, or resolve immutable manifests and emit §11.6 typed refusals + remedies:
//! - `FQUARRY-REF-221` (exit 6) -> `fquarry forecast show --opportunity ID`
//! - `FQUARRY-REF-222` (exit 8) -> `fquarry forecast audit --lane L --show-vintages`
//! - `FQUARRY-REF-223` (exit 4) -> `fquarry forecast lanes --show-power`
//! - `FQUARRY-REF-308` (exit 8) -> `fquarry forecast due --lane L`

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::ids::EvidenceCutId;
use fquarry_ledger::cas::{CasStore, StoreLimits};
use fquarry_ledger::forecast_registry::{
    EXPECTED_LANE_IDS, ForecastCommitment, ForecastRegistryError, ImportedForecastTape,
    MirrorSnapshotOutcome, OpportunityDisposition, OpportunityRoster, RawDay1Tape, RawTapeEntry,
    WitnessTrustConfig, audit_roster_coverage, decode_commitment_strict, import_day1_tape_into_cas,
    register_gate_fcst_03_dot_monitor, resolve_against_snapshot,
};
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::{DecodeBudget, canonicalize_jcs, from_strict_json};
use fquarry_wire::envelope::{Envelope, NextAction, ScopeKind};
use serde_json::{Value, json};

use crate::parser::ParsedCommand;
use crate::queries::QueryError;

const TAPE_BUDGET: DecodeBudget = DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 32, 16_384);

fn usage(msg: impl Into<String>) -> QueryError {
    QueryError {
        code: "FQUARRY-REF-492",
        exit: 2,
        message: msg.into(),
    }
}

fn io_err(msg: impl Into<String>) -> QueryError {
    QueryError {
        code: "FQUARRY-REF-235",
        exit: 5,
        message: msg.into(),
    }
}

fn render_registry_error(
    command: &ParsedCommand,
    err: ForecastRegistryError,
    world: WorldRef,
    synthetic: bool,
) -> Envelope<Value> {
    let mut env = crate::failure(
        &command.path,
        QueryError {
            code: err.code(),
            exit: err.exit_code(),
            message: err.message().to_owned(),
        },
    );
    env.world = world;
    env.synthetic = synthetic;
    let argv: Vec<String> = err
        .next_action()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    if !argv.is_empty() {
        env.next_actions = vec![NextAction {
            argv,
            requires: ScopeKind::ScopedRead,
        }];
    }
    env
}

/// Load a Day-1 tape directory (`roster.json`, `trust_root.json`, optional `dispositions.json`,
/// optional `entries/` with `<opp>/{commitment.json,distribution.bin,baseline.bin,inputs.bin,witness.json}`).
fn load_tape_from_dir(
    tape_dir: &Path,
    witness_config_override: Option<&Path>,
    baseline_override: Option<&str>,
) -> Result<(ImportedForecastTape, PathBuf), Result<ForecastRegistryError, QueryError>> {
    if !tape_dir.is_dir() {
        return Err(Err(io_err(format!(
            "forecast tape directory `{}` does not exist",
            tape_dir.display()
        ))));
    }
    let roster_raw_bytes = fs::read(tape_dir.join("roster.json")).map_err(|e| {
        Err(io_err(format!(
            "unable to read `{}`: {e}",
            tape_dir.join("roster.json").display()
        )))
    })?;
    let trust_path = witness_config_override
        .map(Path::to_path_buf)
        .unwrap_or_else(|| tape_dir.join("trust_root.json"));
    let trust_raw = fs::read(&trust_path).map_err(|_| {
        Ok(ForecastRegistryError::unwitnessed_or_late(
            format!(
                "independent witness trust root `{}` unavailable (OPEN-FCST-1)",
                trust_path.display()
            ),
            "RL-AGG-01",
        ))
    })?;
    let trust_jcs = canonicalize_jcs(&trust_raw, TAPE_BUDGET)
        .map_err(|e| Ok(ForecastRegistryError::wire(e.message)))?;
    let (trust, _): (WitnessTrustConfig, _) =
        from_strict_json(&trust_jcs, TAPE_BUDGET).map_err(|e| Ok(ForecastRegistryError::wire(e.message)))?;

    let mut explicit_dispositions: BTreeMap<String, OpportunityDisposition> = BTreeMap::new();
    let disp_path = tape_dir.join("dispositions.json");
    if disp_path.is_file() {
        let raw = fs::read(&disp_path)
            .map_err(|e| Err(io_err(format!("unable to read dispositions.json: {e}"))))?;
        let jcs = canonicalize_jcs(&raw, TAPE_BUDGET)
            .map_err(|e| Ok(ForecastRegistryError::wire(e.message)))?;
        let (parsed, _): (BTreeMap<String, OpportunityDisposition>, _) =
            from_strict_json(&jcs, TAPE_BUDGET)
                .map_err(|e| Ok(ForecastRegistryError::wire(e.message)))?;
        explicit_dispositions = parsed;
    }

    let mut entries = Vec::new();
    let entries_dir = tape_dir.join("entries");
    if entries_dir.is_dir() {
        let mut dirs: Vec<PathBuf> = fs::read_dir(&entries_dir)
            .map_err(|e| Err(io_err(format!("unable to read entries/: {e}"))))?
            .filter_map(|e| e.ok().map(|de| de.path()))
            .filter(|p| p.is_dir())
            .collect();
        dirs.sort();
        for dir in dirs {
            let read_req = |name: &str| -> Result<Vec<u8>, Result<ForecastRegistryError, QueryError>> {
                fs::read(dir.join(name)).map_err(|e| {
                    Err(io_err(format!(
                        "missing `{name}` in `{}`: {e}",
                        dir.display()
                    )))
                })
            };
            entries.push(RawTapeEntry {
                commitment_raw_bytes: read_req("commitment.json")?,
                distribution_bytes: read_req("distribution.bin")?,
                baseline_bytes: read_req("baseline.bin")?,
                input_bytes: read_req("inputs.bin")?,
                witness_raw_bytes: read_req("witness.json")?,
            });
        }
    }

    let cas_root = tape_dir.join("cas");
    let cas = CasStore::open(&cas_root, StoreLimits::default())
        .map_err(|e| Err(io_err(format!("CAS open failed: {e}"))))?;
    let cut = EvidenceCutId::new("cut.bd020.day1-import")
        .map_err(|_| Err(io_err("invalid import evidence cut id")))?;
    let tape = RawDay1Tape {
        roster_raw_bytes,
        entries,
        explicit_dispositions,
        is_original_capture: !tape_dir.join("NOT_ORIGINAL_CAPTURE").exists(),
    };
    let imported = import_day1_tape_into_cas(&cas, &tape, &trust, &cut, baseline_override)
        .map_err(Ok)?;
    Ok((imported, cas_root))
}

fn load_roster_only(tape_dir: &Path) -> Result<(OpportunityRoster, String), QueryError> {
    let raw = fs::read(tape_dir.join("roster.json")).map_err(|e| {
        io_err(format!(
            "unable to read `{}`: {e}",
            tape_dir.join("roster.json").display()
        ))
    })?;
    let jcs = canonicalize_jcs(&raw, TAPE_BUDGET).map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: e.message,
    })?;
    let (roster, _): (OpportunityRoster, _) =
        from_strict_json(&jcs, TAPE_BUDGET).map_err(|e| QueryError {
            code: "FQUARRY-REF-491",
            exit: 8,
            message: e.message,
        })?;
    let (_, digest) = roster.canonical_bytes_and_digest().map_err(|e| QueryError {
        code: e.code(),
        exit: e.exit_code(),
        message: e.message().to_owned(),
    })?;
    Ok((roster, digest.as_str().to_owned()))
}

/// Dispatch all six M0 `forecast.*` verbs owned by BD-020 (§11.6).
pub(crate) fn execute(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    if let Some(lane) = command.options.get("lane")
        && !EXPECTED_LANE_IDS.contains(&lane.as_str())
    {
        return Ok(render_registry_error(
            command,
            ForecastRegistryError::chronology_or_roster(
                format!("unregistered forecast lane `{lane}` (expected RL-AGG-01..05)"),
                "RL-AGG-01",
            ),
            WorldRef::Reality,
            false,
        ));
    }

    match command.path.as_str() {
        "forecast due" => handle_due(command),
        "forecast show" => handle_show(command),
        "forecast register" => handle_register(command),
        "forecast resolve" => handle_resolve(command),
        "forecast score" => handle_score(command),
        "forecast audit" => handle_audit(command),
        _ => Err(usage("unsupported forecast command")),
    }
}

fn handle_due(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let lane_filter = command.options.get("lane").map(String::as_str);
    let mut env = crate::base(&command.path);
    env.world = WorldRef::Reality;

    if let Some(dir) = command.options.get("tape-dir") {
        let (roster, digest) = load_roster_only(Path::new(dir))?;
        env.synthetic = roster.synthetic;
        let rows: Vec<&fquarry_ledger::forecast_registry::OpportunityRow> = roster
            .rows
            .iter()
            .filter(|r| r.due && lane_filter.is_none_or(|l| r.lane == l))
            .collect();
        env.data = Some(json!({
            "schema": "fquarry.forecast-due.v1",
            "roster_id": roster.roster_id,
            "roster_digest": digest,
            "lane_filter": lane_filter,
            "due_count": rows.len(),
            "opportunities": rows,
        }));
        return Ok(env);
    }

    // Without --tape-dir, return the registered public monitor lanes + GATE-FCST-03 status.
    let dot = register_gate_fcst_03_dot_monitor(0).map_err(|e| QueryError {
        code: e.code(),
        exit: e.exit_code(),
        message: e.message().to_owned(),
    })?;
    let lanes: Vec<&str> = EXPECTED_LANE_IDS
        .iter()
        .copied()
        .filter(|l| lane_filter.is_none_or(|f| *l == f))
        .collect();
    env.data = Some(json!({
        "schema": "fquarry.forecast-due.v1",
        "lane_filter": lane_filter,
        "registered_lanes": lanes,
        "due_count": 0,
        "note": "pass --tape-dir DIR to inspect frozen opportunities on an imported Day-1 tape",
        "dot_monitor": {
            "gate_id": dot.gate_id,
            "lane": dot.lane,
            "target_effective_items": dot.target_effective_items,
            "min_monthly_items_required": dot.min_monthly_items_required,
            "skill_claim_status": dot.skill_claim_status,
            "kill_rule": dot.kill_rule,
        },
    }));
    Ok(env)
}

fn handle_show(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let opp = command
        .options
        .get("opportunity")
        .ok_or_else(|| usage("forecast show requires --opportunity ID"))?;
    let tape_dir = command.options.get("tape-dir").map(Path::new);
    let mut env = crate::base(&command.path);
    env.world = WorldRef::Reality;

    if let Some(dir) = tape_dir {
        let (roster, digest) = load_roster_only(dir)?;
        env.synthetic = roster.synthetic;
        let Some(row) = roster.row_by_id(opp) else {
            return Ok(render_registry_error(
                command,
                ForecastRegistryError::chronology_or_roster(
                    format!("opportunity `{opp}` not found in frozen roster"),
                    "RL-AGG-01",
                ),
                WorldRef::Reality,
                roster.synthetic,
            ));
        };
        env.data = Some(json!({
            "schema": "fquarry.forecast-show.v1",
            "roster_digest": digest,
            "opportunity": row,
            "witness_editable_by_agent": false,
            "outcome_editable_by_agent": false,
        }));
        return Ok(env);
    }

    env.data = Some(json!({
        "schema": "fquarry.forecast-show.v1",
        "opportunity": opp,
        "status": "PassTapeDirToInspectFrozenRow",
        "witness_editable_by_agent": false,
        "outcome_editable_by_agent": false,
    }));
    Ok(env)
}

fn handle_register(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let opp = command
        .options
        .get("opportunity")
        .ok_or_else(|| usage("forecast register requires --opportunity ID"))?;
    let baseline = command.options.get("baseline").map(String::as_str);
    let witness_cfg = command.options.get("witness-config").map(Path::new);

    if let Some(dir) = command.options.get("tape-dir") {
        let imported = match load_tape_from_dir(Path::new(dir), witness_cfg, baseline) {
            Ok((imp, _)) => imp,
            Err(Ok(reg_err)) => {
                return Ok(render_registry_error(command, reg_err, WorldRef::Reality, false));
            }
            Err(Err(qerr)) => return Err(qerr),
        };
        let mut env = crate::base(&command.path);
        env.world = WorldRef::Reality;
        env.synthetic = imported.roster.synthetic;

        let Some(reg) = imported.registrations.get(opp) else {
            return Ok(render_registry_error(
                command,
                ForecastRegistryError::unwitnessed_or_late(
                    format!("no independently witnessed commitment found for `{opp}`"),
                    "RL-AGG-01",
                ),
                WorldRef::Reality,
                imported.roster.synthetic,
            ));
        };
        if let Some(dist_path) = command.options.get("dist") {
            let dist_bytes = fs::read(dist_path)
                .map_err(|e| io_err(format!("unable to read --dist `{dist_path}`: {e}")))?;
            let actual_digest =
                fquarry_wire::WireDigest::parse_hex(blake3::hash(&dist_bytes).to_hex().as_str())
                    .expect("valid blake3");
            if actual_digest != reg.distribution {
                return Ok(render_registry_error(
                    command,
                    ForecastRegistryError::unwitnessed_or_late(
                        format!(
                            "distribution stream digest {actual_digest} does not match committed {}",
                            reg.distribution
                        ),
                        &reg.lane,
                    ),
                    WorldRef::Reality,
                    imported.roster.synthetic,
                ));
            }
        }
        let row = imported.roster.row_by_id(opp).expect("validated row");
        env.data = Some(json!({
            "schema": "fquarry.forecast-register.v1",
            "opportunity": reg.opportunity,
            "lane": reg.lane,
            "frozen_commitment_digest": reg.commitment,
            "roster_digest": imported.roster_digest,
            "effective_cutoff_ns": row.intake_deadline_ns,
            "witness_id": reg.witness,
            "witness_upper_bound_ns": reg.witness_upper_bound_ns,
            "evidence_cut": reg.inputs,
            "baseline": reg.baseline,
            "witness_disposition": "VerifiedIndependentWitness",
            "cas_refs": {
                "commitment": reg.cas_commitment_ref,
                "distribution": reg.cas_distribution_ref,
                "baseline": reg.cas_baseline_ref,
                "inputs": reg.cas_inputs_ref,
                "witness": reg.cas_witness_ref,
            },
        }));
        return Ok(env);
    }

    // Standalone commitment check if --dist points to a raw ForecastCommitment JSON without witness -> REF-308.
    if let Some(dist_path) = command.options.get("dist") {
        let bytes = fs::read(dist_path)
            .map_err(|e| io_err(format!("unable to read --dist `{dist_path}`: {e}")))?;
        if let Ok((c, _, _)) = decode_commitment_strict(&bytes) {
            let _: ForecastCommitment = c;
        }
    }
    Ok(render_registry_error(
        command,
        ForecastRegistryError::unwitnessed_or_late(
            format!("cannot register `{opp}` without an independently witnessed --tape-dir and trust root (OPEN-FCST-1)"),
            "RL-AGG-01",
        ),
        WorldRef::Reality,
        false,
    ))
}

fn handle_resolve(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let lane = command
        .options
        .get("lane")
        .map(String::as_str)
        .unwrap_or("RL-AGG-01");
    let tape_dir = command
        .options
        .get("tape-dir")
        .ok_or_else(|| usage("forecast resolve requires --tape-dir DIR"))?;
    let snap_file = command
        .options
        .get("snapshot-file")
        .ok_or_else(|| usage("forecast resolve requires --snapshot-file FILE"))?;
    let witness_cfg = command.options.get("witness-config").map(Path::new);

    let (mut imported, _) = match load_tape_from_dir(Path::new(tape_dir), witness_cfg, None) {
        Ok(res) => res,
        Err(Ok(reg_err)) => {
            return Ok(render_registry_error(command, reg_err, WorldRef::Reality, false));
        }
        Err(Err(qerr)) => return Err(qerr),
    };

    let snap_raw = fs::read(snap_file)
        .map_err(|e| io_err(format!("unable to read snapshot `{snap_file}`: {e}")))?;
    let snap_jcs = canonicalize_jcs(&snap_raw, TAPE_BUDGET).map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: e.message,
    })?;
    let (snapshot, _): (MirrorSnapshotOutcome, _) =
        from_strict_json(&snap_jcs, TAPE_BUDGET).map_err(|e| QueryError {
            code: "FQUARRY-REF-491",
            exit: 8,
            message: e.message,
        })?;
    if let Some(expected_snap) = command.options.get("snapshot")
        && snapshot.artifact_digest.as_str() != expected_snap
    {
        return Ok(render_registry_error(
            command,
            ForecastRegistryError::chronology_or_roster(
                format!(
                    "--snapshot digest `{expected_snap}` does not match snapshot artifact {}",
                    snapshot.artifact_digest
                ),
                lane,
            ),
            WorldRef::Reality,
            imported.roster.synthetic,
        ));
    }

    match resolve_against_snapshot(&mut imported, &snapshot) {
        Ok(receipt) => {
            let mut env = crate::base(&command.path);
            env.world = WorldRef::Reality;
            env.synthetic = imported.roster.synthetic;
            env.data = Some(json!({
                "schema": "fquarry.forecast-resolve.v1",
                "roster_digest": imported.roster_digest,
                "evidence_cut": imported.evidence_cut,
                "receipt": receipt,
            }));
            Ok(env)
        }
        Err(err) => Ok(render_registry_error(
            command,
            err,
            WorldRef::Reality,
            imported.roster.synthetic,
        )),
    }
}

fn handle_score(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let lane = command
        .options
        .get("lane")
        .map(String::as_str)
        .unwrap_or("RL-AGG-04");
    let author = command.options.get("author").map(String::as_str);

    let dot = register_gate_fcst_03_dot_monitor(0).map_err(|e| QueryError {
        code: e.code(),
        exit: e.exit_code(),
        message: e.message().to_owned(),
    })?;

    // If caller requests promoted skill claim before target information (341 effective items),
    // refuse with FQUARRY-REF-223 (exit 4) -> `fquarry forecast lanes --show-power`.
    if command.flags.contains("require-promoted")
        && let Err(err) = dot.evaluate_promotion_eligibility(true)
    {
        return Ok(render_registry_error(command, err, WorldRef::Reality, false));
    }

    let mut env = crate::base(&command.path);
    env.world = WorldRef::Reality;
    env.data = Some(json!({
        "schema": "fquarry.forecast-score.v1",
        "lane": lane,
        "author": author,
        "claim_ceiling": "PublicMonitorLaneOnly",
        "operating_skill_claim": false,
        "dot_monitor": dot,
    }));
    Ok(env)
}

fn handle_audit(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let lane_filter = command.options.get("lane").map(String::as_str);
    let show_vintages = command.flags.contains("show-vintages");
    let witness_cfg = command.options.get("witness-config").map(Path::new);

    if let Some(dir) = command.options.get("tape-dir") {
        let (imported, _) = match load_tape_from_dir(Path::new(dir), witness_cfg, None) {
            Ok(res) => res,
            Err(Ok(reg_err)) => {
                return Ok(render_registry_error(command, reg_err, WorldRef::Reality, false));
            }
            Err(Err(qerr)) => return Err(qerr),
        };
        let audit = match audit_roster_coverage(&imported, false) {
            Ok(a) => a,
            Err(err) => {
                return Ok(render_registry_error(
                    command,
                    err,
                    WorldRef::Reality,
                    imported.roster.synthetic,
                ));
            }
        };
        let vintages: Vec<Value> = imported
            .roster
            .rows
            .iter()
            .filter(|r| lane_filter.is_none_or(|l| r.lane == l))
            .map(|r| {
                json!({
                    "opportunity": r.opportunity,
                    "lane": r.lane,
                    "target_vintage": r.outcome_vintage,
                    "disposition": imported.dispositions.get(&r.opportunity),
                    "intake_deadline_ns": r.intake_deadline_ns,
                    "earliest_disclosure_lower_bound_ns": r.earliest_disclosure_lower_bound_ns,
                })
            })
            .collect();
        let mut env = crate::base(&command.path);
        env.world = WorldRef::Reality;
        env.synthetic = imported.roster.synthetic;
        env.data = Some(json!({
            "schema": "fquarry.forecast-audit.v1",
            "roster_digest": imported.roster_digest,
            "evidence_cut": imported.evidence_cut,
            "coverage": audit,
            "show_vintages": show_vintages,
            "vintages": if show_vintages { Value::Array(vintages) } else { Value::Null },
        }));
        return Ok(env);
    }

    let mut env = crate::base(&command.path);
    env.world = WorldRef::Reality;
    env.data = Some(json!({
        "schema": "fquarry.forecast-audit.v1",
        "lane_filter": lane_filter,
        "show_vintages": show_vintages,
        "note": "pass --tape-dir DIR to audit roster coverage and vintages on an imported tape",
    }));
    Ok(env)
}
