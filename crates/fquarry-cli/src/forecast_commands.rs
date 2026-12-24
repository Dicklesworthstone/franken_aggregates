#![forbid(unsafe_code)]
//! M0 `fquarry forecast` route handlers (`register`, `due`, `show`, `score`, `resolve`,
//! `audit`) backed by `fquarry-ledger::forecast_registry` (BD-020, §11.6).
//!
//! Security & honesty guarantees:
//! - Witness trust roots are loaded ONLY from explicit `--witness-config` or
//!   `FQUARRY_FORECAST_WITNESS_CONFIG` (never from `tape_dir/trust_root.json`).
//! - Day-1 tapes are read strictly in canonical BD-048 layout (`tape_header.json`,
//!   `roster.json`, `commitments/<opp>/*`, `witnesses/<opp>.json` with its time proof
//!   `witnesses/<opp>.time.json`, `dispositions/<opp>.json`)
//!   and persisted into an append-only hash-chained [`ForecastTapeStore`].
//! - Resolutions verify archived snapshot bytes + publication witness, score strictly from
//!   committed CAS streams, persist immutable receipts, and never overwrite closed rows.
//! - Emits exact §11.6 typed refusals + remedies:
//!   - `FQUARRY-REF-221` (exit 6) -> `fquarry forecast show --opportunity ID`
//!   - `FQUARRY-REF-222` (exit 8) -> `fquarry forecast audit --lane L --show-vintages`, and for a
//!     name that the roster does not have -> `fquarry forecast due`
//!   - `FQUARRY-REF-223` (exit 4) -> `fquarry forecast lanes --show-power`
//!   - `FQUARRY-REF-308` (exit 8) -> `fquarry forecast due --lane L`

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::ids::EvidenceCutId;
use fquarry_core::money::ExactRatio;
use fquarry_ledger::forecast_registry::{
    BRIER_EXACT_RATIO_RULE, CRPS_DISCRETE_EXACT_RULE, DISCRETE_CALIBRATION_SCHEMA,
    DiscreteIntervalDiagnostic, EXPECTED_LANE_IDS, ForecastRegistration, ForecastRegistryError,
    ForecastTapeStore, LeadClass, MirrorSnapshotOutcome, OpportunityDisposition, OpportunityRoster,
    OpportunityRow, PairedDiscreteCalibration, WITNESS_CONFIG_ENV_VAR, WitnessTrustConfig,
    audit_roster_coverage, canonical_forecast_lanes_digest, decode_commitment_strict,
    load_external_witness_trust_config, read_bd048_tape_dir, read_witnessed_entry_dir,
    register_gate_fcst_03_dot_monitor,
};
use fquarry_wire::canonical::{DecodeBudget, canonicalize_jcs, from_strict_json};
use fquarry_wire::envelope::{Envelope, NextAction, ScopeKind};
use fquarry_wire::exact::ExactRatio as WireRatio;
use fquarry_wire::time_anchor::AnchorPolicy;
use fquarry_wire::{WireDigest, WorldRef};
use serde::Serialize;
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

/// Options that each handler below may read. `option` serves no other name, and a test keeps this
/// table equal to `registries/verbs.toml`, so a handler cannot depend on an option that the
/// parser refuses (`forecast score --witness-config` was one, BD-020).
const HANDLER_OPTIONS: [(&str, &[&str]); 6] = [
    ("forecast.audit", &["lane", "tape-dir", "witness-config"]),
    ("forecast.due", &["lane", "tape-dir"]),
    (
        "forecast.register",
        &[
            "baseline",
            "dist",
            "entry-dir",
            "opportunity",
            "tape-dir",
            "witness-config",
        ],
    ),
    (
        "forecast.resolve",
        &[
            "lane",
            "snapshot",
            "snapshot-file",
            "tape-dir",
            "witness-config",
        ],
    ),
    (
        "forecast.score",
        &["author", "lane", "tape-dir", "witness-config"],
    ),
    ("forecast.show", &["opportunity", "tape-dir"]),
];

fn declares_option(verb: &str, name: &str) -> bool {
    HANDLER_OPTIONS
        .iter()
        .any(|(id, names)| *id == verb && names.contains(&name))
}

/// Read one option. An undeclared name is a programming error: it panics in debug and test builds.
fn option<'a>(command: &'a ParsedCommand, name: &str) -> Option<&'a str> {
    debug_assert!(
        declares_option(&command.id, name),
        "`{}` reads undeclared option `{name}`",
        command.id
    );
    command.options.get(name).map(String::as_str)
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
    let mut argv: Vec<String> = err
        .next_action()
        .split_whitespace()
        .map(str::to_owned)
        .collect();
    // The remedy is about the same tape. Without it `forecast audit` is refused with itself as the remedy.
    if let [_, group, verb, ..] = argv.as_slice() {
        let remedy = format!("{group}.{verb}");
        for name in ["tape-dir", "witness-config"] {
            if let Some(value) = command.options.get(name)
                && declares_option(&remedy, name)
            {
                argv.extend([format!("--{name}"), value.clone()]);
            }
        }
    }
    if !argv.is_empty() {
        env.next_actions = vec![NextAction {
            argv,
            requires: ScopeKind::ScopedRead,
        }];
    }
    env
}

fn resolve_external_trust(
    command: &ParsedCommand,
    policy: &AnchorPolicy,
    lane: &str,
) -> Result<WitnessTrustConfig, ForecastRegistryError> {
    let cli_path = option(command, "witness-config").map(Path::new);
    let env_path = std::env::var(WITNESS_CONFIG_ENV_VAR).ok();
    // CLI live routes NEVER enable synthetic fixture mode automatically.
    let mut trust = load_external_witness_trust_config(cli_path, env_path.as_deref(), false, lane)?;
    trust.anchor_policy = *policy;
    Ok(trust)
}

fn import_or_verify_bd048_store(
    tape_dir: &Path,
    trust: &WitnessTrustConfig,
) -> Result<ForecastTapeStore, Result<ForecastRegistryError, QueryError>> {
    if !tape_dir.is_dir() {
        return Err(Err(io_err(format!(
            "forecast tape directory `{}` does not exist",
            tape_dir.display()
        ))));
    }
    let raw_tape = read_bd048_tape_dir(tape_dir, trust, false, None).map_err(|e| {
        if e.exit_code() == 5 {
            Err(io_err(e.message().to_owned()))
        } else {
            Ok(e)
        }
    })?;
    let cut = EvidenceCutId::new("cut.bd020.day1-import")
        .map_err(|_| Err(io_err("invalid import evidence cut id")))?;
    let store_dir = ForecastTapeStore::store_dir_for_tape(tape_dir);
    ForecastTapeStore::import_or_verify(&store_dir, &raw_tape, trust, &cut, false, None).map_err(
        |e| {
            if e.exit_code() == 5 {
                Err(io_err(e.message().to_owned()))
            } else {
                Ok(e)
            }
        },
    )
}

fn load_roster_only(tape_dir: &Path) -> Result<(OpportunityRoster, String), QueryError> {
    let roster_path = tape_dir.join("roster.json");
    let raw = fs::read(&roster_path)
        .map_err(|e| io_err(format!("unable to read `{}`: {e}", roster_path.display())))?;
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
    let expected_lanes = canonical_forecast_lanes_digest();
    let (_, digest) = roster
        .canonical_bytes_and_digest(Some(&expected_lanes))
        .map_err(|e| QueryError {
            code: e.code(),
            exit: e.exit_code(),
            message: e.message().to_owned(),
        })?;
    Ok((roster, digest.as_str().to_owned()))
}

/// Locate the archived resolving artifact bytes corresponding to a `MirrorSnapshotOutcome`.
///
/// Checks in deterministic order inside the snapshot file's directory:
/// 1. `<snap_dir>/<artifact_digest>.json`
/// 2. `<snap_dir>/<artifact_digest>.bin`
/// 3. `<snap_file>.artifact.json`
fn load_snapshot_artifact_bytes(
    snap_file: &Path,
    artifact_digest_hex: &str,
    lane: &str,
) -> Result<(PathBuf, Vec<u8>), ForecastRegistryError> {
    let parent = snap_file.parent().unwrap_or_else(|| Path::new("."));
    let mut candidates = vec![
        parent.join(format!("{artifact_digest_hex}.json")),
        parent.join(format!("{artifact_digest_hex}.bin")),
    ];
    if let Some(fname) = snap_file.file_name().and_then(|n| n.to_str()) {
        candidates.push(parent.join(format!("{fname}.artifact.json")));
    }
    for cand in &candidates {
        if let Ok(meta) = fs::symlink_metadata(cand) {
            if !meta.file_type().is_file() {
                return Err(ForecastRegistryError::chronology_or_roster(
                    format!(
                        "archived snapshot artifact `{}` must be a regular non-symlink file",
                        cand.display()
                    ),
                    lane,
                ));
            }
            let bytes = fs::read(cand).map_err(|e| {
                ForecastRegistryError::io(format!(
                    "unable to read archived snapshot artifact `{}`: {e}",
                    cand.display()
                ))
            })?;
            return Ok((cand.clone(), bytes));
        }
    }
    Err(ForecastRegistryError::chronology_or_roster(
        format!(
            "archived snapshot artifact bytes for `{artifact_digest_hex}` not found alongside `{}` (ADR-FCST-02)",
            snap_file.display()
        ),
        lane,
    ))
}

/// Dispatch all six M0 `forecast.*` verbs owned by BD-020 (§11.6).
pub(crate) fn execute(
    command: &ParsedCommand,
    policy: &AnchorPolicy,
) -> Result<Envelope<Value>, QueryError> {
    // Two verbs take no lane, so this reads whatever the parser admitted.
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
        "forecast register" => handle_register(command, policy),
        "forecast resolve" => handle_resolve(command, policy),
        "forecast score" => handle_score(command, policy),
        "forecast audit" => handle_audit(command, policy),
        _ => Err(usage("unsupported forecast command")),
    }
}

/// One due row, in the same shape with and without a journal. `disposition` is null while no journal records one.
#[derive(Serialize)]
struct DueRow<'a> {
    #[serde(flatten)]
    row: &'a OpportunityRow,
    disposition: Option<&'a OpportunityDisposition>,
}

fn due_rows<'a>(
    roster: &'a OpportunityRoster,
    lane: Option<&str>,
    journal: Option<&'a BTreeMap<String, OpportunityDisposition>>,
) -> Vec<DueRow<'a>> {
    roster
        .rows
        .iter()
        .filter(|row| row.due && lane.is_none_or(|lane| row.lane == lane))
        .map(|row| DueRow {
            row,
            disposition: journal.and_then(|recorded| recorded.get(&row.opportunity)),
        })
        .collect()
}

fn handle_due(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let lane_filter = option(command, "lane");
    let mut env = crate::base(&command.path);
    env.world = WorldRef::Reality;

    if let Some(dir) = option(command, "tape-dir") {
        let tape_path = Path::new(dir);
        let store_dir = ForecastTapeStore::store_dir_for_tape(tape_path);
        if ForecastTapeStore::exists_at(&store_dir) {
            let store = match ForecastTapeStore::open_existing(&store_dir) {
                Ok(s) => s,
                Err(e) => return Ok(render_registry_error(command, e, WorldRef::Reality, false)),
            };
            let state = store.state();
            env.synthetic = state.roster.synthetic;
            let rows = due_rows(&state.roster, lane_filter, Some(&state.dispositions));
            env.data = Some(json!({
                "schema": "fquarry.forecast-due.v1",
                "roster_id": state.roster.roster_id,
                "roster_digest": state.roster_digest,
                "journal_head": store.head().head_digest,
                "lane_filter": lane_filter,
                "due_count": rows.len(),
                "opportunities": rows,
            }));
            return Ok(env);
        }

        let (roster, digest) = load_roster_only(tape_path)?;
        env.synthetic = roster.synthetic;
        let rows = due_rows(&roster, lane_filter, None);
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

    // Without --tape-dir, return the registered public monitor lanes + GATE-FCST-03 status
    // (remedy target of FQUARRY-REF-308).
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

/// The roster is not given or does not have the name. `forecast due` lists the names of a roster and needs no trust root,
/// which the registered remedy `forecast audit` does.
fn unknown_opportunity(
    command: &ParsedCommand,
    message: String,
    synthetic: bool,
) -> Envelope<Value> {
    let refused = ForecastRegistryError::chronology_or_roster(message, "RL-AGG-01");
    let mut env = render_registry_error(command, refused, WorldRef::Reality, synthetic);
    let mut argv = ["fquarry", "forecast", "due"].map(str::to_owned).to_vec();
    if let Some(dir) = option(command, "tape-dir") {
        argv.extend(["--tape-dir".to_owned(), dir.to_owned()]);
    }
    env.next_actions = vec![NextAction {
        argv,
        requires: ScopeKind::ScopedRead,
    }];
    env
}

fn handle_show(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let opp = option(command, "opportunity")
        .ok_or_else(|| usage("forecast show requires --opportunity ID"))?;
    let Some(dir) = option(command, "tape-dir") else {
        let message = format!(
            "cannot inspect frozen opportunity `{opp}` without --tape-dir DIR (fail closed; never echo unverified opportunity IDs)"
        );
        return Ok(unknown_opportunity(command, message, false));
    };

    let tape_path = Path::new(dir);
    let store_dir = ForecastTapeStore::store_dir_for_tape(tape_path);
    let mut env = crate::base(&command.path);
    env.world = WorldRef::Reality;

    if ForecastTapeStore::exists_at(&store_dir) {
        let store = match ForecastTapeStore::open_existing(&store_dir) {
            Ok(s) => s,
            Err(e) => return Ok(render_registry_error(command, e, WorldRef::Reality, false)),
        };
        let state = store.state();
        env.synthetic = state.roster.synthetic;
        let Some(row) = state.roster.row_by_id(opp) else {
            let message = format!("opportunity `{opp}` not found in frozen roster");
            return Ok(unknown_opportunity(
                command,
                message,
                state.roster.synthetic,
            ));
        };
        let summary = match store.committed_summary(opp) {
            Ok(summary) => summary,
            Err(e) => {
                let synthetic = state.roster.synthetic;
                return Ok(render_registry_error(
                    command,
                    e,
                    WorldRef::Reality,
                    synthetic,
                ));
            }
        };
        let absent_because = match &summary {
            Some(_) => None,
            None if state.registrations.contains_key(opp) => {
                Some("the scoring rule of this row has no distribution to summarize")
            }
            None => Some("no witnessed forecast is registered for this row"),
        };
        env.data = Some(json!({
            "schema": "fquarry.forecast-show.v1",
            "roster_digest": state.roster_digest,
            "journal_head": store.head().head_digest,
            "opportunity": row,
            "forecast": summary.map(|pair| json!({
                "unit": row.publisher_unit,
                "quantile_rule": "InverseCdfEqualTailed",
                "committed": pair.forecast,
                "baseline": pair.baseline,
            })),
            "forecast_absent_because": absent_because,
            "registration": state.registrations.get(opp),
            "disposition": state.dispositions.get(opp),
            "receipt": state.receipts.get(opp),
            "witness_editable_by_agent": false,
            "outcome_editable_by_agent": false,
        }));
        return Ok(env);
    }

    let (roster, digest) = load_roster_only(tape_path)?;
    env.synthetic = roster.synthetic;
    let Some(row) = roster.row_by_id(opp) else {
        let message = format!("opportunity `{opp}` not found in frozen roster");
        return Ok(unknown_opportunity(command, message, roster.synthetic));
    };
    env.data = Some(json!({
        "schema": "fquarry.forecast-show.v1",
        "roster_digest": digest,
        "opportunity": row,
        "forecast": null,
        "forecast_absent_because": "the witnesses of this tape have not been checked yet; `fquarry forecast audit --tape-dir DIR --witness-config FILE` checks them",
        "witness_editable_by_agent": false,
        "outcome_editable_by_agent": false,
    }));
    Ok(env)
}

fn handle_register(
    command: &ParsedCommand,
    policy: &AnchorPolicy,
) -> Result<Envelope<Value>, QueryError> {
    let opp = option(command, "opportunity")
        .ok_or_else(|| usage("forecast register requires --opportunity ID"))?;
    let baseline = option(command, "baseline");

    let Some(dir) = option(command, "tape-dir") else {
        return Ok(render_registry_error(
            command,
            ForecastRegistryError::unwitnessed_or_late(
                format!(
                    "cannot register `{opp}` without an independently witnessed BD-048 --tape-dir and external --witness-config (OPEN-FCST-1)"
                ),
                "RL-AGG-01",
            ),
            WorldRef::Reality,
            false,
        ));
    };

    let trust = match resolve_external_trust(command, policy, "RL-AGG-01") {
        Ok(t) => t,
        Err(err) => {
            return Ok(render_registry_error(
                command,
                err,
                WorldRef::Reality,
                false,
            ));
        }
    };

    let mut store = match import_or_verify_bd048_store(Path::new(dir), &trust) {
        Ok(s) => s,
        Err(Ok(reg_err)) => {
            return Ok(render_registry_error(
                command,
                reg_err,
                WorldRef::Reality,
                false,
            ));
        }
        Err(Err(qerr)) => return Err(qerr),
    };
    let mut registration_action = "ImportedRegistration";
    if let Some(entry_dir) = option(command, "entry-dir") {
        let admission = (|| {
            let entry = read_witnessed_entry_dir(Path::new(entry_dir))?;
            let (commitment, _, _) = decode_commitment_strict(&entry.commitment_raw_bytes)?;
            if commitment.opportunity != opp {
                return Err(ForecastRegistryError::baseline_conflict(
                    "--opportunity does not match the witnessed commitment",
                    opp,
                ));
            }
            let row = store.state().roster.row_by_id(opp).ok_or_else(|| {
                ForecastRegistryError::chronology_or_roster(
                    "witnessed registration is absent from the frozen opportunity roster",
                    &commitment.lane,
                )
            })?;
            if let Some(offered) = baseline
                && (offered != row.scoring_baseline.baseline_id || offered != commitment.baseline)
            {
                return Err(ForecastRegistryError::baseline_conflict(
                    "--baseline differs from the witnessed commitment or frozen opportunity",
                    opp,
                ));
            }
            if let Some(dist_path) = option(command, "dist") {
                let bytes = fs::read(dist_path).map_err(|e| {
                    ForecastRegistryError::io(format!("unable to read --dist: {e}"))
                })?;
                if bytes != entry.distribution_bytes {
                    return Err(ForecastRegistryError::unwitnessed_or_late(
                        "--dist does not match the witnessed distribution bytes",
                        &commitment.lane,
                    ));
                }
            }
            store.register_witnessed_entry(&entry, &trust, false)
        })();
        match admission {
            Ok((_, was_new)) => {
                registration_action = if was_new { "Appended" } else { "ExactRetry" };
            }
            Err(err) => {
                return Ok(render_registry_error(
                    command,
                    err,
                    WorldRef::Reality,
                    store.state().roster.synthetic,
                ));
            }
        }
    }
    let state = store.state();
    let mut env = crate::base(&command.path);
    env.world = WorldRef::Reality;
    env.synthetic = state.roster.synthetic;

    let Some(reg) = state.registrations.get(opp) else {
        return Ok(render_registry_error(
            command,
            ForecastRegistryError::unwitnessed_or_late(
                format!("no independently witnessed commitment found for `{opp}`"),
                "RL-AGG-01",
            ),
            WorldRef::Reality,
            state.roster.synthetic,
        ));
    };
    let row = state.roster.row_by_id(opp).expect("validated row");

    // Scope --baseline conflict check strictly to the requested `--opportunity` (never globally).
    if let Some(offered_base) = baseline
        && (offered_base != row.scoring_baseline.baseline_id || offered_base != reg.baseline)
    {
        return Ok(render_registry_error(
            command,
            ForecastRegistryError::baseline_conflict(
                format!(
                    "scoring baseline `{offered_base}` conflicts with frozen baseline `{}` for `{opp}`",
                    row.scoring_baseline.baseline_id
                ),
                opp,
            ),
            WorldRef::Reality,
            state.roster.synthetic,
        ));
    }

    if let Some(dist_path) = option(command, "dist")
        && option(command, "entry-dir").is_none()
    {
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
                state.roster.synthetic,
            ));
        }
    }

    env.data = Some(json!({
        "schema": "fquarry.forecast-register.v1",
        "registration_action": registration_action,
        "opportunity": reg.opportunity,
        "lane": reg.lane,
        "frozen_commitment_digest": reg.commitment,
        "roster_digest": state.roster_digest,
        "journal_head": store.head().head_digest,
        "journal_seq": store.head().seq,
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
            "time_evidence": reg.cas_time_evidence_ref,
        },
    }));
    Ok(env)
}

fn handle_resolve(
    command: &ParsedCommand,
    policy: &AnchorPolicy,
) -> Result<Envelope<Value>, QueryError> {
    let req_lane = option(command, "lane");
    let err_lane = req_lane.unwrap_or("RL-AGG-01");
    let tape_dir = option(command, "tape-dir")
        .ok_or_else(|| usage("forecast resolve requires --tape-dir DIR"))?;
    let snap_file = option(command, "snapshot-file")
        .ok_or_else(|| usage("forecast resolve requires --snapshot-file FILE"))?;

    let trust = match resolve_external_trust(command, policy, err_lane) {
        Ok(t) => t,
        Err(err) => {
            return Ok(render_registry_error(
                command,
                err,
                WorldRef::Reality,
                false,
            ));
        }
    };

    let mut store = match import_or_verify_bd048_store(Path::new(tape_dir), &trust) {
        Ok(s) => s,
        Err(Ok(reg_err)) => {
            return Ok(render_registry_error(
                command,
                reg_err,
                WorldRef::Reality,
                false,
            ));
        }
        Err(Err(qerr)) => return Err(qerr),
    };

    let snap_path = Path::new(snap_file);
    let snap_raw = fs::read(snap_path)
        .map_err(|e| io_err(format!("unable to read snapshot `{snap_file}`: {e}")))?;
    let snap_jcs = canonicalize_jcs(&snap_raw, TAPE_BUDGET).map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: e.message,
    })?;
    let (snapshot, _): (MirrorSnapshotOutcome, _) = from_strict_json(&snap_jcs, TAPE_BUDGET)
        .map_err(|e| QueryError {
            code: "FQUARRY-REF-491",
            exit: 8,
            message: e.message,
        })?;

    // Enforce CLI `--lane` matches snapshot lane when provided.
    if let Some(lane_opt) = req_lane
        && snapshot.lane != lane_opt
    {
        return Ok(render_registry_error(
            command,
            ForecastRegistryError::chronology_or_roster(
                format!(
                    "--lane `{lane_opt}` disagrees with snapshot lane `{}` for `{}`",
                    snapshot.lane, snapshot.opportunity
                ),
                lane_opt,
            ),
            WorldRef::Reality,
            store.state().roster.synthetic,
        ));
    }

    // Load & hash actual archived snapshot artifact bytes (never echo JSON digest alone!).
    let (_artifact_path, artifact_bytes) = match load_snapshot_artifact_bytes(
        snap_path,
        snapshot.artifact_digest.as_str(),
        err_lane,
    ) {
        Ok(v) => v,
        Err(err) => {
            if err.exit_code() == 5 {
                return Err(io_err(err.message().to_owned()));
            }
            return Ok(render_registry_error(
                command,
                err,
                WorldRef::Reality,
                store.state().roster.synthetic,
            ));
        }
    };
    let actual_artifact_hex = blake3::hash(&artifact_bytes).to_hex().to_string();
    if let Some(expected_snap) = option(command, "snapshot")
        && (actual_artifact_hex != expected_snap
            || snapshot.artifact_digest.as_str() != expected_snap)
    {
        return Ok(render_registry_error(
            command,
            ForecastRegistryError::chronology_or_roster(
                format!(
                    "--snapshot digest `{expected_snap}` does not match archived artifact bytes {actual_artifact_hex} (declared {})",
                    snapshot.artifact_digest
                ),
                err_lane,
            ),
            WorldRef::Reality,
            store.state().roster.synthetic,
        ));
    }

    match store.resolve_against_snapshot(&snapshot, &artifact_bytes, &trust, false) {
        Ok(receipt) => {
            let mut env = crate::base(&command.path);
            env.world = WorldRef::Reality;
            env.synthetic = store.state().roster.synthetic;
            env.data = Some(json!({
                "schema": "fquarry.forecast-resolve.v1",
                "roster_digest": store.state().roster_digest,
                "evidence_cut": store.state().evidence_cut,
                "journal_head": store.head().head_digest,
                "journal_seq": store.head().seq,
                "receipt": receipt,
            }));
            Ok(env)
        }
        Err(err) => Ok(render_registry_error(
            command,
            err,
            WorldRef::Reality,
            store.state().roster.synthetic,
        )),
    }
}

/// Available-case losses share a sum only within the same declared target and policy.
/// Periods remain visible observations, never independent information by assumption.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
struct ScoreScope {
    lane: String,
    author: String,
    publisher: String,
    series: String,
    support: String,
    publisher_unit: String,
    target_vintage: String,
    resolver: String,
    scoring_rule: String,
    baseline: String,
    segment: String,
    lead_class: LeadClass,
    model: WireDigest,
}

#[derive(Default)]
struct ScoreTotals {
    registered_count: usize,
    scored_count: usize,
    forecast: u128,
    baseline: u128,
    brier: Option<RationalLossTotals>,
    crps: Option<RationalLossTotals>,
    calibration: Vec<PairedDiscreteCalibration>,
    periods: BTreeSet<String>,
    opportunities: BTreeSet<String>,
}

#[derive(Clone, Copy)]
struct RationalLossTotals {
    forecast: ExactRatio,
    baseline: ExactRatio,
}

#[derive(Default)]
struct IntervalTotals {
    covered: usize,
    width: u128,
    score: u128,
}

impl IntervalTotals {
    fn add(
        &mut self,
        interval: &DiscreteIntervalDiagnostic,
        lane: &str,
    ) -> Result<(), ForecastRegistryError> {
        let overflow = || {
            ForecastRegistryError::chronology_or_roster(
                "scoped interval width or score total exceeds the exact u128 range",
                lane,
            )
        };
        let width = self
            .width
            .checked_add(interval.width_scaled.0)
            .ok_or_else(overflow)?;
        let score = self
            .score
            .checked_add(interval.interval_score_scaled.0)
            .ok_or_else(overflow)?;
        self.width = width;
        self.score = score;
        self.covered += usize::from(interval.covered);
        Ok(())
    }

    fn render(&self, denominator: usize, lane: &str) -> Result<Value, ForecastRegistryError> {
        let coverage = ExactRatio::new(self.covered as i128, denominator as u128)
            .map_err(|_| ratio_arithmetic_error(lane))?;
        Ok(json!({
            "covered_count": self.covered,
            "coverage": coverage,
            "sum_width_scaled": self.width.to_string(),
            "sum_interval_score_scaled": self.score.to_string(),
        }))
    }
}

fn render_interval_calibration(
    observations: &[PairedDiscreteCalibration],
    registered_count: usize,
    lane: &str,
) -> Result<Option<Value>, ForecastRegistryError> {
    let Some(first) = observations.first() else {
        return Ok(None);
    };
    let denominator = observations.len();
    let mut levels = Vec::with_capacity(3);
    for index in 0..3 {
        let mut forecast = IntervalTotals::default();
        let mut baseline = IntervalTotals::default();
        for observation in observations {
            forecast.add(&observation.forecast.intervals[index], lane)?;
            baseline.add(&observation.baseline.intervals[index], lane)?;
        }
        levels.push(json!({
            "nominal_coverage": first.forecast.intervals[index].nominal_coverage,
            "denominator": denominator,
            "forecast": forecast.render(denominator, lane)?,
            "baseline": baseline.render(denominator, lane)?,
            "net_interval_score_improvement_scaled": signed_loss_difference(baseline.score, forecast.score),
        }));
    }
    Ok(Some(json!({
        "schema": DISCRETE_CALIBRATION_SCHEMA,
        "quantile_rule": "InverseCdfEqualTailed",
        "coverage_rule": "InclusiveEndpoints",
        "pit_rule": "BoundsF(yMinus),F(y)",
        "score_status": "AvailableCaseDescriptiveOnly",
        "denominator": denominator,
        "unscored_registered_count": registered_count - denominator,
        "levels": levels,
        "observations": observations,
    })))
}

fn ratio_arithmetic_error(lane: &str) -> ForecastRegistryError {
    ForecastRegistryError::chronology_or_roster(
        "scoped proper-score losses exceed the exact ratio representation",
        lane,
    )
}

#[derive(Clone, Copy)]
enum RatioScoreKind {
    Brier,
    Crps,
}

impl RationalLossTotals {
    fn render(
        self,
        count: usize,
        lane: &str,
        kind: RatioScoreKind,
    ) -> Result<Value, ForecastRegistryError> {
        let per_item =
            ExactRatio::new(1, count as u128).map_err(|_| ratio_arithmetic_error(lane))?;
        let improvement = self
            .baseline
            .checked_sub(self.forecast)
            .map_err(|_| ratio_arithmetic_error(lane))?;
        let mean_forecast = self
            .forecast
            .checked_mul(per_item)
            .map_err(|_| ratio_arithmetic_error(lane))?;
        let mean_baseline = self
            .baseline
            .checked_mul(per_item)
            .map_err(|_| ratio_arithmetic_error(lane))?;
        let mean_improvement = improvement
            .checked_mul(per_item)
            .map_err(|_| ratio_arithmetic_error(lane))?;
        if matches!(kind, RatioScoreKind::Crps) {
            return Ok(json!({
                "sum_forecast_loss_scaled": self.forecast,
                "sum_baseline_loss_scaled": self.baseline,
                "net_improvement_scaled": improvement,
                "mean_forecast_loss_scaled": mean_forecast,
                "mean_baseline_loss_scaled": mean_baseline,
                "mean_improvement_scaled": mean_improvement,
            }));
        }
        Ok(json!({
            "sum_forecast_loss": self.forecast,
            "sum_baseline_loss": self.baseline,
            "net_improvement": improvement,
            "mean_forecast_loss": mean_forecast,
            "mean_baseline_loss": mean_baseline,
            "mean_improvement": mean_improvement,
        }))
    }
}

impl ScoreTotals {
    fn add_loss(
        &mut self,
        forecast: u128,
        baseline: u128,
        lane: &str,
    ) -> Result<(), ForecastRegistryError> {
        if self.brier.is_some() || self.crps.is_some() {
            return Err(ForecastRegistryError::chronology_or_roster(
                "point and proper-score losses cannot share a score cohort",
                lane,
            ));
        }
        let overflow = || {
            ForecastRegistryError::chronology_or_roster(
                "scoped forecast loss total exceeds the exact u128 range",
                lane,
            )
        };
        let forecast = self.forecast.checked_add(forecast).ok_or_else(overflow)?;
        let baseline = self.baseline.checked_add(baseline).ok_or_else(overflow)?;
        self.forecast = forecast;
        self.baseline = baseline;
        self.scored_count += 1;
        Ok(())
    }

    fn add_ratio_loss(
        &mut self,
        forecast: WireRatio,
        baseline: WireRatio,
        lane: &str,
        kind: RatioScoreKind,
    ) -> Result<(), ForecastRegistryError> {
        let slot = match kind {
            RatioScoreKind::Brier => &mut self.brier,
            RatioScoreKind::Crps => &mut self.crps,
        };
        if self.scored_count != 0 && slot.is_none() {
            return Err(ForecastRegistryError::chronology_or_roster(
                "different scoring rules cannot share a score cohort",
                lane,
            ));
        }
        let forecast = ExactRatio::from(forecast);
        let baseline = ExactRatio::from(baseline);
        let totals = (*slot).unwrap_or(RationalLossTotals {
            forecast: ExactRatio::from_integer(0),
            baseline: ExactRatio::from_integer(0),
        });
        let forecast = totals
            .forecast
            .checked_add(forecast)
            .map_err(|_| ratio_arithmetic_error(lane))?;
        let baseline = totals
            .baseline
            .checked_add(baseline)
            .map_err(|_| ratio_arithmetic_error(lane))?;
        *slot = Some(RationalLossTotals { forecast, baseline });
        self.scored_count += 1;
        Ok(())
    }

    fn render(self, scope: ScoreScope) -> Result<Value, ForecastRegistryError> {
        let has_scores = self.scored_count != 0;
        let has_mae_scores = has_scores && scope.scoring_rule == "mae_exact_scaled";
        let brier = self
            .brier
            .map(|totals| totals.render(self.scored_count, &scope.lane, RatioScoreKind::Brier))
            .transpose()?;
        let crps = self
            .crps
            .map(|totals| totals.render(self.scored_count, &scope.lane, RatioScoreKind::Crps))
            .transpose()?;
        let calibration =
            render_interval_calibration(&self.calibration, self.registered_count, &scope.lane)?;
        Ok(json!({
            "scope": scope,
            "registered_count": self.registered_count,
            "scored_count": self.scored_count,
            "periods": self.periods,
            "opportunities": self.opportunities,
            "score_status": if has_scores { "AvailableCaseDescriptiveOnly" } else { "AwaitingResolvedOutcomes" },
            "sum_abs_error_forecast_scaled": has_mae_scores.then(|| self.forecast.to_string()),
            "sum_abs_error_baseline_scaled": has_mae_scores.then(|| self.baseline.to_string()),
            "net_mae_improvement_scaled": has_mae_scores.then(|| signed_loss_difference(self.baseline, self.forecast)),
            "brier_score_totals": brier,
            "crps_score_totals": crps,
            "interval_calibration": calibration,
        }))
    }
}

fn signed_loss_difference(baseline: u128, forecast: u128) -> String {
    if baseline >= forecast {
        (baseline - forecast).to_string()
    } else {
        format!("-{}", forecast - baseline)
    }
}

fn score_cohorts(
    store: &ForecastTapeStore,
    registrations: &[&ForecastRegistration],
) -> Result<Vec<Value>, ForecastRegistryError> {
    let state = store.state();
    let rows: BTreeMap<_, _> = state
        .roster
        .rows
        .iter()
        .map(|row| (row.opportunity.as_str(), row))
        .collect();
    let mut cohorts: BTreeMap<ScoreScope, ScoreTotals> = BTreeMap::new();
    for reg in registrations {
        let row = rows.get(reg.opportunity.as_str()).ok_or_else(|| {
            ForecastRegistryError::chronology_or_roster(
                "scored registration is absent from the frozen roster",
                &reg.lane,
            )
        })?;
        let scope = ScoreScope {
            lane: reg.lane.clone(),
            author: reg.author.clone(),
            publisher: row.publisher.clone(),
            series: row.series.clone(),
            support: row.support.clone(),
            publisher_unit: row.publisher_unit.clone(),
            target_vintage: row.outcome_vintage.clone(),
            resolver: row.resolver.clone(),
            scoring_rule: row.scoring_baseline.scoring_rule.clone(),
            baseline: row.scoring_baseline.baseline_id.clone(),
            segment: reg.segment.clone(),
            lead_class: reg.lead_class,
            model: reg.model.clone(),
        };
        let totals = cohorts.entry(scope).or_default();
        totals.registered_count += 1;
        totals.periods.insert(row.period.clone());
        totals.opportunities.insert(reg.opportunity.clone());
        if let Some(receipt) = state.receipts.get(&reg.opportunity)
            && receipt.scored
            && receipt.closure == OpportunityDisposition::Resolved
        {
            match row.scoring_baseline.scoring_rule.as_str() {
                "mae_exact_scaled" => {
                    let (Some(forecast), Some(baseline)) = (
                        receipt.abs_error_forecast_scaled,
                        receipt.abs_error_baseline_scaled,
                    ) else {
                        return Err(ForecastRegistryError::chronology_or_roster(
                            "scored resolution is missing its exact paired losses",
                            &reg.lane,
                        ));
                    };
                    totals.add_loss(forecast, baseline, &reg.lane)?;
                }
                BRIER_EXACT_RATIO_RULE => {
                    let score = receipt.brier_score.as_ref().ok_or_else(|| {
                        ForecastRegistryError::chronology_or_roster(
                            "scored Brier resolution is missing its exact paired losses",
                            &reg.lane,
                        )
                    })?;
                    totals.add_ratio_loss(
                        score.forecast_loss,
                        score.baseline_loss,
                        &reg.lane,
                        RatioScoreKind::Brier,
                    )?;
                }
                CRPS_DISCRETE_EXACT_RULE => {
                    let score = receipt.crps_score.as_ref().ok_or_else(|| {
                        ForecastRegistryError::chronology_or_roster(
                            "scored CRPS resolution is missing its exact paired losses",
                            &reg.lane,
                        )
                    })?;
                    totals.add_ratio_loss(
                        score.forecast_loss_scaled,
                        score.baseline_loss_scaled,
                        &reg.lane,
                        RatioScoreKind::Crps,
                    )?;
                    let calibration = store.discrete_calibration(&reg.opportunity)?.ok_or_else(|| {
                        ForecastRegistryError::chronology_or_roster(
                            "scored CRPS resolution is missing its matched interval diagnostics",
                            &reg.lane,
                        )
                    })?;
                    totals.calibration.push(calibration);
                }
                _ => {
                    return Err(ForecastRegistryError::promotion_or_coverage_missing(
                        "the recorded scoring rule has no admitted exact implementation",
                    ));
                }
            }
        }
    }
    cohorts
        .into_iter()
        .map(|(scope, totals)| totals.render(scope))
        .collect()
}

fn handle_score(
    command: &ParsedCommand,
    policy: &AnchorPolicy,
) -> Result<Envelope<Value>, QueryError> {
    let effective_lane = option(command, "lane").unwrap_or("RL-AGG-04");
    let author_opt = option(command, "author");
    let require_promoted = command.flags.contains("require-promoted");

    if option(command, "tape-dir").is_none() && option(command, "witness-config").is_some() {
        return Err(usage(
            "--witness-config names the trust root for a tape and needs --tape-dir DIR; nothing was verified",
        ));
    }
    if let Some(dir) = option(command, "tape-dir") {
        let tape_path = Path::new(dir);
        if !tape_path.is_dir() {
            return Err(io_err(format!(
                "forecast tape directory '{}' does not exist",
                tape_path.display()
            )));
        }
        let store_dir = ForecastTapeStore::store_dir_for_tape(tape_path);
        let has_trust = option(command, "witness-config").is_some()
            || std::env::var(WITNESS_CONFIG_ENV_VAR).is_ok_and(|value| !value.trim().is_empty());
        let verify_witnesses = has_trust || !ForecastTapeStore::exists_at(&store_dir);
        let store = if !verify_witnesses {
            match ForecastTapeStore::open_existing(&store_dir) {
                Ok(s) => s,
                Err(e) => return Ok(render_registry_error(command, e, WorldRef::Reality, false)),
            }
        } else {
            let trust = match resolve_external_trust(command, policy, effective_lane) {
                Ok(t) => t,
                Err(err) => {
                    return Ok(render_registry_error(
                        command,
                        err,
                        WorldRef::Reality,
                        false,
                    ));
                }
            };
            match import_or_verify_bd048_store(tape_path, &trust) {
                Ok(s) => s,
                Err(Ok(reg_err)) => {
                    return Ok(render_registry_error(
                        command,
                        reg_err,
                        WorldRef::Reality,
                        false,
                    ));
                }
                Err(Err(qerr)) => return Err(qerr),
            }
        };

        let state = store.state();
        let matching_regs: Vec<_> = state
            .registrations
            .values()
            .filter(|r| r.lane == effective_lane && author_opt.is_none_or(|a| r.author == a))
            .collect();
        let matching_receipts: Vec<_> = matching_regs
            .iter()
            .filter_map(|r| state.receipts.get(&r.opportunity))
            .collect();
        let scored_receipts: Vec<_> = matching_receipts
            .iter()
            .copied()
            .filter(|rcpt| rcpt.scored && rcpt.closure == OpportunityDisposition::Resolved)
            .collect();
        let unresolved_count = matching_receipts
            .iter()
            .filter(|rcpt| rcpt.closure == OpportunityDisposition::Unresolved)
            .count();
        let pending_count = matching_regs
            .iter()
            .filter(|r| {
                matches!(
                    state.dispositions.get(&r.opportunity),
                    Some(OpportunityDisposition::Pending) | None
                )
            })
            .count();

        let cohorts = match score_cohorts(&store, &matching_regs) {
            Ok(cohorts) => cohorts,
            Err(err) => {
                return Ok(render_registry_error(
                    command,
                    err,
                    WorldRef::Reality,
                    state.roster.synthetic,
                ));
            }
        };
        let coverage = match audit_roster_coverage(state, Some(effective_lane), false) {
            Ok(coverage) => coverage,
            Err(err) => {
                return Ok(render_registry_error(
                    command,
                    err,
                    WorldRef::Reality,
                    state.roster.synthetic,
                ));
            }
        };
        let single_cohort = if cohorts.len() == 1 {
            cohorts.first()
        } else {
            None
        };
        let aggregate = |field: &str| {
            single_cohort
                .and_then(|cohort| cohort.get(field))
                .cloned()
                .unwrap_or(Value::Null)
        };

        // A hash-valid stored flag is not a fresh verification against an external trust root.
        let witness_verified = verify_witnesses
            && state.is_original_capture
            && !state.roster.synthetic
            && !matching_regs.is_empty();
        let dot_monitor = if effective_lane == "RL-AGG-04" {
            // Raw rows do not measure dependence-adjusted information, calibration or power.
            // No admitted effective-information audit is available on this route yet.
            let dot = register_gate_fcst_03_dot_monitor(0).map_err(|e| QueryError {
                code: e.code(),
                exit: e.exit_code(),
                message: e.message().to_owned(),
            })?;
            if require_promoted
                && let Err(err) = dot.evaluate_promotion_eligibility(witness_verified)
            {
                return Ok(render_registry_error(
                    command,
                    err,
                    WorldRef::Reality,
                    state.roster.synthetic,
                ));
            }
            Some(dot)
        } else {
            if require_promoted {
                let err = if !witness_verified {
                    ForecastRegistryError::unwitnessed_or_late(
                        format!(
                            "missing verified independent witness registrations for '{effective_lane}'"
                        ),
                        effective_lane,
                    )
                } else {
                    ForecastRegistryError::promotion_or_coverage_missing(format!(
                        "lane '{effective_lane}' power/dependence qualification stays Pending (OPEN-FCST-2)"
                    ))
                };
                return Ok(render_registry_error(
                    command,
                    err,
                    WorldRef::Reality,
                    state.roster.synthetic,
                ));
            }
            None
        };

        let mut env = crate::base(&command.path);
        env.world = WorldRef::Reality;
        env.synthetic = state.roster.synthetic;
        env.data = Some(json!({
            "schema": "fquarry.forecast-score.v1",
            "lane": effective_lane,
            "author": author_opt,
            "roster_digest": state.roster_digest,
            "journal_head": store.head().head_digest,
            "witness_verified": witness_verified,
            "witness_assurance": if witness_verified { "VerifiedAgainstExternalTrust" } else { "RecordedAtImportNotReverified" },
            "registered_count": matching_regs.len(),
            "receipt_count": matching_receipts.len(),
            "resolved_count": matching_receipts.iter().filter(|r| r.closure == OpportunityDisposition::Resolved).count(),
            "scored_count": scored_receipts.len(),
            "raw_scored_items": scored_receipts.len(),
            "effective_information_status": "PendingDependenceAudit",
            "audited_effective_items": null,
            "unresolved_count": unresolved_count,
            "pending_count": pending_count,
            "coverage": coverage,
            "coverage_scope": "EntireLaneRoster",
            "score_scope": "AvailableCaseDescriptiveOnly",
            "score_cohort_count": cohorts.len(),
            "sum_abs_error_forecast_scaled": aggregate("sum_abs_error_forecast_scaled"),
            "sum_abs_error_baseline_scaled": aggregate("sum_abs_error_baseline_scaled"),
            "net_mae_improvement_scaled": aggregate("net_mae_improvement_scaled"),
            "brier_score_totals": aggregate("brier_score_totals"),
            "crps_score_totals": aggregate("crps_score_totals"),
            "interval_calibration": aggregate("interval_calibration"),
            "score_cohorts": cohorts,
            "claim_ceiling": "PublicMonitorLaneOnly",
            "operating_skill_claim": false,
            "dot_monitor": dot_monitor,
        }));
        return Ok(env);
    }

    // Without a witnessed tape, a prospective promotion request remains unavailable.
    if require_promoted {
        return Ok(render_registry_error(
            command,
            ForecastRegistryError::unwitnessed_or_late(
                format!(
                    "missing verified witnessed --tape-dir blocks '{effective_lane}' prospective promotion immediately (KILL-FCST-1)"
                ),
                effective_lane,
            ),
            WorldRef::Reality,
            false,
        ));
    }

    let dot_monitor = if effective_lane == "RL-AGG-04" {
        Some(
            register_gate_fcst_03_dot_monitor(0).map_err(|e| QueryError {
                code: e.code(),
                exit: e.exit_code(),
                message: e.message().to_owned(),
            })?,
        )
    } else {
        None
    };

    let mut env = crate::base(&command.path);
    env.world = WorldRef::Reality;
    env.data = Some(json!({
        "schema": "fquarry.forecast-score.v1",
        "lane": effective_lane,
        "author": author_opt,
        "witness_verified": false,
        "witness_assurance": "NoTapeLoaded",
        "registered_count": 0,
        "receipt_count": 0,
        "resolved_count": 0,
        "scored_count": 0,
        "raw_scored_items": 0,
        "effective_information_status": "PendingDependenceAudit",
        "audited_effective_items": null,
        "score_scope": "AvailableCaseDescriptiveOnly",
        "score_cohort_count": 0,
        "score_cohorts": [],
        "sum_abs_error_forecast_scaled": null,
        "sum_abs_error_baseline_scaled": null,
        "net_mae_improvement_scaled": null,
        "brier_score_totals": null,
        "crps_score_totals": null,
        "interval_calibration": null,
        "claim_ceiling": "PublicMonitorLaneOnly",
        "operating_skill_claim": false,
        "dot_monitor": dot_monitor,
    }));
    Ok(env)
}

fn handle_audit(
    command: &ParsedCommand,
    policy: &AnchorPolicy,
) -> Result<Envelope<Value>, QueryError> {
    let lane_filter = option(command, "lane");
    let err_lane = lane_filter.unwrap_or("RL-AGG-01");
    let show_vintages = command.flags.contains("show-vintages");

    // The remedy of FQUARRY-REF-222 is this command, so a missing tape is a usage error and not another 222.
    let dir = option(command, "tape-dir")
        .ok_or_else(|| usage("forecast audit requires --tape-dir DIR"))?;

    let tape_path = Path::new(dir);
    let store_dir = ForecastTapeStore::store_dir_for_tape(tape_path);
    let store = if ForecastTapeStore::exists_at(&store_dir) {
        // If caller also supplied an external trust config, verify on-disk BD-048 tape matches
        // the committed journal; otherwise verify the persisted append-only journal & CAS directly.
        let has_trust = option(command, "witness-config").is_some()
            || std::env::var(WITNESS_CONFIG_ENV_VAR)
                .map(|v| !v.trim().is_empty())
                .unwrap_or(false);
        if has_trust {
            let trust = match resolve_external_trust(command, policy, err_lane) {
                Ok(t) => t,
                Err(err) => {
                    return Ok(render_registry_error(
                        command,
                        err,
                        WorldRef::Reality,
                        false,
                    ));
                }
            };
            match import_or_verify_bd048_store(tape_path, &trust) {
                Ok(s) => s,
                Err(Ok(reg_err)) => {
                    return Ok(render_registry_error(
                        command,
                        reg_err,
                        WorldRef::Reality,
                        false,
                    ));
                }
                Err(Err(qerr)) => return Err(qerr),
            }
        } else {
            match ForecastTapeStore::open_existing(&store_dir) {
                Ok(s) => s,
                Err(err) => {
                    return Ok(render_registry_error(
                        command,
                        err,
                        WorldRef::Reality,
                        false,
                    ));
                }
            }
        }
    } else {
        let trust = match resolve_external_trust(command, policy, err_lane) {
            Ok(t) => t,
            Err(err) => {
                return Ok(render_registry_error(
                    command,
                    err,
                    WorldRef::Reality,
                    false,
                ));
            }
        };
        match import_or_verify_bd048_store(tape_path, &trust) {
            Ok(s) => s,
            Err(Ok(reg_err)) => {
                return Ok(render_registry_error(
                    command,
                    reg_err,
                    WorldRef::Reality,
                    false,
                ));
            }
            Err(Err(qerr)) => return Err(qerr),
        }
    };

    let state = store.state();
    let audit = match audit_roster_coverage(state, lane_filter, false) {
        Ok(a) => a,
        Err(err) => {
            return Ok(render_registry_error(
                command,
                err,
                WorldRef::Reality,
                state.roster.synthetic,
            ));
        }
    };
    // Refuse N4 pre-capture omissions immediately on audit (`FQUARRY-REF-222`, exit 8).
    if !audit.omitted_due_opportunities.is_empty() {
        return Ok(render_registry_error(
            command,
            ForecastRegistryError::chronology_or_roster(
                format!(
                    "pre-capture omission (N4): due roster rows absent from dispositions: {}",
                    audit.omitted_due_opportunities.join(", ")
                ),
                err_lane,
            ),
            WorldRef::Reality,
            state.roster.synthetic,
        ));
    }

    let vintages: Vec<Value> = state
        .roster
        .rows
        .iter()
        .filter(|r| lane_filter.is_none_or(|l| r.lane == l))
        .map(|r| {
            json!({
                "opportunity": r.opportunity,
                "lane": r.lane,
                "target_vintage": r.outcome_vintage,
                "disposition": state.dispositions.get(&r.opportunity),
                "receipt": state.receipts.get(&r.opportunity),
                "intake_deadline_ns": r.intake_deadline_ns,
                "earliest_disclosure_lower_bound_ns": r.earliest_disclosure_lower_bound_ns,
            })
        })
        .collect();

    let mut env = crate::base(&command.path);
    env.world = WorldRef::Reality;
    env.synthetic = state.roster.synthetic;
    env.data = Some(json!({
        "schema": "fquarry.forecast-audit.v1",
        "roster_digest": state.roster_digest,
        "evidence_cut": state.evidence_cut,
        "journal_head": store.head().head_digest,
        "journal_seq": store.head().seq,
        "is_original_capture": state.is_original_capture,
        "lane_filter": lane_filter,
        "coverage": audit,
        "show_vintages": show_vintages,
        "vintages": if show_vintages { Value::Array(vintages) } else { Value::Null },
    }));
    Ok(env)
}

#[cfg(test)]
mod score_tests {
    use super::{RatioScoreKind, ScoreTotals, signed_loss_difference};
    use fquarry_wire::exact::ExactRatio as WireRatio;

    #[test]
    fn signed_paired_losses_cover_the_full_u128_range_without_casting() {
        assert_eq!(
            signed_loss_difference(u128::MAX, 0),
            "340282366920938463463374607431768211455"
        );
        assert_eq!(
            signed_loss_difference(0, u128::MAX),
            "-340282366920938463463374607431768211455"
        );
        assert_eq!(
            signed_loss_difference(170141183460469231731687303715884105728, 1),
            "170141183460469231731687303715884105727"
        );
        assert_eq!(signed_loss_difference(u128::MAX, u128::MAX), "0");
    }

    #[test]
    fn scoped_loss_overflow_refuses_without_partial_totals() {
        let mut forecast_overflow = ScoreTotals::default();
        forecast_overflow
            .add_loss(u128::MAX, 7, "RL-AGG-04")
            .unwrap();
        let error = forecast_overflow.add_loss(1, 1, "RL-AGG-04").unwrap_err();
        assert_eq!(error.code(), "FQUARRY-REF-222");
        assert_eq!(error.exit_code(), 8);
        assert_eq!(forecast_overflow.forecast, u128::MAX);
        assert_eq!(forecast_overflow.baseline, 7);
        assert_eq!(forecast_overflow.scored_count, 1);

        let mut baseline_overflow = ScoreTotals::default();
        baseline_overflow
            .add_loss(7, u128::MAX, "RL-AGG-04")
            .unwrap();
        assert!(baseline_overflow.add_loss(1, 1, "RL-AGG-04").is_err());
        assert_eq!(baseline_overflow.forecast, 7);
        assert_eq!(baseline_overflow.baseline, u128::MAX);
        assert_eq!(baseline_overflow.scored_count, 1);
    }

    #[test]
    fn proper_score_ratio_overflow_leaves_both_totals_and_count_unchanged() {
        // Both inputs are possible squared probability errors. Their sum's
        // denominator exceeds u128 even though each individual loss is in [0,1].
        let probability_denominator = u128::from(u64::MAX) - 1;
        let tiny_loss =
            WireRatio::new_canonical(1, probability_denominator * probability_denominator).unwrap();
        let quarter = WireRatio::new_canonical(1, 4).unwrap();
        let ninth = WireRatio::new_canonical(1, 9).unwrap();
        for kind in [RatioScoreKind::Brier, RatioScoreKind::Crps] {
            for baseline_overflows in [false, true] {
                let mut totals = ScoreTotals::default();
                let (forecast, baseline) = if baseline_overflows {
                    (quarter, tiny_loss)
                } else {
                    (tiny_loss, quarter)
                };
                totals
                    .add_ratio_loss(forecast, baseline, "RL-AGG-04", kind)
                    .unwrap();
                let before = match kind {
                    RatioScoreKind::Brier => totals.brier.unwrap(),
                    RatioScoreKind::Crps => totals.crps.unwrap(),
                };
                let error = totals
                    .add_ratio_loss(ninth, ninth, "RL-AGG-04", kind)
                    .unwrap_err();
                assert_eq!(error.code(), "FQUARRY-REF-222");
                assert_eq!(error.exit_code(), 8);
                let after = match kind {
                    RatioScoreKind::Brier => totals.brier.unwrap(),
                    RatioScoreKind::Crps => totals.crps.unwrap(),
                };
                assert_eq!(after.forecast, before.forecast);
                assert_eq!(after.baseline, before.baseline);
                assert_eq!(totals.scored_count, 1);
            }
        }
    }
}

#[cfg(test)]
mod option_tests {
    use super::{HANDLER_OPTIONS, declares_option, option};
    use crate::registry::Registry;
    use std::collections::BTreeMap;

    #[test]
    fn registry_admits_exactly_the_options_that_the_handlers_read() {
        let registry = Registry::embedded().unwrap();
        // `forecast.lanes` takes no option and is handled outside this module.
        let mut registered: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for verb in registry.verbs() {
            if verb.id.starts_with("forecast.") && verb.id != "forecast.lanes" {
                let mut names: Vec<&str> =
                    verb.options.iter().map(|spec| spec.name.as_str()).collect();
                names.sort_unstable();
                registered.insert(&verb.id, names);
            }
        }
        let handled: BTreeMap<&str, Vec<&str>> = HANDLER_OPTIONS
            .iter()
            .map(|(id, names)| (*id, names.to_vec()))
            .collect();
        assert_eq!(handled, registered);
    }

    #[test]
    #[should_panic(expected = "`forecast.due` reads undeclared option `witness-config`")]
    fn a_handler_cannot_read_an_undeclared_option() {
        assert!(declares_option("forecast.score", "witness-config"));
        assert!(!declares_option("forecast.due", "witness-config"));
        let args = ["forecast", "due", "--lane", "RL-AGG-04"].map(String::from);
        let command = Registry::embedded().unwrap().parse(&args).unwrap();
        assert_eq!(option(&command, "lane"), Some("RL-AGG-04"));
        let _ = option(&command, "witness-config");
    }
}
