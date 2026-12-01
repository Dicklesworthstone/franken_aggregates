//! Integration and unit tests for `fquarry-cli` (WP-01 / BD-002).
//!
//! Covers:
//! - App. I.3 / §12.5 typed `FQUARRY_REF_492` (exit 2) and §36.6 `FQUARRY_REF_533` (exit 4) constants;
//! - Table lookup over all registered paths and aliases;
//! - M0 absence control (`action simulate` absent from executable table, exit 2 `FQUARRY-REF-492`,
//!   next action `fquarry robot-docs tour`);
//! - Unknown verb, unknown flag, unexpected positional, repeated single-valued reference;
//! - Option values above active milestone (`plant evaluate-slate --tier t0` ok vs `--tier t1` exit 2);
//! - Active parser route with unavailable integration (`FQUARRY-REF-533` exit 4, never 492);
//! - Strict `FMT-ENV-1` decoding (`decode_envelope_strict`) with false-only `NoClaimFlags` on every reply;
//! - Live `fquarry` subprocess execution on exit-0 and exit-2 invocations.

use std::collections::BTreeSet;
use std::process::Command;

use fquarry_cli::verbs::{
    ACTIVE_MILESTONE, EFFECTIVE_VERSION_HASH, EXECUTABLE_VERBS, EXTERNAL_ADMITTED_VERBS,
    GeneratedFlag, GeneratedPositional, GeneratedVerb,
};
use fquarry_cli::{
    FQUARRY_REF_492, FQUARRY_REF_533, MinimalRoutePayload, ParseFailureKind, UNKNOWN_VERB_REMEDY,
    dispatch_argv, dispatch_argv_against, lookup_verb, lookup_verb_in_table, parse_argv_against,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::{ExitCode, RefusalKind, Status, decode_envelope_strict};
use fquarry_wire::noclaim::NoClaimFlags;
use proptest::prelude::*;

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| (*s).to_string()).collect()
}

fn assert_all_no_claim_flags_false(raw_jcs: &str) {
    let val: serde_json::Value = serde_json::from_str(raw_jcs).expect("valid JSON");
    let flags_obj = val
        .get("flags")
        .and_then(|v| v.as_object())
        .expect("envelope carries `flags` object");
    assert_eq!(flags_obj.len(), NoClaimFlags::flag_names().len());
    for &flag_name in NoClaimFlags::flag_names() {
        assert_eq!(
            flags_obj.get(flag_name).and_then(|v| v.as_bool()),
            Some(false),
            "no-claim flag `{flag_name}` must be strictly false"
        );
    }
}

#[test]
fn refusal_492_and_533_constants_match_plan_rows() {
    assert_eq!(FQUARRY_REF_492.code, "FQUARRY-REF-492");
    assert_eq!(FQUARRY_REF_492.exit, ExitCode::Usage);
    assert_eq!(FQUARRY_REF_492.exit.as_u8(), 2);
    assert_eq!(FQUARRY_REF_492.kind, RefusalKind::Usage);
    assert_eq!(
        FQUARRY_REF_492.default_remedy,
        "fquarry robot-docs verb NAME"
    );
    assert_eq!(UNKNOWN_VERB_REMEDY, "fquarry robot-docs tour");

    assert_eq!(FQUARRY_REF_533.code, "FQUARRY-REF-533");
    assert_eq!(FQUARRY_REF_533.exit, ExitCode::Degraded);
    assert_eq!(FQUARRY_REF_533.exit.as_u8(), 4);
    assert_eq!(FQUARRY_REF_533.kind, RefusalKind::Integration);
    assert_eq!(FQUARRY_REF_533.default_remedy, "fquarry robot-docs tour");
}

#[test]
fn table_lookup_resolves_every_registered_path_and_alias() {
    assert_eq!(ACTIVE_MILESTONE, "M0");
    assert_eq!(EFFECTIVE_VERSION_HASH.len(), 64);
    assert_eq!(EXECUTABLE_VERBS.len(), 8);

    // Every registered M0 entry point resolves by primary path.
    for verb in EXECUTABLE_VERBS {
        let (found, via_alias) = lookup_verb(verb.path).expect("registered path must resolve");
        assert_eq!(found.id, verb.id);
        assert!(!via_alias);
    }

    // Bare invocation resolves to triage.
    let (bare, via_alias) = lookup_verb(&[]).expect("bare default must resolve");
    assert_eq!(bare.id, "triage");
    assert!(!via_alias);

    // Alias lookup against a fixture table containing §8.6 `claim explain` / `claim why`.
    static ALIAS_TABLE: &[GeneratedVerb] = &[GeneratedVerb {
        id: "claim.explain",
        path: &["claim", "explain"],
        aliases: &[&["claim", "why"]],
        binary: "fquarry",
        bare_default: false,
        milestone: "M0",
        owner: "WP-07/BD-024.02",
        proof: "GATE-SURF-01",
        integration_available: true,
        kind: "query",
        visibility: "scoped",
        input_schema: "fquarry.claim.explain.request.v1",
        output_schema: "fquarry.envelope.v1",
        units_basis: "none",
        world_mask: 15,
        action_class: None,
        summary: "Scoped cut, lineage, basis and optional flip margins.",
        allowed_exits: &[0, 2, 4, 8],
        refusal_codes: &["FQUARRY-REF-492"],
        next_actions: &["fquarry robot-docs tour"],
        safe_examples: &["fquarry claim explain --ref CLM-1"],
        flags: &[GeneratedFlag {
            name: "--ref",
            takes_value: true,
            repeatable: false,
            single_valued_ref: true,
            required: false,
            allowed_values: None,
        }],
        positionals: &[GeneratedPositional {
            name: "ref",
            required: true,
            variadic: false,
            single_valued_ref: true,
            ref_flag_aliases: &["--ref"],
        }],
    }];

    let (primary, is_alias) = lookup_verb_in_table(ALIAS_TABLE, &["claim", "explain"])
        .expect("primary path must resolve");
    assert_eq!(primary.id, "claim.explain");
    assert!(!is_alias);

    let (aliased, is_alias) =
        lookup_verb_in_table(ALIAS_TABLE, &["claim", "why"]).expect("alias path must resolve");
    assert_eq!(aliased.id, "claim.explain");
    assert!(is_alias);

    let parsed = parse_argv_against(ALIAS_TABLE, &strings(&["claim", "why", "--ref", "CLM-42"]))
        .expect("alias invocation with --ref should parse");
    assert_eq!(parsed.verb.id, "claim.explain");
    assert!(parsed.matched_via_alias);
    assert_eq!(
        parsed.positionals.get("ref").map(Vec::as_slice),
        Some(&["CLM-42".to_string()][..])
    );

    // Repeating single-valued ref (positional + --ref) on alias exits 2 with FQUARRY-REF-492
    // and next action targeting the canonical verb path `claim explain`.
    let dup = dispatch_argv_against(
        ALIAS_TABLE,
        &strings(&["claim", "why", "CLM-42", "--ref", "CLM-42"]),
    );
    assert_eq!(dup.exit_code, ExitCode::Usage);
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        dup.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict FMT-ENV-1 decode");
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "verb", "claim", "explain"])
    );
}

#[test]
fn action_simulate_absent_at_m0_and_exits_2_with_ref_492() {
    assert!(
        EXECUTABLE_VERBS
            .iter()
            .all(|v| v.id != "action.simulate" && v.path != ["action", "simulate"]),
        "M1 `action.simulate` must be absent from M0 EXECUTABLE_VERBS"
    );
    assert!(
        EXTERNAL_ADMITTED_VERBS
            .iter()
            .all(|v| v.id != "action.simulate"),
        "M1 `action.simulate` must be absent from M0 EXTERNAL_ADMITTED_VERBS"
    );
    assert!(lookup_verb(&["action", "simulate"]).is_none());

    let out = dispatch_argv(&strings(&["action", "simulate", "--json"]));
    assert_eq!(out.exit_code, ExitCode::Usage);
    assert_eq!(out.refusal_code, Some("FQUARRY-REF-492"));
    assert!(
        out.stderr_line
            .as_deref()
            .is_some_and(|s| s.contains("FQUARRY-REF-492"))
    );
    assert_all_no_claim_flags_false(&out.stdout_jcs);

    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        out.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict FMT-ENV-1 decode");
    assert_eq!(env.status, Status::UsageRefused);
    assert_eq!(env.exit, ExitCode::Usage);
    assert_eq!(env.flags, NoClaimFlags::FALSE);
    let refusal = env.refusal.expect("exit-2 envelope must carry refusal");
    assert_eq!(refusal.code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "tour"])
    );
}

#[test]
fn unknown_verb_exits_2_with_ref_492_and_tour_remedy() {
    let out = dispatch_argv(&strings(&["no-such-noun", "no-such-verb", "--json"]));
    assert_eq!(out.exit_code, ExitCode::Usage);
    assert_eq!(out.refusal_code, Some("FQUARRY-REF-492"));
    assert_all_no_claim_flags_false(&out.stdout_jcs);

    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        out.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict FMT-ENV-1 decode");
    assert_eq!(env.status, Status::UsageRefused);
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "tour"])
    );
}

#[test]
fn unknown_flag_argument_and_repeated_ref_exit_2_with_verb_remedy() {
    // Unknown flag on single-token entry point `doctor`.
    let unk_flag = dispatch_argv(&strings(&["doctor", "--no-such-flag"]));
    assert_eq!(unk_flag.exit_code, ExitCode::Usage);
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        unk_flag.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict decode");
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "verb", "doctor"])
    );
    assert_all_no_claim_flags_false(&unk_flag.stdout_jcs);

    // Unknown flag on multi-token entry point `robot-docs tour`.
    let unk_multi = dispatch_argv(&strings(&["robot-docs", "tour", "--bogus"]));
    assert_eq!(unk_multi.exit_code, ExitCode::Usage);
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        unk_multi.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict decode");
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "verb", "robot-docs", "tour"])
    );

    // Unexpected positional argument on `triage`.
    let extra_arg = dispatch_argv(&strings(&["triage", "unexpected-arg"]));
    assert_eq!(extra_arg.exit_code, ExitCode::Usage);
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        extra_arg.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict decode");
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "verb", "triage"])
    );

    // Repeated single-valued reference on `robot-docs refusal` (positional + `--code`).
    let dup_ref = dispatch_argv(&strings(&[
        "robot-docs",
        "refusal",
        "FQUARRY-REF-492",
        "--code",
        "FQUARRY-REF-492",
    ]));
    assert_eq!(dup_ref.exit_code, ExitCode::Usage);
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        dup_ref.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict decode");
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "verb", "robot-docs", "refusal"])
    );

    // Repeated `--code` flag on `robot-docs refusal`.
    let dup_flag = dispatch_argv(&strings(&[
        "robot-docs",
        "refusal",
        "--code",
        "FQUARRY-REF-492",
        "--code",
        "FQUARRY-REF-533",
    ]));
    assert_eq!(dup_flag.exit_code, ExitCode::Usage);
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        dup_flag.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict decode");
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "verb", "robot-docs", "refusal"])
    );
}

#[test]
fn registered_entry_points_resolve_with_strict_fmt_env_1() {
    let cases: &[(&[&str], &str)] = &[
        (&[], "triage"),
        (&["--json"], "triage"),
        (&["triage", "--json"], "triage"),
        (&["next", "--json"], "next"),
        (&["capabilities", "--json"], "capabilities"),
        (&["doctor", "--json"], "doctor"),
        (&["robot-docs", "tour", "--json"], "robot-docs.tour"),
        (&["robot-docs", "verb", "triage"], "robot-docs.verb"),
        (
            &["robot-docs", "refusal", "FQUARRY-REF-492"],
            "robot-docs.refusal",
        ),
        (
            &["robot-docs", "refusal", "--code", "FQUARRY-REF-492"],
            "robot-docs.refusal",
        ),
        (&["robot-docs", "schemas", "--json"], "robot-docs.schemas"),
    ];

    for &(argv, expected_verb) in cases {
        let out = dispatch_argv(&strings(argv));
        assert_eq!(
            out.exit_code,
            ExitCode::Ok,
            "registered entry point {:?} failed: {:?}",
            argv,
            out.stderr_line
        );
        assert!(out.stderr_line.is_none());
        assert_all_no_claim_flags_false(&out.stdout_jcs);

        let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
            out.stdout_jcs.as_bytes(),
            DecodeBudget::standard(),
        )
        .expect("strict FMT-ENV-1 decode");
        assert_eq!(env.status, Status::Ok);
        assert_eq!(env.verb, expected_verb);
        assert!(env.refusal.is_none());
        let data = env.data.expect("exit-0 reply must carry data payload");
        assert_eq!(data.verb_id, expected_verb);
        assert_eq!(data.effective_version_hash, EFFECTIVE_VERSION_HASH);
    }

    // `verify.bundle` belongs to `fquarry-verify`, NOT the `fquarry` executable table.
    assert!(
        EXTERNAL_ADMITTED_VERBS
            .iter()
            .any(|v| v.id == "verify.bundle")
    );
    let wrong_bin = dispatch_argv(&strings(&["bundle", "--json"]));
    assert_eq!(wrong_bin.exit_code, ExitCode::Usage);
    assert_eq!(wrong_bin.refusal_code, Some("FQUARRY-REF-492"));
}

#[test]
fn option_value_above_milestone_exits_2_with_ref_492() {
    // Plan §34.7 fixture: `plant evaluate-slate --tier t0` admitted at M0; `t1` gated to M1
    // and therefore omitted from `allowed_values` at M0.
    static PLANT_M0_TABLE: &[GeneratedVerb] = &[GeneratedVerb {
        id: "plant.evaluate-slate",
        path: &["plant", "evaluate-slate"],
        aliases: &[],
        binary: "fquarry",
        bare_default: false,
        milestone: "M0",
        owner: "WP-11/BD-025",
        proof: "GATE-PLANT-01",
        integration_available: true,
        kind: "query",
        visibility: "scoped",
        input_schema: "fquarry.plant.evaluate_slate.request.v1",
        output_schema: "fquarry.envelope.v1",
        units_basis: "dry_short_ton",
        world_mask: 15,
        action_class: None,
        summary: "Evaluate a joint product slate at an admitted tier.",
        allowed_exits: &[0, 2, 4, 8],
        refusal_codes: &["FQUARRY-REF-492"],
        next_actions: &["fquarry robot-docs tour"],
        safe_examples: &["fquarry plant evaluate-slate --tier t0 --json"],
        flags: &[GeneratedFlag {
            name: "--tier",
            takes_value: true,
            repeatable: false,
            single_valued_ref: false,
            required: true,
            allowed_values: Some(&["t0"]),
        }],
        positionals: &[],
    }];

    // M0 value `t0` parses and exits 0.
    let ok = dispatch_argv_against(
        PLANT_M0_TABLE,
        &strings(&["plant", "evaluate-slate", "--tier", "t0", "--json"]),
    );
    assert_eq!(ok.exit_code, ExitCode::Ok);

    // M1 value `t1` is omitted at M0 -> exits 2 with FQUARRY-REF-492.
    let err = parse_argv_against(
        PLANT_M0_TABLE,
        &strings(&["plant", "evaluate-slate", "--tier", "t1", "--json"]),
    )
    .expect_err("above-milestone option value `t1` must fail at M0");
    assert_eq!(err.kind, ParseFailureKind::InvalidOptionValue);

    let refused = dispatch_argv_against(
        PLANT_M0_TABLE,
        &strings(&["plant", "evaluate-slate", "--tier=t1", "--json"]),
    );
    assert_eq!(refused.exit_code, ExitCode::Usage);
    assert_eq!(refused.refusal_code, Some("FQUARRY-REF-492"));
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        refused.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict decode");
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "verb", "plant", "evaluate-slate"])
    );
}

#[test]
fn active_route_with_unavailable_integration_exits_4_with_ref_533_never_492() {
    static UNAVAILABLE_INTEGRATION_TABLE: &[GeneratedVerb] = &[GeneratedVerb {
        id: "acct.status",
        path: &["acct", "status"],
        aliases: &[],
        binary: "fquarry",
        bare_default: false,
        milestone: "M0",
        owner: "WP-18/BD-042.02",
        proof: "GATE-ACCT-01",
        integration_available: false,
        kind: "accounting",
        visibility: "scoped",
        input_schema: "fquarry.acct.status.request.v1",
        output_schema: "fquarry.envelope.v1",
        units_basis: "usd_cents",
        world_mask: 15,
        action_class: None,
        summary: "Accounting worker status when integration is unavailable.",
        allowed_exits: &[0, 2, 4, 8],
        refusal_codes: &["FQUARRY-REF-492", "FQUARRY-REF-533"],
        next_actions: &["fquarry robot-docs tour"],
        safe_examples: &["fquarry acct status --json"],
        flags: &[],
        positionals: &[],
    }];

    let out = dispatch_argv_against(
        UNAVAILABLE_INTEGRATION_TABLE,
        &strings(&["acct", "status", "--json"]),
    );
    assert_eq!(out.exit_code, ExitCode::Degraded);
    assert_eq!(out.exit_code.as_u8(), 4);
    assert_eq!(out.refusal_code, Some("FQUARRY-REF-533"));
    assert_ne!(out.refusal_code, Some("FQUARRY-REF-492"));
    assert_all_no_claim_flags_false(&out.stdout_jcs);

    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        out.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict FMT-ENV-1 decode");
    assert_eq!(env.status, Status::Degraded);
    assert_eq!(env.exit, ExitCode::Degraded);
    let refusal = env.refusal.expect("exit-4 refusal must be present");
    assert_eq!(refusal.code, "FQUARRY-REF-533");
    assert_eq!(env.warnings.len(), 1);
    assert_eq!(env.warnings[0].code, "FQUARRY-REF-533");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "tour"])
    );
}

#[test]
fn fquarry_binary_emits_single_strict_envelope_and_exact_exit_codes() {
    let bin = env!("CARGO_BIN_EXE_fquarry");

    // 1. Unknown verb -> exit 2, FQUARRY-REF-492, robot-docs tour
    let unk = Command::new(bin)
        .args(["no-such-noun", "no-such-verb", "--json"])
        .output()
        .expect("spawn fquarry");
    assert_eq!(unk.status.code(), Some(2));
    assert!(!unk.stderr.is_empty(), "exit 2 must emit stderr diagnostic");
    let stdout = String::from_utf8(unk.stdout).expect("utf8 stdout");
    assert_eq!(stdout.lines().count(), 1, "exactly one envelope on stdout");
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        stdout.trim().as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict decode");
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "tour"])
    );

    // 2. Above-milestone M1 `action simulate` -> exit 2, FQUARRY-REF-492, robot-docs tour
    let sim = Command::new(bin)
        .args(["action", "simulate", "--json"])
        .output()
        .expect("spawn fquarry");
    assert_eq!(sim.status.code(), Some(2));
    let stdout = String::from_utf8(sim.stdout).expect("utf8 stdout");
    assert_eq!(stdout.lines().count(), 1);
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        stdout.trim().as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict decode");
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "tour"])
    );

    // 3. Unknown flag on registered entry point -> exit 2, FQUARRY-REF-492, robot-docs verb doctor
    let bad_flag = Command::new(bin)
        .args(["doctor", "--bogus"])
        .output()
        .expect("spawn fquarry");
    assert_eq!(bad_flag.status.code(), Some(2));
    let stdout = String::from_utf8(bad_flag.stdout).expect("utf8 stdout");
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        stdout.trim().as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict decode");
    assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "verb", "doctor"])
    );

    // 4. Registered entry point -> exit 0, valid FMT-ENV-1
    let ok = Command::new(bin)
        .args(["triage", "--json"])
        .output()
        .expect("spawn fquarry");
    assert_eq!(ok.status.code(), Some(0));
    assert!(ok.stderr.is_empty());
    let stdout = String::from_utf8(ok.stdout).expect("utf8 stdout");
    assert_eq!(stdout.lines().count(), 1);
    let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
        stdout.trim().as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict decode");
    assert_eq!(env.verb, "triage");
    assert_eq!(env.status, Status::Ok);
}

#[test]
fn closed_empty_allowed_values_rejects_every_value_with_exit_2_ref_492() {
    // Defense-in-depth for (1a): `Some(&[])` is closed-empty (rejects every value),
    // distinct from `None` (unconstrained).
    static CLOSED_EMPTY_TABLE: &[GeneratedVerb] = &[GeneratedVerb {
        id: "plant.evaluate-slate",
        path: &["plant", "evaluate-slate"],
        aliases: &[],
        binary: "fquarry",
        bare_default: false,
        milestone: "M0",
        owner: "WP-11/BD-025",
        proof: "GATE-PLANT-01",
        integration_available: true,
        kind: "query",
        visibility: "scoped",
        input_schema: "fquarry.plant.evaluate_slate.request.v1",
        output_schema: "fquarry.envelope.v1",
        units_basis: "dry_short_ton",
        world_mask: 15,
        action_class: None,
        summary: "Closed-empty allowed_values control.",
        allowed_exits: &[0, 2, 4, 8],
        refusal_codes: &["FQUARRY-REF-492"],
        next_actions: &["fquarry robot-docs tour"],
        safe_examples: &["fquarry plant evaluate-slate --json"],
        flags: &[GeneratedFlag {
            name: "--tier",
            takes_value: true,
            repeatable: false,
            single_valued_ref: false,
            required: false,
            allowed_values: Some(&[]),
        }],
        positionals: &[],
    }];

    for bad_val in ["t1", "anything", ""] {
        let err = parse_argv_against(
            CLOSED_EMPTY_TABLE,
            &strings(&["plant", "evaluate-slate", "--tier", bad_val]),
        )
        .expect_err("Some(&[]) must reject every option value");
        assert_eq!(err.kind, ParseFailureKind::InvalidOptionValue);

        let out = dispatch_argv_against(
            CLOSED_EMPTY_TABLE,
            &strings(&["plant", "evaluate-slate", "--tier", bad_val]),
        );
        assert_eq!(out.exit_code, ExitCode::Usage);
        assert_eq!(out.refusal_code, Some("FQUARRY-REF-492"));
        let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
            out.stdout_jcs.as_bytes(),
            DecodeBudget::standard(),
        )
        .expect("strict decode");
        assert_eq!(env.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    }
}

#[test]
fn flag_aliased_first_positional_does_not_steal_second_positional() {
    static PAIR_TABLE: &[GeneratedVerb] = &[GeneratedVerb {
        id: "demo.pair",
        path: &["demo", "pair"],
        aliases: &[],
        binary: "fquarry",
        bare_default: false,
        milestone: "M0",
        owner: "WP-01/BD-002",
        proof: "GATE-SCOPE-01",
        integration_available: true,
        kind: "query",
        visibility: "public",
        input_schema: "fquarry.demo.pair.request.v1",
        output_schema: "fquarry.envelope.v1",
        units_basis: "none",
        world_mask: 15,
        action_class: None,
        summary: "Two-positional binding regression.",
        allowed_exits: &[0, 2, 4, 8],
        refusal_codes: &["FQUARRY-REF-492"],
        next_actions: &["fquarry robot-docs tour"],
        safe_examples: &["fquarry demo pair --id A B"],
        flags: &[GeneratedFlag {
            name: "--id",
            takes_value: true,
            repeatable: false,
            single_valued_ref: true,
            required: false,
            allowed_values: None,
        }],
        positionals: &[
            GeneratedPositional {
                name: "id",
                required: true,
                variadic: false,
                single_valued_ref: true,
                ref_flag_aliases: &["--id"],
            },
            GeneratedPositional {
                name: "target",
                required: true,
                variadic: false,
                single_valued_ref: false,
                ref_flag_aliases: &[],
            },
        ],
    }];

    // `--id A B` must bind `id = ["A"]` and `target = ["B"]` without stealing `B`.
    let parsed = parse_argv_against(PAIR_TABLE, &strings(&["demo", "pair", "--id", "A", "B"]))
        .expect("flag-aliased first positional must leave second positional intact");
    assert_eq!(
        parsed.positionals.get("id").map(Vec::as_slice),
        Some(&["A".to_string()][..])
    );
    assert_eq!(
        parsed.positionals.get("target").map(Vec::as_slice),
        Some(&["B".to_string()][..])
    );

    // Pure positional order `A B` continues to bind left-to-right.
    let pure = parse_argv_against(PAIR_TABLE, &strings(&["demo", "pair", "A", "B"]))
        .expect("pure positional order must parse");
    assert_eq!(
        pure.positionals.get("id").map(Vec::as_slice),
        Some(&["A".to_string()][..])
    );
    assert_eq!(
        pure.positionals.get("target").map(Vec::as_slice),
        Some(&["B".to_string()][..])
    );

    // Surplus raw positionals alongside `--id A` (`--id A X Y`) still trigger RepeatedSingleValuedRef.
    let dup = parse_argv_against(
        PAIR_TABLE,
        &strings(&["demo", "pair", "--id", "A", "X", "Y"]),
    )
    .expect_err("surplus positional with --id alias must fail as RepeatedSingleValuedRef");
    assert_eq!(dup.kind, ParseFailureKind::RepeatedSingleValuedRef);

    // Missing required `target` (`--id A`) fails cleanly as MissingRequiredPositional.
    let missing = parse_argv_against(PAIR_TABLE, &strings(&["demo", "pair", "--id", "A"]))
        .expect_err("missing second required positional must fail");
    assert_eq!(missing.kind, ParseFailureKind::MissingRequiredPositional);
}

#[test]
fn unbounded_argv_and_newline_injection_never_panic_and_keep_stderr_single_line() {
    let huge = "a".repeat(1_100_000);

    // 1. Over-1MiB unknown verb must return exit 2 / REF-492, never panic (exit 101).
    let out_unk = dispatch_argv(std::slice::from_ref(&huge));
    assert_eq!(out_unk.exit_code, ExitCode::Usage);
    assert_eq!(out_unk.refusal_code, Some("FQUARRY-REF-492"));
    assert_all_no_claim_flags_false(&out_unk.stdout_jcs);
    let (env_unk, _) = decode_envelope_strict::<MinimalRoutePayload>(
        out_unk.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict FMT-ENV-1 decode on 1.1 MiB unknown verb");
    assert_eq!(env_unk.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env_unk.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "tour"])
    );
    let stderr_unk = out_unk.stderr_line.expect("stderr diagnostic present");
    assert!(!stderr_unk.contains('\n') && !stderr_unk.contains('\r'));
    assert!(stderr_unk.len() <= 1024);

    // 2. Over-1MiB argument on a valid verb (`robot-docs verb <1.1MiB>`) must gracefully degrade to
    //    exit 2 / REF-492 (`input_budget_exceeded`), never panic inside to_canonical_jcs_bytes.
    let out_valid = dispatch_argv(&["robot-docs".to_string(), "verb".to_string(), huge]);
    assert_eq!(out_valid.exit_code, ExitCode::Usage);
    assert_eq!(out_valid.refusal_code, Some("FQUARRY-REF-492"));
    assert_all_no_claim_flags_false(&out_valid.stdout_jcs);
    let (env_valid, _) = decode_envelope_strict::<MinimalRoutePayload>(
        out_valid.stdout_jcs.as_bytes(),
        DecodeBudget::standard(),
    )
    .expect("strict FMT-ENV-1 decode on 1.1 MiB positional");
    assert_eq!(env_valid.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
    assert_eq!(
        env_valid.next_actions[0].argv,
        strings(&["fquarry", "robot-docs", "verb", "robot-docs", "verb"])
    );
    let stderr_valid = out_valid.stderr_line.expect("stderr diagnostic present");
    assert!(!stderr_valid.contains('\n') && !stderr_valid.contains('\r'));

    // 3. Newlines / carriage returns in unknown verbs, flags, worlds, or extra args never break
    //    single-line stderr.
    for injected_argv in [
        vec!["bad\ninjected".to_string()],
        vec!["doctor".to_string(), "--bad\r\nflag".to_string()],
        vec![
            "--world".to_string(),
            "bad\nworld".to_string(),
            "doctor".to_string(),
        ],
        vec!["doctor".to_string(), "extra\ninjected".to_string()],
    ] {
        let out = dispatch_argv(&injected_argv);
        assert_eq!(out.exit_code, ExitCode::Usage);
        assert_eq!(out.refusal_code, Some("FQUARRY-REF-492"));
        let stderr = out.stderr_line.expect("stderr diagnostic present");
        assert!(
            !stderr.contains('\n') && !stderr.contains('\r'),
            "stderr must remain strictly single-line for argv {injected_argv:?}, got: {stderr:?}"
        );
        let _ = decode_envelope_strict::<MinimalRoutePayload>(
            out.stdout_jcs.as_bytes(),
            DecodeBudget::standard(),
        )
        .expect("strict FMT-ENV-1 decode");
    }
}

/// Static pool of 80 distinct command paths (1-token, 2-token, and 3-token paths including
/// overlapping prefixes such as `alpha` / `alpha show` / `alpha show detail`) used by the
/// real `fquarry-cli` parser/dispatcher property test over random 1..=64-row registries.
const PROP_PATH_POOL: &[(&str, &[&str])] = &[
    ("p00", &["alpha"]),
    ("p01", &["alpha", "show"]),
    ("p02", &["alpha", "list"]),
    ("p03", &["alpha", "show", "detail"]),
    ("p04", &["beta"]),
    ("p05", &["beta", "check"]),
    ("p06", &["beta", "verify"]),
    ("p07", &["beta", "check", "strict"]),
    ("p08", &["gamma", "run"]),
    ("p09", &["gamma", "plan"]),
    ("p10", &["gamma", "audit"]),
    ("p11", &["gamma", "run", "dry"]),
    ("p12", &["delta", "read"]),
    ("p13", &["delta", "trace"]),
    ("p14", &["delta", "explain"]),
    ("p15", &["delta", "absence"]),
    ("p16", &["epsilon", "cut"]),
    ("p17", &["epsilon", "replay"]),
    ("p18", &["epsilon", "score"]),
    ("p19", &["epsilon", "due"]),
    ("p20", &["zeta", "lanes"]),
    ("p21", &["zeta", "register"]),
    ("p22", &["zeta", "resolve"]),
    ("p23", &["zeta", "catalog"]),
    ("p24", &["eta", "export"]),
    ("p25", &["eta", "notice"]),
    ("p26", &["eta", "quarantine"]),
    ("p27", &["eta", "build"]),
    ("p28", &["theta", "intake"]),
    ("p29", &["theta", "status"]),
    ("p30", &["theta", "fetch"]),
    ("p31", &["theta", "brief"]),
    ("p32", &["iota", "slate"]),
    ("p33", &["iota", "route"]),
    ("p34", &["iota", "fleet"]),
    ("p35", &["iota", "site"]),
    ("p36", &["kappa", "blast"]),
    ("p37", &["kappa", "haul"]),
    ("p38", &["kappa", "stockpile"]),
    ("p39", &["kappa", "plant"]),
    ("p40", &["lambda", "market"]),
    ("p41", &["lambda", "quote"]),
    ("p42", &["lambda", "season"]),
    ("p43", &["lambda", "policy"]),
    ("p44", &["mu", "ledger"]),
    ("p45", &["mu", "bundle"]),
    ("p46", &["mu", "seal"]),
    ("p47", &["mu", "witness"]),
    ("p48", &["nu", "claim"]),
    ("p49", &["nu", "unit"]),
    ("p50", &["nu", "time"]),
    ("p51", &["nu", "dialect"]),
    ("p52", &["xi", "rider"]),
    ("p53", &["xi", "scope"]),
    ("p54", &["xi", "doctor"]),
    ("p55", &["xi", "next"]),
    ("p56", &["omicron", "tour"]),
    ("p57", &["omicron", "verb"]),
    ("p58", &["omicron", "refusal"]),
    ("p59", &["omicron", "schemas"]),
    ("p60", &["pi", "triage"]),
    ("p61", &["pi", "capabilities"]),
    ("p62", &["pi", "cockpit"]),
    ("p63", &["pi", "simulate"]),
    // Alias-only / candidate unregistered slots (64..80)
    ("a64", &["rho", "quick"]),
    ("a65", &["rho", "why"]),
    ("a66", &["sigma", "peek"]),
    ("a67", &["sigma", "dump"]),
    ("a68", &["tau", "ping"]),
    ("a69", &["tau", "probe"]),
    ("a70", &["upsilon", "inspect"]),
    ("a71", &["upsilon", "diff"]),
    ("a72", &["phi", "scan"]),
    ("a73", &["phi", "stat"]),
    ("a74", &["chi", "sync"]),
    ("a75", &["chi", "tail"]),
    ("a76", &["psi", "map"]),
    ("a77", &["psi", "fold"]),
    ("a78", &["omega", "end"]),
    ("a79", &["omega", "tail"]),
];

const PROP_ALIAS_SLICES: &[&[&[&str]]] = &[
    &[&["rho", "quick"]],
    &[&["rho", "why"]],
    &[&["sigma", "peek"]],
    &[&["sigma", "dump"]],
    &[&["tau", "ping"]],
    &[&["tau", "probe"]],
    &[&["upsilon", "inspect"]],
    &[&["upsilon", "diff"]],
    &[&["phi", "scan"]],
    &[&["phi", "stat"]],
    &[&["chi", "sync"]],
    &[&["chi", "tail"]],
    &[&["psi", "map"]],
    &[&["psi", "fold"]],
    &[&["omega", "end"]],
    &[&["omega", "tail"]],
];

const MILESTONE_LABELS: &[&str] = &["M0", "M1", "M2", "M3", "M4"];

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    #[test]
    fn random_registries_unregistered_and_above_milestone_paths_exit_2_ref_492(
        active_ms in 0u8..=4u8,
        row_count in 1usize..=64usize,
        row_specs in prop::collection::vec((0u8..=4u8, 1u8..=15u8, any::<bool>(), any::<bool>()), 64..=64),
        extra_unreg in prop::collection::vec("[a-z][a-z0-9-]{0,10}", 1..=6),
    ) {
        let mut active_table: Vec<GeneratedVerb> = Vec::new();
        let mut omitted_paths: Vec<Vec<String>> = Vec::new();
        let mut active_path_set: BTreeSet<Vec<String>> = BTreeSet::new();
        let mut alias_cursor = 0usize;

        for (idx, (row_ms, world_mask, admitted_in_scope, want_alias)) in
            row_specs.into_iter().take(row_count).enumerate()
        {
            let (id, path) = PROP_PATH_POOL[idx];
            let aliases: &'static [&'static [&'static str]] = if want_alias && alias_cursor < PROP_ALIAS_SLICES.len() {
                let s = PROP_ALIAS_SLICES[alias_cursor];
                alias_cursor += 1;
                s
            } else {
                &[]
            };

            let is_active = row_ms <= active_ms && admitted_in_scope;
            if is_active {
                active_path_set.insert(path.iter().map(|s| (*s).to_string()).collect());
                for a in aliases {
                    active_path_set.insert(a.iter().map(|s| (*s).to_string()).collect());
                }
                active_table.push(GeneratedVerb {
                    id,
                    path,
                    aliases,
                    binary: "fquarry",
                    bare_default: false,
                    milestone: MILESTONE_LABELS[row_ms as usize],
                    owner: "WP-01/BD-002",
                    proof: "GATE-SCOPE-01",
                    integration_available: true,
                    kind: "query",
                    visibility: "public",
                    input_schema: "fquarry.prop.request.v1",
                    output_schema: "fquarry.envelope.v1",
                    units_basis: "none",
                    world_mask,
                    action_class: None,
                    summary: "Property-test generated verb.",
                    allowed_exits: &[0, 2, 4, 8],
                    refusal_codes: &["FQUARRY-REF-492"],
                    next_actions: &["fquarry robot-docs tour"],
                    safe_examples: &["fquarry robot-docs tour"],
                    flags: &[],
                    positionals: &[],
                });
            } else {
                omitted_paths.push(path.iter().map(|s| (*s).to_string()).collect());
                for a in aliases {
                    omitted_paths.push(a.iter().map(|s| (*s).to_string()).collect());
                }
            }
        }

        // Build candidate unregistered paths from:
        // (a) every omitted above-milestone / unadmitted verb path & alias,
        // (b) pool slots beyond `row_count` (including overlapping prefix siblings),
        // (c) swapped token pairs and arbitrary proptest-generated non-pool paths.
        let mut candidate_unregistered: Vec<Vec<String>> = omitted_paths;
        for &(_, pool_path) in &PROP_PATH_POOL[row_count.min(PROP_PATH_POOL.len())..] {
            let p: Vec<String> = pool_path.iter().map(|s| (*s).to_string()).collect();
            if !active_path_set.contains(&p) {
                candidate_unregistered.push(p);
            }
        }
        if extra_unreg.len() >= 2 {
            let pair = vec![extra_unreg[0].clone(), extra_unreg[1].clone()];
            if !active_path_set.contains(&pair) {
                candidate_unregistered.push(pair);
            }
        }
        let single = vec![extra_unreg[0].clone()];
        if !active_path_set.contains(&single) {
            candidate_unregistered.push(single);
        }

        // 1. Every unregistered or above-milestone path MUST fail lookup and exit 2 with FQUARRY-REF-492
        //    under the REAL `fquarry_cli` parser & dispatcher!
        for path in candidate_unregistered.iter().take(24) {
            let path_refs: Vec<&str> = path.iter().map(String::as_str).collect();
            prop_assert!(
                lookup_verb_in_table(&active_table, &path_refs).is_none(),
                "unregistered/omitted path {:?} resolved in lookup_verb_in_table",
                path
            );

            let has_active_prefix = active_table.iter().any(|v| {
                (v.path.len() < path_refs.len() && v.path == &path_refs[..v.path.len()])
                    || v.aliases
                        .iter()
                        .any(|a| a.len() < path_refs.len() && *a == &path_refs[..a.len()])
            });

            let err = parse_argv_against(&active_table, path)
                .expect_err("unregistered/omitted path must fail parse_argv_against");
            if !has_active_prefix {
                prop_assert_eq!(err.kind, ParseFailureKind::UnknownVerb);
            } else {
                prop_assert_eq!(err.kind, ParseFailureKind::UnexpectedArgument);
            }

            let out = dispatch_argv_against(&active_table, path);
            prop_assert_eq!(out.exit_code, ExitCode::Usage);
            prop_assert_eq!(out.refusal_code, Some("FQUARRY-REF-492"));
            let stderr = out.stderr_line.as_deref().unwrap_or("");
            prop_assert!(!stderr.is_empty() && !stderr.contains('\n') && !stderr.contains('\r'));

            let (env, _) = decode_envelope_strict::<MinimalRoutePayload>(
                out.stdout_jcs.as_bytes(),
                DecodeBudget::standard(),
            )
            .expect("strict FMT-ENV-1 decode");
            prop_assert_eq!(env.status, Status::UsageRefused);
            prop_assert_eq!(env.exit, ExitCode::Usage);
            prop_assert_eq!(env.flags, NoClaimFlags::FALSE);
            prop_assert_eq!(env.refusal.as_ref().unwrap().code.as_str(), "FQUARRY-REF-492");
            if !has_active_prefix {
                prop_assert_eq!(
                    env.next_actions[0].argv.clone(),
                    strings(&["fquarry", "robot-docs", "tour"])
                );
            }
        }

        // 2. Spot-check admitted active verbs (both primary and alias) resolve and exit 0.
        for verb in active_table.iter().take(8) {
            let argv: Vec<String> = verb.path.iter().map(|s| (*s).to_string()).collect();
            let out = dispatch_argv_against(&active_table, &argv);
            prop_assert_eq!(out.exit_code, ExitCode::Ok);
            prop_assert_eq!(out.refusal_code, None);
            for alias in verb.aliases {
                let alias_argv: Vec<String> = alias.iter().map(|s| (*s).to_string()).collect();
                let alias_out = dispatch_argv_against(&active_table, &alias_argv);
                prop_assert_eq!(alias_out.exit_code, ExitCode::Ok);
            }
        }
    }
}
