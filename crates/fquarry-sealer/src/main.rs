#![forbid(unsafe_code)]
//! Standalone `fquarry-sealer` OS-principal custody daemon and fixture CLI (BD-012, GATE-SEAL-01).
//!
//! Exit codes follow plan §12.4 strictly (0 = OK, 2 = usage `FQUARRY-REF-492`,
//! 5 = foundation I/O `FQUARRY-REF-235`, 7 = sealed truth/auth denied `FQUARRY-REF-604`,
//! 8 = confirmation ineligible `FQUARRY-REF-601` or seal/witness unavailable `FQUARRY-REF-605`).
//! Exit code 1 is never emitted.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ed25519_dalek::{Signer, SigningKey, VerifyingKey};
use fquarry_ledger::witness::{
    CHECKPOINT_SCHEMA, CheckpointSignature, JournalReplayBundle, WITNESS_ROSTER_SCHEMA,
    WitnessCheckpoint, WitnessRoster,
};
use fquarry_sealer::custody::{
    IpcRequestPayload, IpcResponse, IpcTrustTable, OsLayoutSpec, audit_inherited_fds,
    bind_ipc_listener, check_os_layout, probe_denied_file_read, send_signed_ipc_request,
    send_unauthenticated_ipc_probe, serve_one_connection,
};
use fquarry_sealer::open::{
    extract_bundle_occurrences, run_registered_pair_suite, scan_surfaces_for_secrets,
    verify_external_coverage,
};
use fquarry_sealer::seeds::{OpaqueHandle, SeedMaterial};
use fquarry_sealer::truth::{
    AdmissionAllowlist, SealerEngine, m0_fixture_interpreter_digest, m0_fixture_schema_digest,
};
use fquarry_sealer::{SEALER_BUDGET, SealerError, decode_fixed_hex, domain_digest, encode_hex};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use serde::Serialize;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match dispatch(&args) {
        Ok(()) => ExitCode::from(0),
        Err(err) => {
            emit_json(&err.to_refusal());
            ExitCode::from(err.exit_code())
        }
    }
}

fn emit_json<T: Serialize>(value: &T) {
    if let Ok(bytes) = to_jcs_bytes(value, SEALER_BUDGET)
        && let Ok(text) = std::str::from_utf8(&bytes)
    {
        println!("{text}");
        return;
    }
    if let Ok(fallback) = serde_json::to_string(value) {
        println!("{fallback}");
    }
}

fn dispatch(args: &[String]) -> Result<(), SealerError> {
    let Some(cmd) = args.first().map(String::as_str) else {
        return Err(SealerError::usage(
            "missing subcommand (expected: check-layout | audit-handles | probe-denied-read | serve | client | unauth-probe | run-pairs | scan | coverage)",
        ));
    };
    let rest = &args[1..];
    match cmd {
        "--help" | "-h" | "help" => {
            println!(
                "fquarry-sealer subcommands: check-layout, audit-handles, probe-denied-read, serve, client, unauth-probe, run-pairs, scan, coverage"
            );
            Ok(())
        }
        "check-layout" => cmd_check_layout(rest),
        "audit-handles" => cmd_audit_handles(rest),
        "probe-denied-read" => cmd_probe_denied_read(rest),
        "serve" => cmd_serve(rest),
        "client" => cmd_client(rest),
        "unauth-probe" => cmd_unauth_probe(rest),
        "run-pairs" => cmd_run_pairs(rest),
        "scan" => cmd_scan(rest),
        "coverage" => cmd_coverage(rest),
        "pubkey" => cmd_pubkey(rest),
        "fixture-digests" => cmd_fixture_digests(),
        "export-bundle" => cmd_export_bundle(rest),
        "sign-external-witness" => cmd_sign_external_witness(rest),
        other => Err(SealerError::usage(format!("unknown subcommand `{other}`"))),
    }
}

fn opt_value<'a>(args: &'a [String], flag: &str) -> Result<&'a str, SealerError> {
    for idx in 0..args.len() {
        if args[idx] == flag {
            return args
                .get(idx + 1)
                .map(String::as_str)
                .ok_or_else(|| SealerError::usage(format!("missing value for `{flag}`")));
        }
    }
    Err(SealerError::usage(format!(
        "missing required flag `{flag}`"
    )))
}

fn opt_value_optional<'a>(args: &'a [String], flag: &str) -> Option<&'a str> {
    for idx in 0..args.len() {
        if args[idx] == flag {
            return args.get(idx + 1).map(String::as_str);
        }
    }
    None
}

fn has_flag(args: &[String], flag: &str) -> bool {
    args.iter().any(|a| a == flag)
}

fn read_json_file<T: serde::de::DeserializeOwned>(path: &str) -> Result<T, SealerError> {
    let bytes =
        fs::read(path).map_err(|e| SealerError::io(format!("cannot read `{path}`: {e}")))?;
    let (val, _): (T, _) = from_strict_json(&bytes, SEALER_BUDGET)
        .map_err(|e| SealerError::witness_unavailable(format!("invalid JSON in `{path}`: {e}")))?;
    Ok(val)
}

fn read_signing_key(path: &str) -> Result<SigningKey, SealerError> {
    let raw = fs::read_to_string(path)
        .map_err(|e| SealerError::io(format!("cannot read signing key `{path}`: {e}")))?;
    let bytes = decode_fixed_hex::<32>(raw.trim())?;
    Ok(SigningKey::from_bytes(&bytes))
}

fn cmd_check_layout(args: &[String]) -> Result<(), SealerError> {
    let spec_path = opt_value(args, "--spec")?;
    let require_distinct = has_flag(args, "--require-distinct-uids");
    let spec: OsLayoutSpec = read_json_file(spec_path)?;
    let witness = check_os_layout(&spec, require_distinct)?;
    emit_json(&witness);
    Ok(())
}

fn cmd_audit_handles(args: &[String]) -> Result<(), SealerError> {
    let mut allowed = Vec::new();
    if let Some(extra) = opt_value_optional(args, "--allow-fds") {
        for token in extra.split(',').filter(|s| !s.is_empty()) {
            let fd = token
                .parse::<i32>()
                .map_err(|_| SealerError::usage("invalid fd integer in --allow-fds"))?;
            allowed.push(fd);
        }
    }
    let audit = audit_inherited_fds(&allowed)?;
    emit_json(&audit);
    if !audit.clean {
        return Err(SealerError::witness_unavailable(format!(
            "unexpected inherited file descriptor(s) detected: {:?}",
            audit.unexpected_fds
        )));
    }
    Ok(())
}

fn cmd_probe_denied_read(args: &[String]) -> Result<(), SealerError> {
    let target = opt_value(args, "--target")?;
    let label = opt_value_optional(args, "--label").unwrap_or("sealed-target");
    let reader_uid: u32 = opt_value(args, "--reader-uid")?
        .parse()
        .map_err(|_| SealerError::usage("invalid --reader-uid"))?;
    let require_os_denied = has_flag(args, "--require-os-denied");
    let witness = probe_denied_file_read(Path::new(target), label, reader_uid)?;
    emit_json(&witness);
    if require_os_denied && !witness.os_denied {
        return Err(SealerError::witness_unavailable(
            "expected OS-level PermissionDenied on sealed target",
        ));
    }
    Ok(())
}

#[cfg(unix)]
fn cmd_serve(args: &[String]) -> Result<(), SealerError> {
    let sealed_dir = PathBuf::from(opt_value(args, "--sealed-dir")?);
    let socket_path = PathBuf::from(opt_value(args, "--socket")?);
    let trust_path = opt_value(args, "--trust")?;
    let signing_key_path = opt_value(args, "--sealer-key")?;
    let principal = opt_value_optional(args, "--sealer-principal").unwrap_or("sealer-m0");
    let key_id = opt_value_optional(args, "--key-id").unwrap_or("sealer-key-m0");
    let max_requests: usize = opt_value_optional(args, "--max-requests")
        .unwrap_or("1")
        .parse()
        .map_err(|_| SealerError::usage("invalid --max-requests"))?;
    let allow_cross_uid = has_flag(args, "--allow-cross-uid");

    let trust: IpcTrustTable = read_json_file(trust_path)?;
    let signing_key = read_signing_key(signing_key_path)?;
    let engine = SealerEngine::open(
        &sealed_dir,
        principal,
        key_id,
        signing_key,
        AdmissionAllowlist::m0_fixture_default(),
    )?;
    let listener = bind_ipc_listener(&socket_path, allow_cross_uid)?;

    if let Some(ready_file) = opt_value_optional(args, "--ready-file") {
        fs::write(ready_file, b"ready\n")
            .map_err(|e| SealerError::io(format!("failed writing ready marker: {e}")))?;
    }

    let mut served = 0usize;
    for incoming in listener.incoming() {
        let mut stream =
            incoming.map_err(|e| SealerError::io(format!("IPC accept failed: {e}")))?;
        let _ = serve_one_connection(&mut stream, &engine, &trust)?;
        served += 1;
        if served >= max_requests {
            break;
        }
    }
    Ok(())
}

#[cfg(not(unix))]
fn cmd_serve(_args: &[String]) -> Result<(), SealerError> {
    Err(SealerError::witness_unavailable(
        "local Unix domain socket IPC requires Unix",
    ))
}

#[cfg(unix)]
fn cmd_client(args: &[String]) -> Result<(), SealerError> {
    let socket_path = PathBuf::from(opt_value(args, "--socket")?);
    let principal = opt_value(args, "--principal")?;
    let uid: u32 = opt_value(args, "--uid")?
        .parse()
        .map_err(|_| SealerError::usage("invalid --uid"))?;
    let key_id = opt_value(args, "--key-id")?;
    let key_path = opt_value(args, "--signing-key")?;
    let req_path = opt_value(args, "--request")?;

    let signing_key = read_signing_key(key_path)?;
    let payload: IpcRequestPayload = read_json_file(req_path)?;
    let response =
        send_signed_ipc_request(&socket_path, principal, uid, key_id, &signing_key, payload)?;
    emit_json(&response);
    match response {
        IpcResponse::Refused { refusal } => {
            let code = if refusal.exit_code == 0 || refusal.exit_code == 1 {
                8
            } else {
                refusal.exit_code
            };
            std::process::exit(i32::from(code));
        }
        _ => Ok(()),
    }
}

#[cfg(not(unix))]
fn cmd_client(_args: &[String]) -> Result<(), SealerError> {
    Err(SealerError::witness_unavailable(
        "local Unix domain socket IPC requires Unix",
    ))
}

#[cfg(unix)]
fn cmd_unauth_probe(args: &[String]) -> Result<(), SealerError> {
    let socket_path = PathBuf::from(opt_value(args, "--socket")?);
    let response = send_unauthenticated_ipc_probe(&socket_path, b"{\"unauthenticated\":true}")?;
    emit_json(&response);
    match response {
        IpcResponse::Refused { refusal } => {
            let code = if refusal.exit_code == 0 || refusal.exit_code == 1 {
                8
            } else {
                refusal.exit_code
            };
            std::process::exit(i32::from(code));
        }
        _ => Ok(()),
    }
}

#[cfg(not(unix))]
fn cmd_unauth_probe(_args: &[String]) -> Result<(), SealerError> {
    Err(SealerError::witness_unavailable(
        "local Unix domain socket IPC requires Unix",
    ))
}

fn cmd_run_pairs(args: &[String]) -> Result<(), SealerError> {
    let seed_hex = opt_value_optional(args, "--seed-hex")
        .unwrap_or("1111111111111111111111111111111111111111111111111111111111111111");
    let seed_bytes = decode_fixed_hex::<32>(seed_hex)?;
    let report = run_registered_pair_suite(&SeedMaterial::from_bytes(seed_bytes))?;
    emit_json(&report);
    if report.unauthorized_divergences > 0
        || report.secret_leaks_detected > 0
        || !report.planted_disclosure_control_detected
    {
        return Err(SealerError::witness_unavailable(
            "six-channel pair disclosure suite failed: divergence, secret leak, or dead positive control",
        ));
    }
    Ok(())
}

fn cmd_scan(args: &[String]) -> Result<(), SealerError> {
    let secrets_path = opt_value(args, "--secrets-file")?;
    let surfaces_arg = opt_value(args, "--surfaces")?;
    let secrets_raw = fs::read_to_string(secrets_path)
        .map_err(|e| SealerError::io(format!("cannot read secrets file: {e}")))?;
    let secret_lines: Vec<String> = secrets_raw
        .lines()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect();
    let secret_refs: Vec<&str> = secret_lines.iter().map(String::as_str).collect();

    let mut owned_surfaces: Vec<(String, Vec<u8>)> = Vec::new();
    for path_str in surfaces_arg.split(',').filter(|s| !s.is_empty()) {
        let bytes = fs::read(path_str)
            .map_err(|e| SealerError::io(format!("cannot read surface `{path_str}`: {e}")))?;
        owned_surfaces.push((path_str.to_owned(), bytes));
    }
    let surface_refs: Vec<(&str, &[u8])> = owned_surfaces
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    let report = scan_surfaces_for_secrets(&surface_refs, &secret_refs);
    emit_json(&report);
    if !report.clean {
        return Err(SealerError::witness_unavailable(format!(
            "secret leak scan detected {} match(es) across release/log/diagnostic surfaces",
            report.total_hits
        )));
    }
    Ok(())
}

fn cmd_coverage(args: &[String]) -> Result<(), SealerError> {
    let bundle_path = opt_value(args, "--bundle")?;
    let roster_path = opt_value(args, "--roster")?;
    let witness_key_hex = opt_value(args, "--witness-pubkey-hex")?;
    let checkpoint_path = opt_value_optional(args, "--checkpoint");

    let bundle: JournalReplayBundle = read_json_file(bundle_path)?;
    let roster: WitnessRoster = read_json_file(roster_path)?;
    let checkpoint: Option<WitnessCheckpoint> = match checkpoint_path {
        Some(p) => Some(read_json_file(p)?),
        None => None,
    };
    let vk_bytes = decode_fixed_hex::<32>(witness_key_hex)?;
    let verifying_key = VerifyingKey::from_bytes(&vk_bytes)
        .map_err(|_| SealerError::witness_unavailable("invalid witness Ed25519 public key"))?;

    let report = verify_external_coverage(&bundle, &roster, checkpoint.as_ref(), &verifying_key)?;
    emit_json(&report);
    Ok(())
}

fn cmd_pubkey(args: &[String]) -> Result<(), SealerError> {
    let key_path = opt_value(args, "--signing-key")?;
    let sk = read_signing_key(key_path)?;
    println!("{}", encode_hex(sk.verifying_key().as_bytes()));
    Ok(())
}

fn cmd_fixture_digests() -> Result<(), SealerError> {
    let out = serde_json::json!({
        "interpreter_digest": m0_fixture_interpreter_digest().as_str(),
        "schema_digest": m0_fixture_schema_digest().as_str(),
    });
    emit_json(&out);
    Ok(())
}

fn cmd_export_bundle(args: &[String]) -> Result<(), SealerError> {
    let sealed_dir = PathBuf::from(opt_value(args, "--sealed-dir")?);
    let handle_path = opt_value(args, "--handle-json")?;
    let key_path = opt_value(args, "--sealer-key")?;
    let target = opt_value_optional(args, "--target").unwrap_or("x86_64-unknown-linux-gnu");
    let handle: OpaqueHandle = read_json_file(handle_path)?;
    let sk = read_signing_key(key_path)?;
    let engine = SealerEngine::open(
        &sealed_dir,
        "fqsealer",
        "k-sealer",
        sk,
        AdmissionAllowlist::m0_fixture_default(),
    )?;
    let bundle = engine.export_custody_replay_bundle(
        &handle,
        domain_digest("fquarry.sealer.m0-build.v1", b"bd-012-m0"),
        domain_digest("fquarry.sealer.m0-interp.v1", b"bd-012-m0"),
        target,
    )?;
    emit_json(&bundle);
    Ok(())
}

fn cmd_sign_external_witness(args: &[String]) -> Result<(), SealerError> {
    let bundle_path = opt_value(args, "--bundle")?;
    let witness_key_path = opt_value(args, "--witness-key")?;
    let roster_out = opt_value(args, "--roster-out")?;
    let checkpoint_out = opt_value(args, "--checkpoint-out")?;
    let bundle: JournalReplayBundle = read_json_file(bundle_path)?;
    let witness_sk = read_signing_key(witness_key_path)?;

    let occurrences = extract_bundle_occurrences(&bundle)?;

    let roster = WitnessRoster {
        schema: WITNESS_ROSTER_SCHEMA.to_owned(),
        context: bundle.context.clone(),
        occurrences,
    };
    let roster_bytes = to_jcs_bytes(&roster, SEALER_BUDGET)
        .map_err(|e| SealerError::witness_unavailable(format!("roster encode failed: {e}")))?;
    let roster_digest = WireDigest::parse_hex(blake3::hash(&roster_bytes).to_hex().as_str())
        .map_err(|_| SealerError::witness_unavailable("roster digest failed"))?;
    let journal_digest = bundle
        .digest()
        .map_err(|e| SealerError::witness_unavailable(format!("bundle digest failed: {e}")))?;

    let mut checkpoint = WitnessCheckpoint {
        schema: CHECKPOINT_SCHEMA.to_owned(),
        producer: "fqsealer".to_owned(),
        witness: "external-witness-m0".to_owned(),
        journal_digest,
        roster_digest,
        terminal: bundle.terminal.clone(),
        intake_upper: None,
        signature: CheckpointSignature {
            algorithm: "ed25519".to_owned(),
            key_id: "k-witness-m0".to_owned(),
            signature_hex: String::new(),
        },
    };
    let preimage = checkpoint.signing_preimage().map_err(|e| {
        SealerError::witness_unavailable(format!("checkpoint preimage failed: {e}"))
    })?;
    checkpoint.signature.signature_hex = encode_hex(&witness_sk.sign(&preimage).to_bytes());
    let ckpt_bytes = to_jcs_bytes(&checkpoint, SEALER_BUDGET)
        .map_err(|e| SealerError::witness_unavailable(format!("checkpoint encode failed: {e}")))?;

    fs::write(roster_out, &roster_bytes)
        .map_err(|e| SealerError::io(format!("write roster failed: {e}")))?;
    fs::write(checkpoint_out, &ckpt_bytes)
        .map_err(|e| SealerError::io(format!("write checkpoint failed: {e}")))?;
    emit_json(&serde_json::json!({
        "roster_digest": checkpoint.roster_digest.as_str(),
        "journal_digest": checkpoint.journal_digest.as_str(),
        "witness_pubkey_hex": encode_hex(witness_sk.verifying_key().as_bytes()),
    }));
    Ok(())
}
