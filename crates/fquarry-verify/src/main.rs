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

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::ExitCode as ProcessExitCode;

use ed25519_dalek::VerifyingKey;
use fquarry_verify::gates::bundle::VERIFY_BUDGET;
use fquarry_verify::gates::verdict::{
    FQUARRY_REF_492, build_operational_error_envelope, build_verdict_envelope_with_pending_action,
    truncate_utf8_bounded,
};
use fquarry_verify::gates::verify::{VerifyContext, verify_bundle_file};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::canonical::to_jcs_bytes;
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

fn parse_authority_key_hex(hex: &str) -> Result<VerifyingKey, String> {
    if hex.len() != 64 {
        return Err(format!(
            "expected 64 lowercase hex chars for --authority-key, got {}",
            hex.len()
        ));
    }
    let mut bytes = [0u8; 32];
    let raw = hex.as_bytes();
    for (i, slot) in bytes.iter_mut().enumerate() {
        let hi = match raw[2 * i] {
            b'0'..=b'9' => raw[2 * i] - b'0',
            b'a'..=b'f' => raw[2 * i] - b'a' + 10,
            _ => return Err("invalid lowercase hex digit in --authority-key".to_string()),
        };
        let lo = match raw[2 * i + 1] {
            b'0'..=b'9' => raw[2 * i + 1] - b'0',
            b'a'..=b'f' => raw[2 * i + 1] - b'a' + 10,
            _ => return Err("invalid lowercase hex digit in --authority-key".to_string()),
        };
        *slot = (hi << 4) | lo;
    }
    VerifyingKey::from_bytes(&bytes).map_err(|e| format!("invalid Ed25519 --authority-key: {e}"))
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
                "Usage:\n  fquarry-verify bundle --trust <root-ref> [--source-tree <dir>] [--authority-key <64-hex>] [--json] <bundle>\n  {}",
                journal_cli::USAGE,
            );
            ProcessExitCode::from(ExitCode::Ok.as_u8())
        }
        "bundle" => run_bundle(&args[1..]),
        "journal" => journal_cli::run(&args[1..]),
        other => {
            let safe = truncate_utf8_bounded(other, 128);
            emit_error(
                ExitCode::Usage,
                FQUARRY_REF_492,
                &format!("unknown subcommand `{safe}`; expected `bundle` or `journal`"),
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
