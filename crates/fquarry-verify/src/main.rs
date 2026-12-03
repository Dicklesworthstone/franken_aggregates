#![forbid(unsafe_code)]
//! `fquarry-verify` — independent offline verification binary (WP-06 / BD-013, §40.8).
//!
//! Parses its own fixed argv (`fquarry-verify bundle --trust <root-ref> [--source-tree <dir>] [--authority-key <64-hex>] [--json] <bundle>`)
//! without linking `fquarry-cli`'s generated parser (keeping its trusted code base small).
//! Verifier identity ALWAYS comes strictly from the verifier-owned `TrustRoot` and can
//! never be overridden via CLI flags (INV-VERIFY-1).
//! Emits canonical `FMT-ENV-1` JSON on stdout and exits strictly on `{0, 2, 4, 5, 7, 8}`
//! (never exit `1`).

mod journal_cli;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode as ProcessExitCode;

use ed25519_dalek::VerifyingKey;
use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::gates::collect::{
    BootstrapSmokeLogSpec, CollectionReceipt, CollectionTrust, DeliveredCapabilityReport,
    FrozenMilestoneRoster, MilestoneId, MilestoneStageSlot, StageReceiptInput,
    assemble_milestone_bundle, collect_milestone,
};
use fquarry_verify::gates::verdict::{
    FQUARRY_REF_492, build_operational_error_envelope, build_verdict_envelope_with_pending_action,
    truncate_utf8_bounded,
};
use fquarry_verify::gates::verify::{VerifyContext, verify_bundle_file};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::{ExitCode, NextAction, ScopeKind};

fn build_digest() -> fquarry_wire::WireDigest {
    blake3_wire_digest(
        format!(
            "fquarry-verify:{}:{}",
            env!("CARGO_PKG_VERSION"),
            std::env::consts::ARCH
        )
        .as_bytes(),
    )
}

fn emit_json_and_exit<T: serde::Serialize>(value: &T, code: ExitCode) -> ProcessExitCode {
    match to_jcs_bytes(value, VERIFY_BUDGET) {
        Ok(bytes) => {
            let mut stdout = io::stdout().lock();
            if stdout.write_all(&bytes).is_err() || stdout.write_all(b"\n").is_err() {
                return ProcessExitCode::from(ExitCode::FoundationIo.as_u8());
            }
            ProcessExitCode::from(code.as_u8())
        }
        Err(_) => ProcessExitCode::from(ExitCode::VerificationFailure.as_u8()),
    }
}

fn emit_error(code: ExitCode, refusal_code: &str, msg: &str) -> ProcessExitCode {
    let bounded = truncate_utf8_bounded(msg, 1024);
    match build_operational_error_envelope(code, refusal_code, &bounded, build_digest()) {
        Ok(env) => emit_json_and_exit(&env, code),
        Err(_) => ProcessExitCode::from(ExitCode::VerificationFailure.as_u8()),
    }
}

fn parse_hex_32(hex: &str, label: &str) -> Result<[u8; 32], String> {
    if hex.len() != 64 {
        return Err(format!(
            "expected 64 lowercase hex chars for {label}, got {}",
            hex.len()
        ));
    }
    let mut bytes = [0u8; 32];
    let raw = hex.as_bytes();
    for (i, slot) in bytes.iter_mut().enumerate() {
        let hi = match raw[2 * i] {
            b'0'..=b'9' => raw[2 * i] - b'0',
            b'a'..=b'f' => raw[2 * i] - b'a' + 10,
            _ => return Err(format!("invalid lowercase hex digit in {label}")),
        };
        let lo = match raw[2 * i + 1] {
            b'0'..=b'9' => raw[2 * i + 1] - b'0',
            b'a'..=b'f' => raw[2 * i + 1] - b'a' + 10,
            _ => return Err(format!("invalid lowercase hex digit in {label}")),
        };
        *slot = (hi << 4) | lo;
    }
    Ok(bytes)
}

fn parse_verifying_key_hex(hex: &str, label: &str) -> Result<VerifyingKey, String> {
    let bytes = parse_hex_32(hex, label)?;
    VerifyingKey::from_bytes(&bytes).map_err(|e| format!("invalid Ed25519 {label}: {e}"))
}

fn parse_authority_key_hex(hex: &str) -> Result<VerifyingKey, String> {
    parse_verifying_key_hex(hex, "--authority-key")
}

fn parse_and_run(args: &[String]) -> ProcessExitCode {
    if args.is_empty() {
        return emit_error(
            ExitCode::Usage,
            FQUARRY_REF_492,
            "usage: fquarry-verify bundle --trust <root-ref> [--source-tree <dir>] [--authority-key <64-hex>] [--json] <bundle>",
        );
    }
    match args[0].as_str() {
        "--help" | "-h" | "help" => {
            let mut stdout = io::stdout().lock();
            let _ = writeln!(
                stdout,
                "Usage:\n  fquarry-verify bundle --trust <root-ref> [--source-tree <dir>] [--authority-key <64-hex>] [--json] <bundle>\n  {}\n  fquarry-verify collect --milestone <M0..M4> --input <collect.json> [--out <receipt.json>]\n  fquarry-verify assemble --milestone <M0..M4> --input <assemble.json> [--out <milestone.json>]",
                journal_cli::USAGE,
            );
            ProcessExitCode::from(ExitCode::Ok.as_u8())
        }
        "bundle" => run_bundle(&args[1..]),
        "journal" => journal_cli::run(&args[1..]),
        "collect" => run_collect(&args[1..]),
        "assemble" => run_assemble(&args[1..]),
        other => {
            let safe = truncate_utf8_bounded(other, 128);
            emit_error(
                ExitCode::Usage,
                FQUARRY_REF_492,
                &format!(
                    "unknown subcommand `{safe}`; expected `bundle`, `journal`, `collect`, or `assemble`"
                ),
            )
        }
    }
}

fn run_bundle(args: &[String]) -> ProcessExitCode {
    let mut trust_path: Option<PathBuf> = None;
    let mut bundle_path: Option<PathBuf> = None;
    let mut source_tree_root: Option<PathBuf> = None;
    let mut pinned_authority_key: Option<VerifyingKey> = None;
    // Verbatim scope-bearing flags, replayed in the `Pending` recovery action so a rerun keeps
    // the same authority key and source-tree check.
    let mut replay_flags: Vec<String> = Vec::new();

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--trust" => {
                if trust_path.is_some() {
                    return emit_error(
                        ExitCode::Usage,
                        FQUARRY_REF_492,
                        "flag `--trust` may be specified only once",
                    );
                }
                let Some(val) = args.get(i + 1) else {
                    return emit_error(
                        ExitCode::Usage,
                        FQUARRY_REF_492,
                        "missing value for `--trust`",
                    );
                };
                trust_path = Some(PathBuf::from(val));
                i += 2;
            }
            "--source-tree" => {
                if source_tree_root.is_some() {
                    return emit_error(
                        ExitCode::Usage,
                        FQUARRY_REF_492,
                        "flag `--source-tree` may be specified only once",
                    );
                }
                let Some(val) = args.get(i + 1) else {
                    return emit_error(
                        ExitCode::Usage,
                        FQUARRY_REF_492,
                        "missing value for `--source-tree`",
                    );
                };
                source_tree_root = Some(PathBuf::from(val));
                replay_flags.extend(["--source-tree".to_string(), val.clone()]);
                i += 2;
            }
            "--authority-key" => {
                if pinned_authority_key.is_some() {
                    return emit_error(
                        ExitCode::Usage,
                        FQUARRY_REF_492,
                        "flag `--authority-key` may be specified only once",
                    );
                }
                let Some(val) = args.get(i + 1) else {
                    return emit_error(
                        ExitCode::Usage,
                        FQUARRY_REF_492,
                        "missing value for `--authority-key`",
                    );
                };
                match parse_authority_key_hex(val) {
                    Ok(vk) => pinned_authority_key = Some(vk),
                    Err(msg) => return emit_error(ExitCode::Usage, FQUARRY_REF_492, &msg),
                }
                replay_flags.extend(["--authority-key".to_string(), val.clone()]);
                i += 2;
            }
            "--json" => {
                // JSON FMT-ENV-1 output is the sole output format; accepted for CLI ergonomics.
                i += 1;
            }
            flag if flag.starts_with('-') => {
                let safe = truncate_utf8_bounded(flag, 128);
                return emit_error(
                    ExitCode::Usage,
                    FQUARRY_REF_492,
                    &format!("unknown flag `{safe}` for `fquarry-verify bundle`"),
                );
            }
            positional => {
                if bundle_path.is_some() {
                    let safe = truncate_utf8_bounded(positional, 128);
                    return emit_error(
                        ExitCode::Usage,
                        FQUARRY_REF_492,
                        &format!("unexpected extra positional argument `{safe}`"),
                    );
                }
                bundle_path = Some(PathBuf::from(positional));
                i += 1;
            }
        }
    }

    let Some(trust) = trust_path else {
        return emit_error(
            ExitCode::Usage,
            FQUARRY_REF_492,
            "missing required `--trust <root-ref>` flag",
        );
    };
    let Some(bundle) = bundle_path else {
        return emit_error(
            ExitCode::Usage,
            FQUARRY_REF_492,
            "missing required positional `<bundle>` path",
        );
    };

    let ctx = VerifyContext {
        source_tree_root,
        pinned_authority_key,
        rerun_timeout: None,
        budget: Some(VERIFY_BUDGET),
    };

    match verify_bundle_file(&trust, &bundle, &ctx) {
        Ok(report) => {
            let exit = report.verdict().exit_code();
            let cut_id = report
                .registered_stage()
                .map_or("offline-verify-cut", |d| d.as_str())
                .to_string();
            let pending_action = match (trust.to_str(), bundle.to_str()) {
                (Some(t), Some(b))
                    if !t.trim().is_empty()
                        && !b.trim().is_empty()
                        && t.len() <= 1024
                        && b.len() <= 1024
                        && replay_flags.iter().all(|f| f.len() <= 1024) =>
                {
                    let mut argv = vec![
                        "fquarry-verify".to_string(),
                        "bundle".to_string(),
                        "--trust".to_string(),
                        t.to_string(),
                    ];
                    argv.extend(replay_flags);
                    argv.push(b.to_string());
                    Some(NextAction {
                        argv,
                        requires: ScopeKind::PublicRead,
                    })
                }
                _ => None,
            };
            match build_verdict_envelope_with_pending_action(
                report,
                &cut_id,
                build_digest(),
                pending_action,
            ) {
                Ok(env) => emit_json_and_exit(&env, exit),
                Err(e) => emit_error(
                    ExitCode::VerificationFailure,
                    &e.code,
                    &format!("failed building FMT-ENV-1 verdict envelope: {e}"),
                ),
            }
        }
        Err(err) => emit_error(err.exit_code(), err.refusal_code(), &err.to_string()),
    }
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CollectCliInput {
    verifier_principal: String,
    verifier_public_key_hex: String,
    allowed_runner_hosts: Vec<String>,
    build_cut_digest: fquarry_wire::WireDigest,
    slots: Vec<MilestoneStageSlot>,
    receipts: Vec<StageReceiptInput>,
    #[serde(default)]
    bootstrap_specs: Vec<BootstrapSmokeLogSpec>,
    #[serde(default)]
    bootstrap_logs: BTreeMap<String, String>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AssembleCliInput {
    verifier_public_key_hex: String,
    scope_gate_receipt_cut: fquarry_wire::WireDigest,
    scope_allowlist_digest: fquarry_wire::WireDigest,
    required_exit_stages: Vec<fquarry_wire::WireDigest>,
    delivered_capabilities: DeliveredCapabilityReport,
    collection_receipt: CollectionReceipt,
}

fn parse_milestone_io_flags(
    args: &[String],
    cmd: &str,
) -> Result<(MilestoneId, PathBuf, Option<PathBuf>), String> {
    let mut milestone: Option<MilestoneId> = None;
    let mut input: Option<PathBuf> = None;
    let mut out: Option<PathBuf> = None;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--milestone" => {
                if milestone.is_some() {
                    return Err(format!(
                        "flag `--milestone` may be specified only once in `{cmd}`"
                    ));
                }
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| format!("missing value for `--milestone` in `{cmd}`"))?;
                milestone = Some(MilestoneId::parse(val)?);
                i += 2;
            }
            "--input" => {
                if input.is_some() {
                    return Err(format!(
                        "flag `--input` may be specified only once in `{cmd}`"
                    ));
                }
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| format!("missing value for `--input` in `{cmd}`"))?;
                input = Some(PathBuf::from(val));
                i += 2;
            }
            "--out" => {
                if out.is_some() {
                    return Err(format!(
                        "flag `--out` may be specified only once in `{cmd}`"
                    ));
                }
                let val = args
                    .get(i + 1)
                    .ok_or_else(|| format!("missing value for `--out` in `{cmd}`"))?;
                out = Some(PathBuf::from(val));
                i += 2;
            }
            "--json" => i += 1,
            other => {
                return Err(format!(
                    "unknown argument `{}` for `fquarry-verify {cmd}`",
                    truncate_utf8_bounded(other, 64)
                ));
            }
        }
    }
    let m = milestone.ok_or_else(|| format!("missing `--milestone <M0..M4>` for `{cmd}`"))?;
    let inp = input.ok_or_else(|| format!("missing `--input <path>` for `{cmd}`"))?;
    Ok((m, inp, out))
}

fn run_collect(args: &[String]) -> ProcessExitCode {
    let (milestone, input_path, out_path) = match parse_milestone_io_flags(args, "collect") {
        Ok(v) => v,
        Err(msg) => return emit_error(ExitCode::Usage, FQUARRY_REF_492, &msg),
    };
    let raw = match fs::read(&input_path) {
        Ok(b) if b.len() <= VERIFY_BUDGET.max_encoded_bytes => b,
        Ok(_) => {
            return emit_error(
                ExitCode::VerificationFailure,
                "FQUARRY-REF-236",
                "collect input exceeds bounded decode budget",
            );
        }
        Err(e) => {
            return emit_error(
                ExitCode::FoundationIo,
                "FQUARRY-REF-235",
                &format!("cannot read collect input: {e}"),
            );
        }
    };
    let (inp, _): (CollectCliInput, _) = match from_strict_json(&raw, VERIFY_BUDGET) {
        Ok(v) => v,
        Err(e) => {
            return emit_error(
                ExitCode::VerificationFailure,
                "FQUARRY-REF-232",
                &format!("invalid collect input JSON: {}", e.message),
            );
        }
    };
    let vk = match parse_verifying_key_hex(&inp.verifier_public_key_hex, "verifier_public_key_hex")
    {
        Ok(k) => k,
        Err(e) => return emit_error(ExitCode::VerificationFailure, "FQUARRY-REF-232", &e),
    };
    let trust = CollectionTrust {
        verifier_principal: inp.verifier_principal,
        verifier_verifying_key: vk,
        allowed_runner_hosts: inp
            .allowed_runner_hosts
            .into_iter()
            .collect::<BTreeSet<_>>(),
        registered_bootstrap_logs: inp.bootstrap_specs,
    };
    let roster = match FrozenMilestoneRoster::freeze(milestone, &inp.slots) {
        Ok(r) => r,
        Err(e) => return emit_error(ExitCode::VerificationFailure, "FQUARRY-REF-233", &e),
    };
    match collect_milestone(
        &trust,
        &roster,
        &inp.build_cut_digest,
        &inp.receipts,
        &inp.bootstrap_logs,
    ) {
        Ok(receipt) => {
            if let Some(out) = out_path {
                let bytes = match receipt.canonical_jcs_bytes() {
                    Ok(b) => b,
                    Err(e) => {
                        return emit_error(
                            ExitCode::VerificationFailure,
                            "FQUARRY-REF-232",
                            &format!("failed canonicalizing collection receipt: {e}"),
                        );
                    }
                };
                if let Err(e) = fs::write(&out, &bytes) {
                    return emit_error(
                        ExitCode::FoundationIo,
                        "FQUARRY-REF-235",
                        &format!("failed writing collection receipt: {e}"),
                    );
                }
            }
            emit_json_and_exit(&receipt, ExitCode::Ok)
        }
        Err(failure) => emit_json_and_exit(&failure, ExitCode::VerificationFailure),
    }
}

fn run_assemble(args: &[String]) -> ProcessExitCode {
    let (milestone, input_path, out_path) = match parse_milestone_io_flags(args, "assemble") {
        Ok(v) => v,
        Err(msg) => return emit_error(ExitCode::Usage, FQUARRY_REF_492, &msg),
    };
    let raw = match fs::read(&input_path) {
        Ok(b) if b.len() <= VERIFY_BUDGET.max_encoded_bytes => b,
        Ok(_) => {
            return emit_error(
                ExitCode::VerificationFailure,
                "FQUARRY-REF-236",
                "assemble input exceeds bounded decode budget",
            );
        }
        Err(e) => {
            return emit_error(
                ExitCode::FoundationIo,
                "FQUARRY-REF-235",
                &format!("cannot read assemble input: {e}"),
            );
        }
    };
    let (inp, _): (AssembleCliInput, _) = match from_strict_json(&raw, VERIFY_BUDGET) {
        Ok(v) => v,
        Err(e) => {
            return emit_error(
                ExitCode::VerificationFailure,
                "FQUARRY-REF-232",
                &format!("invalid assemble input JSON: {}", e.message),
            );
        }
    };
    if inp.collection_receipt.milestone != milestone {
        return emit_error(
            ExitCode::VerificationFailure,
            "FQUARRY-REF-233",
            "collection receipt milestone does not match --milestone flag",
        );
    }
    let vk = match parse_verifying_key_hex(&inp.verifier_public_key_hex, "verifier_public_key_hex")
    {
        Ok(k) => k,
        Err(e) => return emit_error(ExitCode::VerificationFailure, "FQUARRY-REF-232", &e),
    };
    match assemble_milestone_bundle(
        &inp.collection_receipt,
        &inp.scope_gate_receipt_cut,
        &inp.scope_allowlist_digest,
        &inp.required_exit_stages,
        inp.delivered_capabilities,
        &vk,
    ) {
        Ok(receipt) => {
            if let Some(out) = out_path
                && let Ok(bytes) = receipt.canonical_jcs_bytes()
                && let Err(e) = fs::write(&out, &bytes)
            {
                return emit_error(
                    ExitCode::FoundationIo,
                    "FQUARRY-REF-235",
                    &format!("failed writing milestone receipt: {e}"),
                );
            }
            emit_json_and_exit(&receipt, ExitCode::Ok)
        }
        Err(failure) => emit_json_and_exit(&failure, ExitCode::VerificationFailure),
    }
}

fn main() -> ProcessExitCode {
    // `std::env::args()` panics (exit 101) on a non-UTF-8 argument; refuse it as usage (exit 2).
    let mut args = Vec::new();
    for arg in std::env::args_os().skip(1) {
        match arg.into_string() {
            Ok(s) => args.push(s),
            Err(raw) => {
                let shown = truncate_utf8_bounded(&raw.to_string_lossy(), 128);
                return emit_error(
                    ExitCode::Usage,
                    FQUARRY_REF_492,
                    &format!("argument `{shown}` is not valid UTF-8"),
                );
            }
        }
    }
    parse_and_run(&args)
}
