//! CLI entrypoint for `fquarry-mirror` (non-agent public-data mirror, ingest closure).
//!
//! Exit codes (AGENTS.md / spine §S10; exit 1 is NEVER emitted):
//! - 0: OK
//! - 2: Usage / invalid arguments (`FQUARRY-REF-492`)
//! - 5: Endpoint, SEC budget, SEC User-Agent, or body canary unavailable (`FQUARRY-REF-255`)
//! - 7: Agent principal denied mirror write/fetch (`FQUARRY-REF-301`)
//! - 8: CAS missing/tampered (`FQUARRY-REF-267`) or synthetic stand-in refused (`FQUARRY-REF-259`)

#![forbid(unsafe_code)]

use fquarry_mirror::{
    ArtifactOriginKind, AvailabilityBound, CaptureList, Digest, FetchOptions, HalfOpenInterval,
    MirrorCas, MirrorConfig, MirrorError, MirrorRoster, MirrorRunManifest, ProducerAuditVerdict,
    RefusalCode, RosterEntry, RunReceipt, SnapshotLane, capture_terms, detect_current_principal,
    enforce_no_silent_stand_in, fetch_source,
    follow::{REPORT, REPORT_LIST},
    max_requests_in_any_window, run_producer_audit, sec_budgeted_probe_get,
    types::now_utc_secs,
};
use serde::Serialize;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::sync::Arc;
use std::thread;

#[derive(Serialize)]
struct ErrorOutput<'a> {
    ok: bool,
    refusal_code: &'a str,
    exit_code: i32,
    message: &'a str,
    remedy: &'a str,
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() || matches!(args[0].as_str(), "-h" | "--help" | "help") {
        print_help();
        return ExitCode::SUCCESS;
    }

    let result = match args[0].as_str() {
        "roster-freeze" => cmd_roster_freeze(&args[1..]),
        "fetch" => cmd_fetch(&args[1..]),
        "fetch-roster" => cmd_fetch_roster(&args[1..]),
        "verify-runs" => cmd_runs(&args[1..], false),
        "backfill-runs" => cmd_runs(&args[1..], true),
        "verify-cas" => cmd_verify_cas(&args[1..]),
        "snapshot-read" => cmd_snapshot_read(&args[1..]),
        "check-standin" => cmd_check_standin(&args[1..]),
        "audit" => cmd_audit(&args[1..]),
        "sec-budget-probe" => cmd_sec_budget_probe(&args[1..]),
        other => Err(MirrorError::new(
            RefusalCode::UsageError,
            format!("unknown subcommand '{other}'; run `fquarry-mirror --help`"),
        )),
    };

    match result {
        Ok(code) => ExitCode::from(code as u8),
        Err(err) => {
            emit_error(&err);
            ExitCode::from(err.exit_code as u8)
        }
    }
}

fn print_help() {
    println!(
        "fquarry-mirror — non-agent public-data mirror (ingest closure; ADR-DATA-02, INV-DATA-3)\n\
         \n\
         Subcommands:\n\
           roster-freeze     --manifest <toml> [--out <json>]\n\
                             [--predecessor <toml> [--mirror-dir <dir>]]\n\
           fetch-roster      --manifest <toml> --frozen-digest <hex> [--mirror-dir <dir>] [--config <toml>]\n\
                             [--follow-reports]\n\
           fetch             --manifest <toml> --source <id> [--snapshot-lane <RL>]\n\
                             [--mirror-dir <dir>] [--config <toml>] [--terms-only]\n\
                             [--require-preexisting-terms]\n\
                             [--validity-start <i64> --validity-end <i64>]\n\
                             [--vintage-tag <edition>]\n\
                             [--witness-id <id> --witness-earliest <i64> --witness-latest <i64>]\n\
                             [--reference-utc <i64>]\n\
           verify-runs       --mirror-dir <dir>\n\
           backfill-runs     --mirror-dir <dir> [--config <toml>]\n\
           verify-cas        --mirror-dir <dir> --cas-uri <uri> --expected-sha256 <hex>\n\
           snapshot-read     --mirror-dir <dir> --lane <RL> --source <id> --vintage-tag <edition>\n\
                             --revision <u64> --snapshot-digest <hex>\n\
           check-standin     --source <id> --kind <real|synthetic|real_entity_analog|oracle_transferred>\n\
                             [--synthetic <true|false>]\n\
           audit             --manifest <toml> --mirror-dir <dir> --frozen-digest <hex> [--out <json>]\n\
           sec-budget-probe  --mirror-dir <dir> --config <toml> --url <loopback_url>\n\
                             --workers <N> --requests-per-worker <M> [--window-ms <ms>]\n"
    );
}

fn emit_json<T: Serialize>(value: &T) -> Result<(), MirrorError> {
    let text = serde_json::to_string_pretty(value).map_err(|e| {
        MirrorError::new(
            RefusalCode::CasIntegrityFailed,
            format!("failed serializing JSON output: {e}"),
        )
    })?;
    println!("{text}");
    Ok(())
}

fn emit_error(err: &MirrorError) {
    let payload = ErrorOutput {
        ok: false,
        refusal_code: &err.refusal_code,
        exit_code: err.exit_code,
        message: &err.message,
        remedy: &err.remedy,
    };
    if let Ok(text) = serde_json::to_string_pretty(&payload) {
        println!("{text}");
    }
    eprintln!("{err}");
}

fn next_flag_val<'a>(
    args: &'a [String],
    i: &mut usize,
    flag: &str,
) -> Result<&'a str, MirrorError> {
    *i += 1;
    args.get(*i).map(|s| s.as_str()).ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            format!("flag '{flag}' requires a value"),
        )
    })
}

fn load_config(config_path: Option<&PathBuf>) -> Result<MirrorConfig, MirrorError> {
    if let Some(p) = config_path {
        return MirrorConfig::load_file(p);
    }
    if let Ok(env_path) = env::var("FQUARRY_MIRROR_CONFIG")
        && !env_path.trim().is_empty()
    {
        return MirrorConfig::load_file(&PathBuf::from(env_path));
    }
    // No owner config supplied: return empty config (which fails closed with FQUARRY-REF-301 / 255).
    Ok(MirrorConfig::default())
}

/// Print the digest and counts of a roster. A revision is compared with its predecessor, and with a store at hand its
/// new addresses are looked up in the captured pages.
fn cmd_roster_freeze(args: &[String]) -> Result<i32, MirrorError> {
    let mut manifest: Option<PathBuf> = None;
    let mut out_path: Option<PathBuf> = None;
    let mut predecessor: Option<PathBuf> = None;
    let mut mirror_dir: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--manifest" => {
                manifest = Some(PathBuf::from(next_flag_val(args, &mut i, "--manifest")?))
            }
            "--out" => out_path = Some(PathBuf::from(next_flag_val(args, &mut i, "--out")?)),
            "--predecessor" => {
                predecessor = Some(PathBuf::from(next_flag_val(args, &mut i, "--predecessor")?))
            }
            "--mirror-dir" => {
                mirror_dir = Some(PathBuf::from(next_flag_val(args, &mut i, "--mirror-dir")?))
            }
            other => {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!("unknown flag '{other}' for roster-freeze"),
                ));
            }
        }
        i += 1;
    }

    let manifest = manifest.ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            "roster-freeze requires --manifest <toml>",
        )
    })?;
    let frozen = MirrorRoster::load_file(&manifest)?;
    let mut summary = frozen
        .roster
        .freeze_summary(frozen.raw_digest, frozen.raw_bytes_len);
    if let Some(earlier) = predecessor {
        summary.changes = Some(frozen.check_revises(&MirrorRoster::load_file(&earlier)?)?);
        if let Some(store) = &mirror_dir {
            frozen.check_new_urls(&MirrorCas::new(store))?;
        }
        summary.new_urls_checked = Some(mirror_dir.is_some());
    } else if frozen.roster.revision.is_some() || mirror_dir.is_some() {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            "a revised roster is frozen with --predecessor <toml>; --mirror-dir goes with it",
        ));
    }

    if let Some(out) = out_path {
        let bytes = serde_json::to_vec_pretty(&summary).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("serialize freeze summary: {e}"),
            )
        })?;
        fs::write(&out, bytes).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!("failed to write '{}': {e}", out.display()),
            )
        })?;
    }

    emit_json(&summary)?;
    Ok(0)
}

/// Capture every member of the exact roster the operator froze. Source-level failures
/// keep their receipts and do not prevent later endpoints from being attempted.
/// With `--follow-reports`, the roster may have moved on to a newer quarterly report (see [`fquarry_mirror::follow`]).
fn cmd_fetch_roster(args: &[String]) -> Result<i32, MirrorError> {
    let mut manifest = None;
    let mut expected_digest = None;
    let mut mirror_dir = PathBuf::from("mirror");
    let mut config_path = None;
    let mut follow_reports = false;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "--manifest" => manifest = Some(PathBuf::from(next_flag_val(args, &mut i, flag)?)),
            "--frozen-digest" => {
                expected_digest = Some(Digest::from_hex(next_flag_val(args, &mut i, flag)?)?)
            }
            "--mirror-dir" => mirror_dir = PathBuf::from(next_flag_val(args, &mut i, flag)?),
            "--config" => config_path = Some(PathBuf::from(next_flag_val(args, &mut i, flag)?)),
            "--follow-reports" => follow_reports = true,
            _ => {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!("unknown flag '{flag}' for fetch-roster"),
                ));
            }
        }
        i += 1;
    }
    let (Some(manifest), Some(expected_digest)) = (manifest, expected_digest) else {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            "fetch-roster requires --manifest and --frozen-digest",
        ));
    };
    let roster_raw = fs::read(&manifest).map_err(|e| {
        MirrorError::new(
            RefusalCode::EndpointOrCanaryUnavailable,
            format!("failed to read roster '{}': {e}", manifest.display()),
        )
    })?;
    let mut list = CaptureList::read(roster_raw)?;
    if list.frozen.raw_digest != expected_digest {
        return Err(MirrorError::new(
            RefusalCode::CasIntegrityFailed,
            "manifest differs from the supplied frozen roster digest",
        ));
    }
    let config = load_config(config_path.as_ref())?;
    let principal = detect_current_principal(config.loopback_test_mode)?;
    fquarry_mirror::enforce_mirror_custody(&principal, &config, None)?;
    let is_sec = fquarry_mirror::is_sec_edgar_source;
    if list.frozen.roster.sources.iter().any(is_sec) {
        config.require_sec_user_agent()?;
    }
    let cas = MirrorCas::new(mirror_dir);
    let fetch = |entry: &RosterEntry| {
        let result = fetch_source(entry, &cas, &principal, &config, &FetchOptions::default())?;
        match &result.refusal {
            Some(error) if error.kind != Some(RefusalCode::EndpointOrCanaryUnavailable) => {
                Err(error.clone())
            }
            _ => Ok(result),
        }
    };
    let started_utc = now_utc_secs();
    let (mut report_list, mut report, mut not_followed) = (None, None, None);
    if follow_reports {
        // A list that no longer reads costs the address it held, but not the night's capture.
        match list.newest_used(&cas) {
            Ok(Some(newest)) => list = newest,
            Ok(None) => {}
            Err(error) => not_followed = Some(error.message),
        }
        let page = list.frozen.roster.get(REPORT_LIST).ok_or_else(|| {
            MirrorError::new(
                RefusalCode::UsageError,
                format!("--follow-reports needs the source '{REPORT_LIST}' in the roster"),
            )
        })?;
        let page = fetch(page)?;
        match list.with_next_report(&page.receipt, &cas, now_utc_secs()) {
            Ok(Some(next)) => list = next,
            Ok(None) => {}
            Err(error) => {
                not_followed.get_or_insert(error.message);
            }
        }
        report = list.frozen.roster.get(REPORT).map(|e| &e.canonical_url);
        report_list = Some(page);
    }
    let sources = &list.frozen.roster.sources;
    let sec_sources = fquarry_mirror::order_sec_sources_bulk_first(sources);
    let non_sec_sources = sources.iter().filter(|s| !is_sec(s));
    let mut attempts = Vec::with_capacity(sources.len());
    let mut receipts = Vec::with_capacity(sources.len());
    let mut admitted = 0;
    for entry in non_sec_sources.chain(sec_sources) {
        let result = match report_list.take_if(|_| entry.source_id == REPORT_LIST) {
            Some(fetched) => fetched,
            None => fetch(entry)?,
        };
        if result.receipt.admitted_snapshot().is_some() {
            admitted += 1;
        }
        let receipt = result.receipt.receipt_digest()?;
        attempts.push(serde_json::json!({
            "source_id": entry.source_id,
            "receipt_id": receipt,
            "endpoint_status": result.receipt.endpoint_status(),
            "refusal": result.refusal,
        }));
        receipts.push(RunReceipt {
            source_id: entry.source_id.clone(),
            receipt,
        });
    }
    // Every receipt is stored by now. A run that stops before this line leaves no manifest.
    let (run, run_digest) = cas.append_run(
        &list.raw,
        started_utc,
        now_utc_secs(),
        receipts,
        &principal,
        &config,
    )?;
    let unavailable = attempts.len() - admitted;
    let is_complete = unavailable == 0 && not_followed.is_none();
    let mut output = serde_json::json!({
        "run": run_summary(&run_digest, &run),
        "roster_digest": list.frozen.raw_digest,
        "roster_entries": sources.len(),
        "attempted": attempts.len(),
        "admitted": admitted,
        "unavailable": unavailable,
        "attempts": attempts,
    });
    if follow_reports {
        output["report"] = serde_json::json!({ "address": report, "not_followed": not_followed });
    }
    emit_json(&output)?;
    Ok(if is_complete {
        0
    } else {
        RefusalCode::EndpointOrCanaryUnavailable.exit_code()
    })
}

/// How a run manifest is shown. `span.kind` says `Backfill` wherever a backfilled one appears.
fn run_summary(digest: &Digest, run: &MirrorRunManifest) -> serde_json::Value {
    serde_json::json!({
        "sequence": run.sequence,
        "digest": digest,
        "span": run.span,
        "receipts": run.receipts.len(),
    })
}

/// `verify-runs` checks the chain of run manifests; `backfill-runs` writes its first link.
fn cmd_runs(args: &[String], backfill: bool) -> Result<i32, MirrorError> {
    let mut mirror_dir = PathBuf::from("mirror");
    let mut config_path = None;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "--mirror-dir" => mirror_dir = PathBuf::from(next_flag_val(args, &mut i, flag)?),
            "--config" if backfill => {
                config_path = Some(PathBuf::from(next_flag_val(args, &mut i, flag)?))
            }
            _ => {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!("unknown flag '{flag}'"),
                ));
            }
        }
        i += 1;
    }
    let cas = MirrorCas::new(mirror_dir);
    if backfill {
        let config = load_config(config_path.as_ref())?;
        let principal = detect_current_principal(config.loopback_test_mode)?;
        let (run, digest) = cas.backfill_runs(&principal, &config)?;
        emit_json(&serde_json::json!({ "run": run_summary(&digest, &run) }))?;
    } else {
        let report = cas.verify_runs()?;
        let runs: Vec<_> = report
            .manifests
            .iter()
            .map(|(digest, run)| run_summary(digest, run))
            .collect();
        emit_json(&serde_json::json!({
            "ok": true,
            "manifests": runs.len(),
            "receipts": report.receipts,
            "blobs": report.blobs,
            "runs": runs,
        }))?;
    }
    Ok(0)
}

fn cmd_fetch(args: &[String]) -> Result<i32, MirrorError> {
    let mut manifest: Option<PathBuf> = None;
    let mut source_id: Option<String> = None;
    let mut snapshot_lane: Option<SnapshotLane> = None;
    let mut mirror_dir = PathBuf::from("mirror");
    let mut config_path: Option<PathBuf> = None;
    let mut terms_only = false;
    let mut require_preexisting_terms = false;
    let mut validity_start: Option<i64> = None;
    let mut validity_end: Option<i64> = None;
    let mut witness_id: Option<String> = None;
    let mut witness_earliest: Option<i64> = None;
    let mut witness_latest: Option<i64> = None;
    let mut reference_utc: Option<i64> = None;
    let mut vintage_tag: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--manifest" => {
                manifest = Some(PathBuf::from(next_flag_val(args, &mut i, "--manifest")?))
            }
            "--source" => source_id = Some(next_flag_val(args, &mut i, "--source")?.to_string()),
            "--snapshot-lane" => {
                let raw = next_flag_val(args, &mut i, "--snapshot-lane")?;
                snapshot_lane = Some(SnapshotLane::parse(raw)?);
            }
            "--mirror-dir" => {
                mirror_dir = PathBuf::from(next_flag_val(args, &mut i, "--mirror-dir")?);
            }
            "--config" => {
                config_path = Some(PathBuf::from(next_flag_val(args, &mut i, "--config")?))
            }
            "--terms-only" => terms_only = true,
            "--require-preexisting-terms" => require_preexisting_terms = true,
            "--validity-start" => {
                let v = next_flag_val(args, &mut i, "--validity-start")?;
                validity_start = Some(v.parse::<i64>().map_err(|e| {
                    MirrorError::new(
                        RefusalCode::UsageError,
                        format!("bad --validity-start: {e}"),
                    )
                })?);
            }
            "--validity-end" => {
                let v = next_flag_val(args, &mut i, "--validity-end")?;
                validity_end = Some(v.parse::<i64>().map_err(|e| {
                    MirrorError::new(RefusalCode::UsageError, format!("bad --validity-end: {e}"))
                })?);
            }
            "--witness-id" => {
                witness_id = Some(next_flag_val(args, &mut i, "--witness-id")?.to_string())
            }
            "--witness-earliest" => {
                let v = next_flag_val(args, &mut i, "--witness-earliest")?;
                witness_earliest = Some(v.parse::<i64>().map_err(|e| {
                    MirrorError::new(
                        RefusalCode::UsageError,
                        format!("bad --witness-earliest: {e}"),
                    )
                })?);
            }
            "--witness-latest" => {
                let v = next_flag_val(args, &mut i, "--witness-latest")?;
                witness_latest = Some(v.parse::<i64>().map_err(|e| {
                    MirrorError::new(
                        RefusalCode::UsageError,
                        format!("bad --witness-latest: {e}"),
                    )
                })?);
            }
            "--reference-utc" => {
                let v = next_flag_val(args, &mut i, "--reference-utc")?;
                reference_utc = Some(v.parse::<i64>().map_err(|e| {
                    MirrorError::new(RefusalCode::UsageError, format!("bad --reference-utc: {e}"))
                })?);
            }
            "--vintage-tag" => {
                vintage_tag = Some(next_flag_val(args, &mut i, "--vintage-tag")?.to_string());
            }
            other => {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!("unknown flag '{other}' for fetch"),
                ));
            }
        }
        i += 1;
    }

    let manifest = manifest.ok_or_else(|| {
        MirrorError::new(RefusalCode::UsageError, "fetch requires --manifest <toml>")
    })?;
    let source_id = source_id
        .ok_or_else(|| MirrorError::new(RefusalCode::UsageError, "fetch requires --source <id>"))?;

    let frozen = MirrorRoster::load_file(&manifest)?;
    let entry = frozen.roster.get(&source_id).ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            format!(
                "source_id '{source_id}' not found in roster '{}'",
                manifest.display()
            ),
        )
    })?;

    let config = load_config(config_path.as_ref())?;
    let principal = detect_current_principal(config.loopback_test_mode)?;
    let cas = MirrorCas::new(mirror_dir);

    if terms_only {
        let terms_receipt = capture_terms(entry, &cas, &principal, &config, 10_000, reference_utc)?;
        emit_json(&terms_receipt)?;
        return Ok(0);
    }

    let validity = match (validity_start, validity_end) {
        (Some(s), Some(e)) => Some(HalfOpenInterval::new(s, e)?),
        (None, None) => None,
        _ => {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                "--validity-start and --validity-end must be specified together",
            ));
        }
    };

    let availability_bound = match (witness_id, witness_earliest, witness_latest) {
        (Some(id), Some(e), Some(l)) => AvailabilityBound::witnessed(e, l, id)?,
        (None, None, None) => AvailabilityBound::UnknownRetrospectiveOnly,
        _ => {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                "--witness-id, --witness-earliest and --witness-latest must all be provided together",
            ));
        }
    };

    let opts = FetchOptions {
        snapshot_lane,
        validity,
        availability_bound,
        vintage_tag,
        require_preexisting_terms,
        reference_utc_override: reference_utc,
        ..FetchOptions::default()
    };

    let res = fetch_source(entry, &cas, &principal, &config, &opts)?;
    #[derive(Serialize)]
    struct FetchCliOutput<'a> {
        roster_digest: Digest,
        receipt_id: Digest,
        endpoint_status: &'static str,
        receipt: &'a fquarry_mirror::MirrorReceipt,
        #[serde(skip_serializing_if = "Option::is_none")]
        lane_snapshot: Option<&'a fquarry_mirror::LaneSnapshotRecord>,
        #[serde(skip_serializing_if = "Option::is_none")]
        lane_snapshot_digest: Option<Digest>,
        #[serde(skip_serializing_if = "Option::is_none")]
        refusal_code: Option<&'a str>,
        #[serde(skip_serializing_if = "Option::is_none")]
        refusal_message: Option<&'a str>,
    }

    let receipt_id = res.receipt.receipt_digest()?;
    let output = FetchCliOutput {
        roster_digest: frozen.raw_digest,
        receipt_id,
        endpoint_status: res.receipt.endpoint_status().as_str(),
        receipt: &res.receipt,
        lane_snapshot: res.lane_snapshot.as_ref(),
        lane_snapshot_digest: res.lane_snapshot_digest,
        refusal_code: res.refusal.as_ref().map(|e| e.refusal_code.as_str()),
        refusal_message: res.refusal.as_ref().map(|e| e.message.as_str()),
    };
    emit_json(&output)?;

    if let Some(refusal) = res.refusal {
        eprintln!("{refusal}");
        Ok(refusal.exit_code)
    } else {
        Ok(0)
    }
}

fn cmd_snapshot_read(args: &[String]) -> Result<i32, MirrorError> {
    let mut mirror_dir = PathBuf::from("mirror");
    let mut lane = None;
    let mut source = None;
    let mut vintage = None;
    let mut revision = None;
    let mut digest = None;
    let mut i = 0;
    while i < args.len() {
        let flag = args[i].as_str();
        match flag {
            "--mirror-dir" => mirror_dir = PathBuf::from(next_flag_val(args, &mut i, flag)?),
            "--lane" => lane = Some(SnapshotLane::parse(next_flag_val(args, &mut i, flag)?)?),
            "--source" => source = Some(next_flag_val(args, &mut i, flag)?.to_string()),
            "--vintage-tag" => vintage = Some(next_flag_val(args, &mut i, flag)?.to_string()),
            "--revision" => {
                revision = Some(next_flag_val(args, &mut i, flag)?.parse::<u64>().map_err(
                    |_| MirrorError::new(RefusalCode::UsageError, "invalid --revision"),
                )?);
            }
            "--snapshot-digest" => {
                digest = Some(Digest::from_hex(next_flag_val(args, &mut i, flag)?)?);
            }
            _ => {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!("unknown flag '{flag}' for snapshot-read"),
                ));
            }
        }
        i += 1;
    }
    let (Some(lane), Some(source), Some(vintage), Some(revision), Some(digest)) =
        (lane, source, vintage, revision, digest)
    else {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            "snapshot-read requires --lane, --source, --vintage-tag, --revision and --snapshot-digest",
        ));
    };
    let record = MirrorCas::new(mirror_dir)
        .read_lane_snapshot(lane, &source, &vintage, revision, &digest)?;
    emit_json(&serde_json::json!({
        "snapshot_digest": digest,
        "snapshot": record,
        "claim_ceiling": "Capture integrity only; publication witness and prospective eligibility require independent verification.",
    }))?;
    Ok(0)
}

fn cmd_verify_cas(args: &[String]) -> Result<i32, MirrorError> {
    let mut mirror_dir = PathBuf::from("mirror");
    let mut cas_uri: Option<String> = None;
    let mut expected: Option<String> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--mirror-dir" => {
                mirror_dir = PathBuf::from(next_flag_val(args, &mut i, "--mirror-dir")?)
            }
            "--cas-uri" => cas_uri = Some(next_flag_val(args, &mut i, "--cas-uri")?.to_string()),
            "--expected-sha256" => {
                expected = Some(next_flag_val(args, &mut i, "--expected-sha256")?.to_string());
            }
            other => {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!("unknown flag '{other}' for verify-cas"),
                ));
            }
        }
        i += 1;
    }

    let cas_uri = cas_uri.ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            "verify-cas requires --cas-uri <uri>",
        )
    })?;
    let expected = expected.ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            "verify-cas requires --expected-sha256 <hex>",
        )
    })?;
    let digest = Digest::from_hex(&expected)?;
    let cas = MirrorCas::new(mirror_dir);
    let bytes = cas.read_verified(&cas_uri, &digest)?;

    #[derive(Serialize)]
    struct VerifyCasOut<'a> {
        ok: bool,
        cas_uri: &'a str,
        verified_sha256: Digest,
        byte_len: usize,
    }
    emit_json(&VerifyCasOut {
        ok: true,
        cas_uri: &cas_uri,
        verified_sha256: digest,
        byte_len: bytes.len(),
    })?;
    Ok(0)
}

fn cmd_check_standin(args: &[String]) -> Result<i32, MirrorError> {
    let mut source_id: Option<String> = None;
    let mut kind_str: Option<String> = None;
    let mut synthetic_flag = false;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--source" => source_id = Some(next_flag_val(args, &mut i, "--source")?.to_string()),
            "--kind" => kind_str = Some(next_flag_val(args, &mut i, "--kind")?.to_string()),
            "--synthetic" => {
                let raw = next_flag_val(args, &mut i, "--synthetic")?;
                synthetic_flag = raw.parse::<bool>().map_err(|e| {
                    MirrorError::new(
                        RefusalCode::UsageError,
                        format!("bad --synthetic bool: {e}"),
                    )
                })?;
            }
            other => {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!("unknown flag '{other}' for check-standin"),
                ));
            }
        }
        i += 1;
    }

    let source_id = source_id.ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            "check-standin requires --source <id>",
        )
    })?;
    let kind_str = kind_str.ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            "check-standin requires --kind <kind>",
        )
    })?;

    let origin = match kind_str.as_str() {
        "real" | "real_public" => ArtifactOriginKind::RealPublic,
        "synthetic" => ArtifactOriginKind::Synthetic,
        "real_entity_analog" => ArtifactOriginKind::RealEntityAnalog,
        "oracle_transferred" => ArtifactOriginKind::OracleTransferred,
        other => {
            return Err(MirrorError::new(
                RefusalCode::UsageError,
                format!("unknown --kind '{other}'"),
            ));
        }
    };

    enforce_no_silent_stand_in(&source_id, origin, synthetic_flag)?;

    #[derive(Serialize)]
    struct StandInOut<'a> {
        ok: bool,
        source_id: &'a str,
        origin: ArtifactOriginKind,
        synthetic: bool,
    }
    emit_json(&StandInOut {
        ok: true,
        source_id: &source_id,
        origin,
        synthetic: synthetic_flag,
    })?;
    Ok(0)
}

fn cmd_audit(args: &[String]) -> Result<i32, MirrorError> {
    let mut manifest: Option<PathBuf> = None;
    let mut mirror_dir = PathBuf::from("mirror");
    let mut frozen_digest: Option<String> = None;
    let mut out_path: Option<PathBuf> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--manifest" => {
                manifest = Some(PathBuf::from(next_flag_val(args, &mut i, "--manifest")?))
            }
            "--mirror-dir" => {
                mirror_dir = PathBuf::from(next_flag_val(args, &mut i, "--mirror-dir")?)
            }
            "--frozen-digest" => {
                frozen_digest = Some(next_flag_val(args, &mut i, "--frozen-digest")?.to_string());
            }
            "--out" => out_path = Some(PathBuf::from(next_flag_val(args, &mut i, "--out")?)),
            other => {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!("unknown flag '{other}' for audit"),
                ));
            }
        }
        i += 1;
    }

    let manifest = manifest.ok_or_else(|| {
        MirrorError::new(RefusalCode::UsageError, "audit requires --manifest <toml>")
    })?;
    let frozen_digest = frozen_digest.ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            "audit requires --frozen-digest <hex>",
        )
    })?;

    let expected_digest = Digest::from_hex(&frozen_digest)?;
    let frozen = MirrorRoster::load_file(&manifest)?;
    let cas = MirrorCas::new(mirror_dir);
    let report = run_producer_audit(&frozen, &cas, expected_digest);

    if let Some(out) = out_path {
        let bytes = serde_json::to_vec_pretty(&report).map_err(|e| {
            MirrorError::new(
                RefusalCode::CasIntegrityFailed,
                format!("serialize audit report: {e}"),
            )
        })?;
        fs::write(&out, bytes).map_err(|e| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                format!("failed to write '{}': {e}", out.display()),
            )
        })?;
    }

    emit_json(&report)?;
    if report.verdict == ProducerAuditVerdict::PassSelfVerified {
        Ok(0)
    } else {
        Ok(RefusalCode::CasIntegrityFailed.exit_code())
    }
}

fn cmd_sec_budget_probe(args: &[String]) -> Result<i32, MirrorError> {
    let mut mirror_dir = PathBuf::from("mirror");
    let mut config_path: Option<PathBuf> = None;
    let mut url: Option<String> = None;
    let mut workers: usize = 4;
    let mut requests_per_worker: usize = 4;
    let mut window_ms: Option<u64> = None;

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--mirror-dir" => {
                mirror_dir = PathBuf::from(next_flag_val(args, &mut i, "--mirror-dir")?)
            }
            "--config" => {
                config_path = Some(PathBuf::from(next_flag_val(args, &mut i, "--config")?))
            }
            "--url" => url = Some(next_flag_val(args, &mut i, "--url")?.to_string()),
            "--workers" => {
                let v = next_flag_val(args, &mut i, "--workers")?;
                workers = v.parse::<usize>().map_err(|e| {
                    MirrorError::new(RefusalCode::UsageError, format!("bad --workers: {e}"))
                })?;
            }
            "--requests-per-worker" => {
                let v = next_flag_val(args, &mut i, "--requests-per-worker")?;
                requests_per_worker = v.parse::<usize>().map_err(|e| {
                    MirrorError::new(
                        RefusalCode::UsageError,
                        format!("bad --requests-per-worker: {e}"),
                    )
                })?;
            }
            "--window-ms" => {
                let v = next_flag_val(args, &mut i, "--window-ms")?;
                window_ms = Some(v.parse::<u64>().map_err(|e| {
                    MirrorError::new(RefusalCode::UsageError, format!("bad --window-ms: {e}"))
                })?);
            }
            other => {
                return Err(MirrorError::new(
                    RefusalCode::UsageError,
                    format!("unknown flag '{other}' for sec-budget-probe"),
                ));
            }
        }
        i += 1;
    }

    let url = url.ok_or_else(|| {
        MirrorError::new(
            RefusalCode::UsageError,
            "sec-budget-probe requires --url <loopback_url>",
        )
    })?;
    if workers == 0 || workers > 16 || requests_per_worker == 0 {
        return Err(MirrorError::new(
            RefusalCode::UsageError,
            "workers must be in 1..=16 and requests-per-worker >= 1",
        ));
    }

    let config = Arc::new(load_config(config_path.as_ref())?);
    let principal = Arc::new(detect_current_principal(config.loopback_test_mode)?);
    let cas = Arc::new(MirrorCas::new(mirror_dir));
    let url_arc = Arc::new(url);

    // Pre-check SEC User-Agent before spawning threads so missing UA fails immediately with exit 5.
    let _ = config.require_sec_user_agent()?;

    let mut handles = Vec::with_capacity(workers);
    for _ in 0..workers {
        let cfg = Arc::clone(&config);
        let prin = Arc::clone(&principal);
        let c = Arc::clone(&cas);
        let u = Arc::clone(&url_arc);
        handles.push(thread::spawn(move || -> Result<Vec<u64>, MirrorError> {
            let mut ts = Vec::with_capacity(requests_per_worker);
            for _ in 0..requests_per_worker {
                let (_status, permit) =
                    sec_budgeted_probe_get(&u, &c, &prin, &cfg, 15_000, window_ms)?;
                ts.push(permit.granted_at_ms);
            }
            Ok(ts)
        }));
    }

    let mut all_ts = Vec::new();
    for h in handles {
        let worker_ts = h.join().map_err(|_| {
            MirrorError::new(
                RefusalCode::EndpointOrCanaryUnavailable,
                "SEC budget probe worker thread panicked",
            )
        })??;
        all_ts.extend(worker_ts);
    }

    let eff_window = window_ms.unwrap_or(fquarry_mirror::SEC_WINDOW_MS);
    let max_in_window = max_requests_in_any_window(&all_ts, eff_window);
    if max_in_window > fquarry_mirror::SEC_MAX_REQUESTS_PER_WINDOW {
        return Err(MirrorError::new(
            RefusalCode::EndpointOrCanaryUnavailable,
            format!(
                "SEC rate budget violated: observed {max_in_window} requests in {eff_window} ms window (limit 10)"
            ),
        ));
    }

    #[derive(Serialize)]
    struct SecProbeOut {
        ok: bool,
        workers: usize,
        requests_completed: usize,
        window_ms: u64,
        max_in_any_window: usize,
        limit: usize,
    }
    emit_json(&SecProbeOut {
        ok: true,
        workers,
        requests_completed: all_ts.len(),
        window_ms: eff_window,
        max_in_any_window: max_in_window,
        limit: fquarry_mirror::SEC_MAX_REQUESTS_PER_WINDOW,
    })?;
    Ok(0)
}
