#![forbid(unsafe_code)]
//! `fquarry-verify` — independent offline verification binary (WP-06 / BD-013, §40.8).
//!
//! Parses its own fixed argv (`fquarry-verify bundle --trust <root-ref> [--source-tree <dir>] [--authority-key <64-hex>] [--stage-receipt <new file>] [--json] <bundle>`)
//! without linking `fquarry-cli`'s generated parser (keeping its trusted code base small).
//! Verifier identity ALWAYS comes strictly from the verifier-owned `TrustRoot` and can
//! never be overridden via CLI flags (INV-VERIFY-1).
//! Emits canonical `FMT-ENV-1` JSON on stdout and exits strictly on `{0, 2, 4, 5, 7, 8}`
//! (never exit `1`).

mod journal_cli;

use std::collections::BTreeMap;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::ExitCode as ProcessExitCode;

use ed25519_dalek::VerifyingKey;
use fquarry_verify::gates::bundle::{CleanBuildManifest, VERIFY_BUDGET};
use fquarry_verify::gates::collect::{
    CapabilityStatement, CollectionReceipt, CollectionTrust, CutFreezeRecord,
    DeliveredCapabilityReport, FrozenMilestoneRoster, MilestoneId, StageReceiptInput,
    assemble_milestone_bundle, bootstrap_log_specs, check_bootstrap_logs, check_collection,
    collect_milestone, collect_row, milestone_slots, required_exit_stages,
};
use fquarry_verify::gates::trust_root::load_trust_root;
use fquarry_verify::gates::verdict::{
    FQUARRY_REF_232, FQUARRY_REF_233, FQUARRY_REF_235, FQUARRY_REF_492, VerificationReport,
    build_operational_error_envelope, build_verdict_envelope_with_pending_action,
    truncate_utf8_bounded,
};
use fquarry_verify::gates::verify::{
    VerifyContext, VerifyError, load_bundle, read_input_file, verify_bundle,
};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::WireDigest;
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
            "usage: fquarry-verify bundle --trust <root-ref> [--source-tree <dir>] [--authority-key <64-hex>] [--stage-receipt <new file>] [--json] <bundle>",
        );
    }
    match args[0].as_str() {
        "--help" | "-h" | "help" => {
            let mut stdout = io::stdout().lock();
            let _ = writeln!(
                stdout,
                "Usage:\n  fquarry-verify bundle --trust <root-ref> [--source-tree <dir>] [--authority-key <64-hex>] [--stage-receipt <new file>] [--json] <bundle>\n  {}\n  fquarry-verify collect --milestone <M0..M4> --trust <root-ref> --source-tree <dir> --manifest <build-manifest.json> --verifier-key <64-hex> --input <receipts.json> [--only <cut|roster|bootstrap-logs|row key>] [--out <new file>]\n  fquarry-verify assemble --milestone <M0..M4> --source-tree <dir> --manifest <build-manifest.json> --verifier-key <64-hex> --input <assembly.json> [--only <cut|capabilities|row key>] [--out <new file>]",
                journal_cli::USAGE,
            );
            ProcessExitCode::from(ExitCode::Ok.as_u8())
        }
        "bundle" => run_bundle(&args[1..]),
        "journal" => journal_cli::run(&args[1..]),
        "collect" => run_collect(&args[1..]).unwrap_or_else(emit_refused),
        "assemble" => run_assemble(&args[1..]).unwrap_or_else(emit_refused),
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
    let mut stage_receipt: Option<PathBuf> = None;
    // Verbatim scope-bearing flags, replayed in the `Pending` recovery action so a rerun keeps
    // the same authority key and source-tree check, and writes the same stage receipt.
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
            "--stage-receipt" => {
                if stage_receipt.is_some() {
                    return emit_error(
                        ExitCode::Usage,
                        FQUARRY_REF_492,
                        "flag `--stage-receipt` may be specified only once",
                    );
                }
                let Some(val) = args.get(i + 1) else {
                    return emit_error(
                        ExitCode::Usage,
                        FQUARRY_REF_492,
                        "missing value for `--stage-receipt`",
                    );
                };
                stage_receipt = Some(PathBuf::from(val));
                replay_flags.extend(["--stage-receipt".to_string(), val.clone()]);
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

    match verify_files(&trust, &bundle, &ctx, stage_receipt.as_deref()) {
        Ok(report) => {
            let exit = report.verdict().exit_code();
            let cut_id = report
                .registered_stage()
                .map_or("", |d| d.as_str())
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
        Err(stopped) => emit_refused(stopped),
    }
}

/// Why a subcommand stops without a verdict: exit code, refusal code and message.
type Refused = (ExitCode, &'static str, String);

fn usage(message: String) -> Refused {
    (ExitCode::Usage, FQUARRY_REF_492, message)
}

fn invalid(message: String) -> Refused {
    (ExitCode::VerificationFailure, FQUARRY_REF_232, message)
}

fn refused(error: &VerifyError) -> Refused {
    (error.exit_code(), error.refusal_code(), error.to_string())
}

fn emit_refused((code, refusal, message): Refused) -> ProcessExitCode {
    emit_error(code, refusal, &message)
}

/// Verify the bundle file. For a `Pass`, also write the unsigned receipt of its stage to `stage_receipt`.
fn verify_files(
    trust: &Path,
    bundle: &Path,
    ctx: &VerifyContext,
    stage_receipt: Option<&Path>,
) -> Result<VerificationReport, Refused> {
    let root = load_trust_root(trust, VERIFY_BUDGET).map_err(|e| refused(&e.into()))?;
    let bundle = load_bundle(bundle, VERIFY_BUDGET).map_err(|e| refused(&e))?;
    let report = verify_bundle(&root, &bundle, ctx);
    if let Some(path) = stage_receipt
        && report.closes_gate()
    {
        let receipt = StageReceiptInput::of_pass(&report, &bundle, &root).map_err(invalid)?;
        write_new(path, &receipt)?;
    }
    Ok(report)
}

/// Write canonical JSON to a file that must not exist yet, so that no receipt replaces another one.
fn write_new<T: serde::Serialize>(path: &Path, value: &T) -> Result<(), Refused> {
    let bytes = to_jcs_bytes(value, VERIFY_BUDGET).map_err(|e| invalid(e.message))?;
    fs::File::create_new(path)
        .and_then(|mut file| file.write_all(&bytes))
        .map_err(|e| {
            (
                ExitCode::FoundationIo,
                FQUARRY_REF_235,
                format!("cannot write `{}`: {e}", path.display()),
            )
        })
}

/// The flags of `collect` and `assemble`: each at most once, with a value.
struct Flags<'a>(BTreeMap<&'a str, &'a str>);

impl<'a> Flags<'a> {
    fn parse(args: &'a [String], cmd: &str, known: &[&str]) -> Result<Self, Refused> {
        let mut given = BTreeMap::new();
        let mut words = args.iter().map(String::as_str);
        while let Some(flag) = words.next() {
            if flag == "--json" {
                continue;
            }
            if !known.contains(&flag) {
                return Err(usage(format!(
                    "unknown argument `{}` for `fquarry-verify {cmd}`",
                    truncate_utf8_bounded(flag, 64)
                )));
            }
            let value = words
                .next()
                .ok_or_else(|| usage(format!("missing value for `{flag}` in `{cmd}`")))?;
            if given.insert(flag, value).is_some() {
                return Err(usage(format!(
                    "flag `{flag}` may be specified only once in `{cmd}`"
                )));
            }
        }
        Ok(Self(given))
    }

    fn need(&self, flag: &str) -> Result<&'a str, Refused> {
        self.0
            .get(flag)
            .copied()
            .ok_or_else(|| usage(format!("missing `{flag}`")))
    }

    fn milestone(&self) -> Result<MilestoneId, Refused> {
        MilestoneId::parse(self.need("--milestone")?).map_err(usage)
    }

    fn verifier_key(&self) -> Result<VerifyingKey, Refused> {
        parse_verifying_key_hex(self.need("--verifier-key")?, "--verifier-key").map_err(usage)
    }

    /// The source tree and the record of the frozen cut. Nothing in the input file can name another cut, and a tree
    /// that the manifest does not describe is refused.
    fn frozen_cut(&self) -> Result<(&'a Path, CutFreezeRecord), Refused> {
        let tree = Path::new(self.need("--source-tree")?);
        let raw = read_input_file(
            "build manifest",
            Path::new(self.need("--manifest")?),
            VERIFY_BUDGET,
        )
        .map_err(|e| refused(&e))?;
        let manifest = CleanBuildManifest::decode_strict(&raw, VERIFY_BUDGET)
            .map_err(|e| invalid(format!("build manifest: {}", e.message)))?;
        let cut = CutFreezeRecord::of_tree(self.milestone()?, tree, &manifest).map_err(invalid)?;
        Ok((tree, cut))
    }

    /// `--only PART`: print one part and nothing else, so that a driver's log can hold a step for each.
    fn only(&self) -> Option<&'a str> {
        self.0.get("--only").copied()
    }

    fn input<T: serde::de::DeserializeOwned>(&self) -> Result<T, Refused> {
        let raw = read_input_file("input", Path::new(self.need("--input")?), VERIFY_BUDGET)
            .map_err(|e| refused(&e))?;
        let (input, _) = from_strict_json(&raw, VERIFY_BUDGET)
            .map_err(|e| invalid(format!("invalid input JSON: {}", e.message)))?;
        Ok(input)
    }

    /// Write the result to `--out` if that is given, and print it.
    fn deliver<T: serde::Serialize>(&self, result: &T) -> Result<ProcessExitCode, Refused> {
        if let Some(out) = self.0.get("--out") {
            write_new(Path::new(out), result)?;
        }
        Ok(emit_json_and_exit(result, ExitCode::Ok))
    }
}

/// What the collector is given. The stages that it needs, the cut and the verifier are no part of it.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct CollectInput {
    receipts: Vec<StageReceiptInput>,
    /// The text of each log by its bead. The frozen tree says which logs and steps there must be.
    #[serde(default)]
    bootstrap_logs: BTreeMap<String, String>,
}

#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct AssembleInput {
    collection_receipt: CollectionReceipt,
    /// What a person states about the milestone (§6.6). Only the whole receipt and `--only capabilities` need it.
    #[serde(default)]
    statement: Option<CapabilityStatement>,
}

fn no_such_part(part: &str, known: &str) -> Refused {
    usage(format!(
        "`--only {}` names no part; expected {known} or the key of a row",
        truncate_utf8_bounded(part, 128)
    ))
}

fn run_collect(args: &[String]) -> Result<ProcessExitCode, Refused> {
    let flags = Flags::parse(
        args,
        "collect",
        &[
            "--milestone",
            "--trust",
            "--source-tree",
            "--manifest",
            "--verifier-key",
            "--input",
            "--only",
            "--out",
        ],
    )?;
    let milestone = flags.milestone()?;
    let verifier_verifying_key = flags.verifier_key()?;
    let root = load_trust_root(Path::new(flags.need("--trust")?), VERIFY_BUDGET)
        .map_err(|e| refused(&e.into()))?;
    let (tree, cut) = flags.frozen_cut()?;
    if flags.only() == Some("cut") {
        return flags.deliver(&cut);
    }
    let cut = cut.clean_build_manifest_digest;
    let roster = milestone_slots(milestone, tree, &root)
        .and_then(|slots| FrozenMilestoneRoster::freeze(milestone, &slots))
        .map_err(|message| (ExitCode::VerificationFailure, FQUARRY_REF_233, message))?;
    if flags.only() == Some("roster") {
        return flags.deliver(&roster);
    }
    let trust = CollectionTrust {
        verifier_principal: root.verifier_principal.as_str().to_owned(),
        verifier_verifying_key,
        registered_bootstrap_logs: bootstrap_log_specs(milestone, tree)
            .map_err(|message| (ExitCode::VerificationFailure, FQUARRY_REF_233, message))?,
    };
    let input: CollectInput = flags.input()?;
    let (receipts, logs) = (&input.receipts, &input.bootstrap_logs);
    let answer = match flags.only() {
        None => collect_milestone(&trust, &roster, &cut, receipts, logs)
            .map(|receipt| flags.deliver(&receipt)),
        Some("bootstrap-logs") => check_bootstrap_logs(&trust.registered_bootstrap_logs, logs)
            .map(|checks| flags.deliver(&checks)),
        Some(part) => WireDigest::parse_hex(part)
            .ok()
            .and_then(|key| collect_row(&trust, &roster, &cut, receipts, &key))
            .ok_or_else(|| no_such_part(part, "`cut`, `roster`, `bootstrap-logs`"))?
            .map(|record| flags.deliver(&record)),
    };
    answer.unwrap_or_else(|failure| Ok(emit_json_and_exit(&failure, ExitCode::VerificationFailure)))
}

fn run_assemble(args: &[String]) -> Result<ProcessExitCode, Refused> {
    let flags = Flags::parse(
        args,
        "assemble",
        &[
            "--milestone",
            "--source-tree",
            "--manifest",
            "--verifier-key",
            "--input",
            "--only",
            "--out",
        ],
    )?;
    let milestone = flags.milestone()?;
    let verifier_verifying_key = flags.verifier_key()?;
    let (tree, cut) = flags.frozen_cut()?;
    if flags.only() == Some("cut") {
        return flags.deliver(&cut);
    }
    let cut = cut.clean_build_manifest_digest;
    let AssembleInput {
        collection_receipt: collection,
        statement,
    } = flags.input()?;
    if collection.milestone != milestone {
        return Err((
            ExitCode::VerificationFailure,
            FQUARRY_REF_233,
            "collection receipt milestone does not match --milestone flag".to_owned(),
        ));
    }
    let scope = read_input_file(
        "milestone scope",
        &tree.join("registries/scope.toml"),
        VERIFY_BUDGET,
    )
    .map_err(|e| refused(&e))?;
    let required = String::from_utf8(scope.clone())
        .map_err(|e| e.to_string())
        .and_then(|text| required_exit_stages(milestone, &text))
        .map_err(|e| invalid(format!("registries/scope.toml: {e}")))?;
    let stated = || {
        statement
            .clone()
            .ok_or_else(|| invalid("the input holds no `statement` (§6.6)".to_owned()))
    };
    let check = || check_collection(&collection, &cut, &required, &verifier_verifying_key);
    let answer = match flags.only() {
        None => assemble_milestone_bundle(
            &collection,
            &cut,
            &blake3_wire_digest(&scope),
            &required,
            stated()?,
            &verifier_verifying_key,
        )
        .map(|receipt| flags.deliver(&receipt)),
        Some("capabilities") => {
            let statement = stated()?;
            check()
                .and_then(|_| DeliveredCapabilityReport::new(statement, &collection))
                .map(|report| flags.deliver(&report))
        }
        Some(part) => check().map(|checked| {
            // The collection receipt itself fills the collector's own row.
            if collection
                .collector_output_stage
                .as_ref()
                .is_some_and(|own| own.as_str() == part)
            {
                return flags.deliver(&checked);
            }
            let record = collection
                .stage_records
                .iter()
                .find(|record| record.stage_key.as_str() == part)
                .ok_or_else(|| no_such_part(part, "`cut`, `capabilities`"))?;
            flags.deliver(record)
        }),
    };
    answer.unwrap_or_else(|failure| Ok(emit_json_and_exit(&failure, ExitCode::VerificationFailure)))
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
