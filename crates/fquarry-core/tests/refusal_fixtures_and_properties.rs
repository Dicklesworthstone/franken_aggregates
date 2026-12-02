//! Per-code refusal fixtures (all 143 App. I.3 codes), INV-SURF-11 milestone-gated
//! remedies, INV-SURF-12 lower-privilege opaque absence, wire exit-parity negative
//! controls, typed remedy argument validation, `fquarry-wire` 491 constant binding,
//! and property tests (`fquarry-core::refusal`, WP-02 / BD-007).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use fquarry_core::refusal::{
    ActiveScope, MAX_EVIDENCE_REFS, MAX_HINT_BYTES, MAX_WHY_BYTES, OPAQUE_ABSENCE_REASON,
    OPAQUE_ABSENCE_WHY, ProjectionError, REFUSAL_CODE_COUNT, REFUSAL_REGISTRY_CANONICAL_DIGEST,
    REFUSAL_REGISTRY_SCHEMA_VERSION, RefusalCode, RefusalProjectionInput, RefusalRegistryFile,
    RemedyArgSpec, RemedyArgType, ScopeMilestone, ScopedEvidenceRef, ScopedHint, StructuredReason,
    TypedRemedyArg, VisibilityLevel, VisibilityScope, build_refusal_envelope,
    decode_and_verify_refusal_envelope, load_refusals_registry_str, project_refusal,
    project_remedy_template,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::{
    EvidenceCutView, ExitCode, LicenceTierWire, NextAction, RetryClass, ScopeKind, Status,
    decode_envelope_strict,
};
use fquarry_wire::exact::{BoundedCounter, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{
    FQUARRY_REF_491, FQUARRY_REF_491_EXIT, FQUARRY_REF_491_NEXT_ACTION, WireDigest, WireErrorKind,
    WorldRef,
};
use proptest::prelude::*;

fn repo_root() -> PathBuf {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("crates/fquarry-core sits two levels under repo root")
        .to_path_buf()
}

fn live_m0_scope() -> ActiveScope {
    let raw = fs::read_to_string(repo_root().join("registries/scope.toml"))
        .expect("read live registries/scope.toml");
    ActiveScope::from_scope_toml_str(&raw).expect("parse live registries/scope.toml")
}

fn full_m4_scope_binding_all_refusal_routes() -> ActiveScope {
    let mut verbs: BTreeSet<String> = live_m0_scope().bound_verbs().clone();
    for spec in RefusalCode::SPECS {
        verbs.insert(spec.remedy_route.to_owned());
    }
    ActiveScope::new(
        ScopeMilestone::M4,
        "2026.12.02-m4-all-routes-fixture",
        verbs,
    )
    .expect("construct full-M4 fixture scope")
}

fn sample_as_of() -> EvidenceCutView {
    EvidenceCutView {
        cut_id: Some("cut:m0-bd007-fixture".to_owned()),
        committed_head: Some(
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef".to_owned(),
        ),
        valid_at: Some(
            PosixNanos::parse_canonical("1796160000000000000").expect("valid posix nanos"),
        ),
        known_at: Some(
            PosixNanos::parse_canonical("1796160000000000000").expect("valid posix nanos"),
        ),
        freshness_lag_ms: Some(BoundedCounter::new(0).expect("valid lag")),
        completeness: "complete".to_owned(),
    }
}

fn sample_build_digest() -> WireDigest {
    WireDigest::parse_hex("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        .expect("valid build digest")
}

fn sample_typed_arg_for(spec: &RemedyArgSpec, ordinal: usize) -> TypedRemedyArg {
    let raw = match spec.arg_type {
        RemedyArgType::Identifier => format!("id-{}-{ordinal}", spec.key.replace('_', "-")),
        RemedyArgType::Digest => {
            let nibble = char::from_digit((ordinal % 16) as u32, 16).unwrap_or('a');
            std::iter::repeat_n(nibble, 64).collect()
        }
        RemedyArgType::Path => format!("fixtures/refusal_{ordinal}.json"),
        RemedyArgType::Timestamp => "2026-12-02T05:00:00Z".to_owned(),
        RemedyArgType::Date => "2026-12-02".to_owned(),
        RemedyArgType::Window => "2026-12-01..2026-12-02".to_owned(),
        RemedyArgType::Period => "2026-Q4".to_owned(),
        RemedyArgType::Token => format!("tok_{ordinal}"),
        RemedyArgType::ExactNumber => format!("{}", 100 + ordinal),
        RemedyArgType::VerbName => "robot-docs.refusal".to_owned(),
        RemedyArgType::LotQtyList => format!("lot_{ordinal}:25,lot_b:50/2"),
    };
    TypedRemedyArg::parse_for_type(spec.arg_type, &raw)
        .expect("sample typed arg is lexically valid")
}

fn build_args_for_code(code: RefusalCode) -> BTreeMap<String, TypedRemedyArg> {
    let mut map = BTreeMap::new();
    for (idx, arg_spec) in code.remedy_args().iter().enumerate() {
        let val = sample_typed_arg_for(arg_spec, idx + 1);
        let prev = map.insert(arg_spec.key.to_owned(), val);
        assert!(
            prev.is_none(),
            "{code}: duplicate remedy_arg key `{}`",
            arg_spec.key
        );
    }
    map
}

#[test]
fn generated_registry_digest_matches_live_refusals_toml_loader_cut() {
    let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
        .expect("read live registries/refusals.toml");
    let loaded = load_refusals_registry_str(&raw).expect("load live registries/refusals.toml");

    assert_eq!(loaded.data.refusals.len(), REFUSAL_CODE_COUNT);
    assert_eq!(REFUSAL_CODE_COUNT, 143);
    assert_eq!(loaded.cut.schema_version, REFUSAL_REGISTRY_SCHEMA_VERSION);
    assert_eq!(
        loaded.cut.content_digest.as_str(),
        REFUSAL_REGISTRY_CANONICAL_DIGEST,
        "generated REFUSAL_REGISTRY_CANONICAL_DIGEST must match RegistryCutRef.content_digest byte-for-byte"
    );

    // Every RefusalCode round-trips through from_u16, from_code_str, Display, and serde JSON.
    for (row, code) in loaded.data.refusals.iter().zip(RefusalCode::ALL.iter()) {
        assert_eq!(row.code, code.as_str());
        assert_eq!(RefusalCode::from_code_str(&row.code), Some(*code));
        assert_eq!(RefusalCode::from_u16(code.as_u16()), Some(*code));
        assert_eq!(code.to_string(), row.code);
        assert_eq!(code.exit().as_u8(), row.exit);
        assert_eq!(code.kind(), row.kind);
        assert_eq!(code.retry(), row.retry);
        assert_eq!(code.remedy(), row.remedy);
        assert_eq!(code.remedy_route(), row.remedy_route);
        assert_eq!(code.remedy_scope(), row.remedy_scope);
        assert_eq!(code.remedy_min_milestone(), row.remedy_min_milestone);
        assert_eq!(code.docs(), row.docs);

        let json = serde_json::to_string(code).expect("serialize RefusalCode");
        assert_eq!(json, format!("\"{}\"", row.code));
        let decoded: RefusalCode = serde_json::from_str(&json).expect("deserialize RefusalCode");
        assert_eq!(decoded, *code);
    }

    assert_eq!(RefusalCode::from_code_str("FQUARRY-REF-000"), None);
    assert_eq!(RefusalCode::from_code_str("FQUARRY-REF-999"), None);
    assert_eq!(RefusalCode::from_u16(999), None);
    assert!(serde_json::from_str::<RefusalCode>("\"FQUARRY-REF-999\"").is_err());
}

#[test]
fn all_143_registered_codes_have_valid_envelope_fixtures_and_wire_decode() {
    let m0_scope = live_m0_scope();
    let m4_scope = full_m4_scope_binding_all_refusal_routes();
    let owner_caller = VisibilityScope::owner();
    let budget = DecodeBudget::standard();

    assert_eq!(RefusalCode::ALL.len(), 143);

    for code in RefusalCode::ALL {
        let spec = code.spec();
        let expected_docs = format!("fquarry robot-docs refusal {}", spec.code_str);
        assert_eq!(spec.docs, expected_docs);
        assert!(spec.status.matches_exit(spec.exit));

        let reason =
            StructuredReason::new("fixture_refusal_predicate", VisibilityLevel::Public, None)
                .expect("valid predicate")
                .with_subject(format!("subj:{}", spec.numeric))
                .expect("valid subject")
                .with_field("code_num", spec.numeric.to_string())
                .expect("valid field");

        let evidence = vec![
            ScopedEvidenceRef::new(
                format!("ev:public:{}", spec.numeric),
                VisibilityLevel::Public,
                None,
            )
            .expect("valid public evidence"),
            ScopedEvidenceRef::new(
                format!("ev:owner:{}", spec.numeric),
                VisibilityLevel::Owner,
                None,
            )
            .expect("valid owner evidence"),
        ];
        let hint = ScopedHint::new(
            format!("Inspect refusal fixture {}", spec.code_str),
            VisibilityLevel::Public,
            None,
        )
        .expect("valid hint");

        let input = RefusalProjectionInput::new(code, reason)
            .with_evidence(evidence)
            .with_hint(hint);

        // 1. Project under full M4 scope (every home-section route bound + all typed holes filled).
        let mut input_m4 = input.clone();
        input_m4.remedy_args = build_args_for_code(code);
        let projected_m4 = project_refusal(&input_m4, &m4_scope, &owner_caller)
            .unwrap_or_else(|e| panic!("{code}: M4 projection failed: {e}"));

        assert!(!projected_m4.opaque_absence);
        assert!(!projected_m4.remedy_fell_back_to_docs);
        assert_eq!(projected_m4.exit, spec.exit);
        assert_eq!(projected_m4.status, spec.status);
        assert_eq!(projected_m4.next_actions.len(), 1);
        assert_eq!(projected_m4.next_actions[0].argv[0], "fquarry");
        assert_eq!(projected_m4.next_actions[0].requires, spec.remedy_scope);
        for tok in &projected_m4.next_actions[0].argv {
            assert!(
                !tok.contains('<')
                    && !tok.contains('>')
                    && !tok.contains('{')
                    && !tok.contains('}'),
                "{code}: unfilled placeholder `{tok}` in M4 argv {:?}",
                projected_m4.next_actions[0].argv
            );
        }

        let env_m4 = build_refusal_envelope(
            "robot-docs.refusal",
            WorldRef::Replay,
            sample_as_of(),
            sample_build_digest(),
            LicenceTierWire::T1PublicDomain,
            true,
            &projected_m4,
        )
        .unwrap_or_else(|e| panic!("{code}: build M4 envelope failed: {e}"));

        let jcs_bytes = env_m4
            .to_canonical_jcs_bytes(budget)
            .unwrap_or_else(|e| panic!("{code}: JCS encode failed: {e}"));

        // Decode with both the reference wire decoder AND registry-verified decoder.
        let (wire_decoded, wire_jcs) =
            decode_envelope_strict::<serde_json::Value>(&jcs_bytes, budget)
                .unwrap_or_else(|e| panic!("{code}: reference wire decode failed: {e}"));
        let (verified_decoded, _) =
            decode_and_verify_refusal_envelope::<serde_json::Value>(&jcs_bytes, budget)
                .unwrap_or_else(|e| panic!("{code}: verified wire decode failed: {e}"));
        assert_eq!(wire_decoded, verified_decoded);
        assert_eq!(wire_jcs, jcs_bytes);

        // Verify all 9 RefusalView fields, exit/status agreement, and false-only NoClaimFlags.
        assert_eq!(wire_decoded.exit, spec.exit);
        assert_eq!(wire_decoded.status, spec.status);
        assert!(wire_decoded.status.matches_exit(wire_decoded.exit));
        assert_eq!(wire_decoded.flags, NoClaimFlags::FALSE);
        let rv = wire_decoded
            .refusal
            .as_ref()
            .expect("refusal envelope must carry RefusalView");
        assert_eq!(rv.code, spec.code_str);
        assert_eq!(rv.kind, spec.kind);
        assert!(!rv.why.is_empty() && rv.why.len() <= MAX_WHY_BYTES);
        assert_eq!(rv.evidence.len(), 2);
        assert_eq!(rv.scope, "owner");
        assert_eq!(rv.reason, "fixture_refusal_predicate");
        assert_eq!(rv.retry, spec.retry);
        assert!(rv.hint.is_some());
        assert_eq!(rv.docs, expected_docs);

        // 2. Also project under live M0 scope.toml and verify wire decode succeeds for all 143 codes!
        let mut input_m0 = input;
        if m0_scope.is_route_available(spec.remedy_route, spec.remedy_min_milestone) {
            input_m0.remedy_args = build_args_for_code(code);
        }
        let projected_m0 = project_refusal(&input_m0, &m0_scope, &owner_caller)
            .unwrap_or_else(|e| panic!("{code}: M0 projection failed: {e}"));
        let env_m0 = build_refusal_envelope(
            "robot-docs.refusal",
            WorldRef::Replay,
            sample_as_of(),
            sample_build_digest(),
            LicenceTierWire::T1PublicDomain,
            true,
            &projected_m0,
        )
        .unwrap_or_else(|e| panic!("{code}: build M0 envelope failed: {e}"));
        let jcs_m0 = env_m0
            .to_canonical_jcs_bytes(budget)
            .unwrap_or_else(|e| panic!("{code}: M0 JCS encode failed: {e}"));
        let (decoded_m0, _) =
            decode_and_verify_refusal_envelope::<serde_json::Value>(&jcs_m0, budget)
                .unwrap_or_else(|e| panic!("{code}: M0 wire decode failed: {e}"));
        assert_eq!(decoded_m0.exit, spec.exit);
        assert_eq!(decoded_m0.flags, NoClaimFlags::FALSE);
    }
}

#[test]
fn exit_9_codes_carry_only_owning_read_side_status_remedies_inv_surf_3() {
    let exit_9_codes: Vec<RefusalCode> = RefusalCode::ALL
        .into_iter()
        .filter(|c| c.exit() == ExitCode::DurableOutcomeUnknown)
        .collect();
    assert_eq!(
        exit_9_codes,
        vec![
            RefusalCode::Ref310,
            RefusalCode::Ref508,
            RefusalCode::Ref606
        ]
    );

    let m0_scope = live_m0_scope();
    let m4_scope = full_m4_scope_binding_all_refusal_routes();
    let caller = VisibilityScope::scoped("run-1").expect("valid scoped caller");

    let cases: &[(RefusalCode, &str, &str, &[&str])] = &[
        (
            RefusalCode::Ref310,
            "occurrence_id",
            "occ-2026-0001",
            &[
                "fquarry",
                "action",
                "status",
                "--occurrence",
                "occ-2026-0001",
            ],
        ),
        (
            RefusalCode::Ref508,
            "slot_id",
            "slot-fa-0042",
            &[
                "fquarry",
                "acct",
                "reconcile",
                "--slot",
                "slot-fa-0042",
                "--json",
            ],
        ),
        (
            RefusalCode::Ref606,
            "request_id",
            "req-gym-0007",
            &[
                "fquarry",
                "gym",
                "confirm",
                "status",
                "--request",
                "req-gym-0007",
            ],
        ),
    ];

    for &(code, key, id_val, expected_argv) in cases {
        assert_eq!(code.retry(), RetryClass::ReconcileOriginalIdentity);
        assert_eq!(code.status(), Status::OutcomeUnknown);

        let reason = StructuredReason::new(
            "durable_outcome_unknown",
            VisibilityLevel::Scoped,
            Some("run-1".to_owned()),
        )
        .expect("valid reason");
        let input = RefusalProjectionInput::new(code, reason).with_remedy_arg(
            key,
            TypedRemedyArg::parse_for_type(RemedyArgType::Identifier, id_val).expect("valid id"),
        );

        let projected = project_refusal(&input, &m4_scope, &caller)
            .expect("exit-9 projection succeeds when route is bound");
        assert_eq!(projected.next_actions.len(), 1);
        let observed: Vec<&str> = projected.next_actions[0]
            .argv
            .iter()
            .map(String::as_str)
            .collect();
        assert_eq!(observed.as_slice(), expected_argv);
    }

    // At M0: 310 (`action.status`) is bound, while 508 (`acct.reconcile`) and 606 (`gym.confirm.status`) fall back to robot-docs.
    assert_eq!(
        project_remedy_template(RefusalCode::Ref310, &m0_scope, &caller),
        Some("fquarry action status --occurrence ID")
    );
    assert_eq!(
        project_remedy_template(RefusalCode::Ref508, &m0_scope, &caller),
        Some("fquarry robot-docs refusal FQUARRY-REF-508")
    );
    assert_eq!(
        project_remedy_template(RefusalCode::Ref606, &m0_scope, &caller),
        Some("fquarry robot-docs refusal FQUARRY-REF-606")
    );
}

#[test]
fn envelope_exit_mismatch_and_unregistered_code_rejected_with_ref_491_exit_8() {
    let m0_scope = live_m0_scope();
    let caller = VisibilityScope::owner();
    let budget = DecodeBudget::standard();

    // Build a valid FQUARRY-REF-232 (exit 8, VerificationFailed) envelope.
    let reason = StructuredReason::new("digest_mismatch", VisibilityLevel::Public, None).unwrap();
    let mut input = RefusalProjectionInput::new(RefusalCode::Ref232, reason);
    input.remedy_args = build_args_for_code(RefusalCode::Ref232);
    let projected = project_refusal(&input, &m0_scope, &caller).unwrap();
    let env = build_refusal_envelope(
        "ledger.verify",
        WorldRef::Replay,
        sample_as_of(),
        sample_build_digest(),
        LicenceTierWire::T1PublicDomain,
        true,
        &projected,
    )
    .unwrap();
    let valid_json = env.to_canonical_jcs_bytes(budget).unwrap();
    assert!(decode_and_verify_refusal_envelope::<serde_json::Value>(&valid_json, budget).is_ok());

    // Negative control 1: mutate exit 8 -> 6 and status VerificationFailed -> ConflictOrStale.
    // Bare wire G-ENV-1 accepts status=ConflictOrStale/exit=6, so ONLY registry cross-check catches it!
    let mut wrong_exit: serde_json::Value = serde_json::from_slice(&valid_json).unwrap();
    wrong_exit["exit"] = serde_json::json!(6);
    wrong_exit["status"] = serde_json::json!("ConflictOrStale");
    let wrong_exit_bytes = serde_json::to_vec(&wrong_exit).unwrap();
    assert!(
        decode_envelope_strict::<serde_json::Value>(&wrong_exit_bytes, budget).is_ok(),
        "planted fixture must pass bare status/exit check to prove registry exit check fires"
    );
    let err = decode_and_verify_refusal_envelope::<serde_json::Value>(&wrong_exit_bytes, budget)
        .expect_err("exit mismatch against registered RefusalCode must be refused");
    assert_eq!(err.code, FQUARRY_REF_491);
    assert_eq!(err.exit_code, FQUARRY_REF_491_EXIT);
    assert_eq!(err.kind, WireErrorKind::StatusExitMismatch);

    // Negative control 2: unregistered code FQUARRY-REF-999.
    let mut unregistered: serde_json::Value = serde_json::from_slice(&valid_json).unwrap();
    unregistered["refusal"]["code"] = serde_json::json!("FQUARRY-REF-999");
    let err_unreg = decode_and_verify_refusal_envelope::<serde_json::Value>(
        &serde_json::to_vec(&unregistered).unwrap(),
        budget,
    )
    .expect_err("unregistered refusal code must be refused with FQUARRY-REF-491");
    assert_eq!(err_unreg.code, FQUARRY_REF_491);
    assert_eq!(err_unreg.exit_code, 8);

    // Negative control 3: exit code 1 rejected by wire decoder with FQUARRY-REF-491 (exit 8).
    let mut exit_one: serde_json::Value = serde_json::from_slice(&valid_json).unwrap();
    exit_one["exit"] = serde_json::json!(1);
    let err_one = decode_and_verify_refusal_envelope::<serde_json::Value>(
        &serde_json::to_vec(&exit_one).unwrap(),
        budget,
    )
    .expect_err("exit 1 must be refused");
    assert_eq!(err_one.code, FQUARRY_REF_491);
    assert_eq!(err_one.exit_code, 8);

    // Negative control 4: tampered RefusalView.docs disagrees with registered docs.
    let mut bad_docs: serde_json::Value = serde_json::from_slice(&valid_json).unwrap();
    bad_docs["refusal"]["docs"] = serde_json::json!("fquarry robot-docs refusal FQUARRY-REF-101");
    let err_docs = decode_and_verify_refusal_envelope::<serde_json::Value>(
        &serde_json::to_vec(&bad_docs).unwrap(),
        budget,
    )
    .expect_err("tampered docs must fail registry verification");
    assert_eq!(err_docs.code, FQUARRY_REF_491);
    assert_eq!(err_docs.exit_code, 8);
}

#[test]
fn remedies_whose_route_is_unbound_fall_back_to_robot_docs_inv_surf_11() {
    let m0_scope = live_m0_scope();
    let caller = VisibilityScope::owner();

    // Known answers at M0 (BD-007 AC #15): 601, 605, 608, 701, 702, 704, 130, 206, 207
    // must each project to `fquarry robot-docs refusal <code>`.
    let m0_unbound_codes = [
        RefusalCode::Ref601,
        RefusalCode::Ref605,
        RefusalCode::Ref608,
        RefusalCode::Ref701,
        RefusalCode::Ref702,
        RefusalCode::Ref704,
        RefusalCode::Ref130,
        RefusalCode::Ref206,
        RefusalCode::Ref207,
    ];

    for code in m0_unbound_codes {
        let expected_cmd = format!("fquarry robot-docs refusal {}", code.as_str());
        assert_eq!(
            project_remedy_template(code, &m0_scope, &caller),
            Some(expected_cmd.as_str()),
            "{code} must fall back to robot-docs at M0"
        );

        let reason =
            StructuredReason::new("unbound_route_test", VisibilityLevel::Public, None).unwrap();
        let input = RefusalProjectionInput::new(code, reason);
        let projected = project_refusal(&input, &m0_scope, &caller).unwrap();
        assert!(projected.remedy_fell_back_to_docs);
        assert_eq!(projected.next_actions.len(), 1);
        assert_eq!(projected.next_actions[0].argv.join(" "), expected_cmd);
        assert_eq!(projected.next_actions[0].requires, ScopeKind::PublicRead);
        assert_next_action_route_is_bound(&projected.next_actions[0], &m0_scope)
            .expect("fallback route is bound at M0");
    }

    // With an M1 scope fixture binding `gym.policy.check`, 601 projects to
    // `fquarry gym policy check --artifact <ref> --task <id>`.
    let m1_scope = ActiveScope::new(
        ScopeMilestone::M1,
        "2026.12.02-m1-gym-fixture",
        ["robot-docs.refusal", "gym.policy.check"],
    )
    .expect("construct M1 fixture scope");
    assert_eq!(
        project_remedy_template(RefusalCode::Ref601, &m1_scope, &caller),
        Some("fquarry gym policy check --artifact <ref> --task <id>")
    );

    let reason_601 =
        StructuredReason::new("policy_artifact_invalid", VisibilityLevel::Scoped, None).unwrap();
    let input_601 = RefusalProjectionInput::new(RefusalCode::Ref601, reason_601)
        .with_remedy_arg(
            "artifact_ref",
            TypedRemedyArg::parse_for_type(RemedyArgType::Identifier, "pol-art-01").unwrap(),
        )
        .with_remedy_arg(
            "task_id",
            TypedRemedyArg::parse_for_type(RemedyArgType::Identifier, "season-dispatch-01")
                .unwrap(),
        );
    let projected_601 = project_refusal(&input_601, &m1_scope, &caller).unwrap();
    assert!(!projected_601.remedy_fell_back_to_docs);
    assert_eq!(
        projected_601.next_actions[0].argv,
        vec![
            "fquarry",
            "gym",
            "policy",
            "check",
            "--artifact",
            "pol-art-01",
            "--task",
            "season-dispatch-01",
        ]
    );

    // Negative control: a projection emitting an unbound route's template at M0 fails validation!
    let illegal_m0_action = NextAction {
        argv: vec![
            "fquarry".to_owned(),
            "gym".to_owned(),
            "policy".to_owned(),
            "check".to_owned(),
            "--artifact".to_owned(),
            "pol-art-01".to_owned(),
            "--task".to_owned(),
            "season-dispatch-01".to_owned(),
        ],
        requires: ScopeKind::ScopedRead,
    };
    assert!(
        assert_next_action_route_is_bound(&illegal_m0_action, &m0_scope).is_err(),
        "unbound route template emitted under M0 scope must fail the check"
    );
}

fn assert_next_action_route_is_bound(
    action: &NextAction,
    scope: &ActiveScope,
) -> Result<(), String> {
    if action.argv.first().map(String::as_str) != Some("fquarry") {
        return Err("argv must start with `fquarry`".to_owned());
    }
    let command_tokens: Vec<&str> = action.argv[1..]
        .iter()
        .take_while(|t| !t.starts_with('-'))
        .map(String::as_str)
        .collect();
    for len in (1..=command_tokens.len()).rev() {
        let candidate = command_tokens[..len].join(".");
        if scope.is_verb_bound(&candidate) {
            return Ok(());
        }
    }
    Err(format!(
        "command `{}` is not bound in active scope ({})",
        action.argv.join(" "),
        scope.milestone()
    ))
}

#[test]
fn lower_privilege_sees_opaque_absence_and_no_out_of_scope_template_inv_surf_12() {
    let m0_scope = live_m0_scope();
    let secret_subject = "tenant-secret-pit-99";
    let secret_field_val = "CONFIDENTIAL_MARGIN_42";
    let secret_ev = "ev:tenant-alpha:secret-receipt-777";
    let secret_hint = "Secret tenant hint about quarry alpha";
    let secret_occ = "occ-secret-999";

    let reason = StructuredReason::new(
        "tenant_compartment_violation",
        VisibilityLevel::Tenant,
        Some("tenant-alpha".to_owned()),
    )
    .unwrap()
    .with_subject(secret_subject)
    .unwrap()
    .with_field("detail_key", secret_field_val)
    .unwrap();

    let evidence = vec![
        ScopedEvidenceRef::new("ev:public:visible", VisibilityLevel::Public, None).unwrap(),
        ScopedEvidenceRef::new(
            secret_ev,
            VisibilityLevel::Tenant,
            Some("tenant-alpha".to_owned()),
        )
        .unwrap(),
    ];
    let hint = ScopedHint::new(
        secret_hint,
        VisibilityLevel::Tenant,
        Some("tenant-alpha".to_owned()),
    )
    .unwrap();

    // 1. Non-exit-9 refusal (Ref307) viewed by Public caller AND by another Tenant compartment (`tenant-beta`).
    let input_307 = RefusalProjectionInput::new(RefusalCode::Ref307, reason.clone())
        .with_evidence(evidence.clone())
        .with_hint(hint.clone());

    let public_caller = VisibilityScope::public();
    let other_tenant = VisibilityScope::tenant("tenant-beta").unwrap();
    for caller in [&public_caller, &other_tenant] {
        let projected = project_refusal(&input_307, &m0_scope, caller).unwrap();
        assert!(projected.opaque_absence);
        assert_eq!(projected.exit, RefusalCode::Ref307.exit());
        assert_eq!(projected.refusal.code, "FQUARRY-REF-307");
        assert_eq!(projected.refusal.reason, OPAQUE_ABSENCE_REASON);
        assert_eq!(projected.refusal.why, OPAQUE_ABSENCE_WHY);
        assert!(projected.refusal.evidence.is_empty());
        assert!(projected.refusal.hint.is_none());
        assert_eq!(projected.refusal.scope, caller.label);
        assert_eq!(
            projected.refusal.docs,
            "fquarry robot-docs refusal FQUARRY-REF-307"
        );

        let serialized = serde_json::to_string(&projected.refusal).unwrap();
        for secret in [
            secret_subject,
            secret_field_val,
            secret_ev,
            secret_hint,
            "tenant-alpha",
        ] {
            assert!(
                !serialized.contains(secret),
                "opaque absence leaked secret `{secret}` to `{}`: {serialized}",
                caller.label
            );
        }
    }

    // Authorized same-tenant caller sees the structured reason, evidence, and hint.
    let same_tenant = VisibilityScope::tenant("tenant-alpha").unwrap();
    let authorized = project_refusal(&input_307, &m0_scope, &same_tenant).unwrap();
    assert!(!authorized.opaque_absence);
    assert_eq!(authorized.refusal.reason, "tenant_compartment_violation");
    assert!(authorized.refusal.why.contains(secret_subject));
    assert_eq!(authorized.refusal.evidence.len(), 2);
    assert_eq!(authorized.refusal.hint.as_deref(), Some(secret_hint));

    // 2. Exit-9 refusal (Ref310) under lower-privilege opaque absence must NOT leak occurrence_id or template.
    let input_310 = RefusalProjectionInput::new(RefusalCode::Ref310, reason)
        .with_evidence(evidence)
        .with_hint(hint)
        .with_remedy_arg(
            "occurrence_id",
            TypedRemedyArg::parse_for_type(RemedyArgType::Identifier, secret_occ).unwrap(),
        );
    let opaque_310 = project_refusal(&input_310, &m0_scope, &public_caller).unwrap();
    assert!(opaque_310.opaque_absence);
    assert!(opaque_310.next_actions.is_empty());
    assert_eq!(opaque_310.exit, ExitCode::DurableOutcomeUnknown);

    // 3. Even when reason is Public, a bound route requiring ScopedRead (Ref101 -> claim.explain)
    // produces NO executable template for a Public caller (§34.4).
    let public_reason =
        StructuredReason::new("incompatible_measurand", VisibilityLevel::Public, None).unwrap();
    let input_101 = RefusalProjectionInput::new(RefusalCode::Ref101, public_reason)
        .with_remedy_arg(
            "claim_ref",
            TypedRemedyArg::parse_for_type(RemedyArgType::Identifier, "claim-1").unwrap(),
        );
    assert_eq!(
        project_remedy_template(RefusalCode::Ref101, &m0_scope, &public_caller),
        None
    );
    let projected_101 = project_refusal(&input_101, &m0_scope, &public_caller).unwrap();
    assert!(!projected_101.opaque_absence);
    assert!(
        projected_101.next_actions.is_empty(),
        "bound ScopedRead remedy must become no executable template for Public caller (§34.4)"
    );
}

#[test]
fn typed_remedy_arg_validation_blocks_free_text_and_fills_repeated_placeholders() {
    // Reject free text, shell metacharacters, flag injection, path traversal, and invalid formats.
    let bad_cases: &[(RemedyArgType, &str)] = &[
        (RemedyArgType::Identifier, "free text with spaces"),
        (RemedyArgType::Identifier, "id;rm-rf"),
        (RemedyArgType::Identifier, "$(whoami)"),
        (RemedyArgType::Identifier, "`id`"),
        (RemedyArgType::Identifier, "--flag-inject"),
        (RemedyArgType::Identifier, "id\nnewline"),
        (RemedyArgType::Identifier, "<placeholder>"),
        (RemedyArgType::Digest, "not-a-64-hex-digest"),
        (
            RemedyArgType::Digest,
            "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA",
        ),
        (RemedyArgType::Path, "../etc/passwd"),
        (RemedyArgType::Path, "foo/../../bar"),
        (RemedyArgType::Path, "--output"),
        (RemedyArgType::Timestamp, "not-a-timestamp"),
        (RemedyArgType::Timestamp, "2026-13-40T99:00:00Z"),
        (RemedyArgType::Date, "2026-13-01"),
        (RemedyArgType::Date, "2026-12-00"),
        (RemedyArgType::ExactNumber, "01"),
        (RemedyArgType::ExactNumber, "-0"),
        (RemedyArgType::ExactNumber, "1/0"),
        (RemedyArgType::ExactNumber, "12.34"),
        (RemedyArgType::VerbName, "Uppercase.Verb"),
        (RemedyArgType::LotQtyList, "lot1:10;evil"),
        (RemedyArgType::LotQtyList, "missing_colon"),
    ];
    for &(arg_type, raw) in bad_cases {
        assert!(
            TypedRemedyArg::parse_for_type(arg_type, raw).is_err(),
            "expected TypedRemedyArg::parse_for_type({arg_type:?}, {raw:?}) to fail"
        );
    }

    // Repeated placeholder tokens (`ID` twice in left-to-right order) bind distinct keys cleanly.
    // Ref117: `fquarry plant evaluate-slate --regime ID --feed-parcel ID --tier TIER`
    let m4_scope = full_m4_scope_binding_all_refusal_routes();
    let owner = VisibilityScope::owner();
    let reason =
        StructuredReason::new("mass_balance_failed", VisibilityLevel::Public, None).unwrap();
    let args_117 = RefusalProjectionInput::new(RefusalCode::Ref117, reason.clone())
        .with_remedy_arg(
            "regime_id",
            TypedRemedyArg::parse_for_type(RemedyArgType::Identifier, "regime-primary-01").unwrap(),
        )
        .with_remedy_arg(
            "feed_parcel_id",
            TypedRemedyArg::parse_for_type(RemedyArgType::Identifier, "parcel-blast-99").unwrap(),
        )
        .with_remedy_arg(
            "tier",
            TypedRemedyArg::parse_for_type(RemedyArgType::Token, "tier_2").unwrap(),
        );
    let projected_117 = project_refusal(&args_117, &m4_scope, &owner).unwrap();
    assert_eq!(
        projected_117.next_actions[0].argv,
        vec![
            "fquarry",
            "plant",
            "evaluate-slate",
            "--regime",
            "regime-primary-01",
            "--feed-parcel",
            "parcel-blast-99",
            "--tier",
            "tier_2",
        ]
    );

    // Missing required arg -> MissingRemedyArg.
    let missing = RefusalProjectionInput::new(RefusalCode::Ref117, reason.clone()).with_remedy_arg(
        "regime_id",
        TypedRemedyArg::parse_for_type(RemedyArgType::Identifier, "regime-primary-01").unwrap(),
    );
    assert!(matches!(
        project_refusal(&missing, &m4_scope, &owner),
        Err(ProjectionError::MissingRemedyArg {
            code: RefusalCode::Ref117,
            ..
        })
    ));

    // Wrong arg type -> RemedyArgTypeMismatch.
    let wrong_type = RefusalProjectionInput::new(RefusalCode::Ref117, reason.clone())
        .with_remedy_arg(
            "regime_id",
            TypedRemedyArg::parse_for_type(RemedyArgType::Date, "2026-12-02").unwrap(),
        )
        .with_remedy_arg(
            "feed_parcel_id",
            TypedRemedyArg::parse_for_type(RemedyArgType::Identifier, "parcel-blast-99").unwrap(),
        )
        .with_remedy_arg(
            "tier",
            TypedRemedyArg::parse_for_type(RemedyArgType::Token, "tier_2").unwrap(),
        );
    assert!(matches!(
        project_refusal(&wrong_type, &m4_scope, &owner),
        Err(ProjectionError::RemedyArgTypeMismatch {
            code: RefusalCode::Ref117,
            expected: RemedyArgType::Identifier,
            actual: RemedyArgType::Date,
            ..
        })
    ));

    // Unexpected extra arg -> UnexpectedRemedyArg.
    let extra = args_117.with_remedy_arg(
        "rogue_key",
        TypedRemedyArg::parse_for_type(RemedyArgType::Token, "evil").unwrap(),
    );
    assert!(matches!(
        project_refusal(&extra, &m4_scope, &owner),
        Err(ProjectionError::UnexpectedRemedyArg {
            code: RefusalCode::Ref117,
            ..
        })
    ));

    // Multi-byte UTF-8 truncation respects `MAX_WHY_BYTES` and `MAX_HINT_BYTES` without panicking.
    let long_utf8 = "§".repeat(200); // 400 bytes of 2-byte UTF-8 chars
    let hint_trunc = ScopedHint::new(&long_utf8, VisibilityLevel::Public, None).unwrap();
    assert!(hint_trunc.text.len() <= MAX_HINT_BYTES);
    let mut big_reason =
        StructuredReason::new("bounded_why_test", VisibilityLevel::Public, None).unwrap();
    for i in 0..8 {
        big_reason = big_reason
            .with_field(format!("field_{i}"), "§".repeat(60))
            .unwrap();
    }
    let rendered = big_reason.render_bounded_why(RefusalCode::Ref101.spec());
    assert!(rendered.len() <= MAX_WHY_BYTES);
}

fn assert_registered_constant(code_str: &str, expected_exit: u8) -> Result<(), String> {
    let code = RefusalCode::from_code_str(code_str)
        .ok_or_else(|| format!("unregistered refusal code `{code_str}`"))?;
    let actual_exit = code.exit().as_u8();
    if actual_exit != expected_exit {
        return Err(format!(
            "constant `{code_str}` declares exit {expected_exit}, but registry mandates exit {actual_exit}"
        ));
    }
    Ok(())
}

#[test]
fn fquarry_wire_491_constant_matches_registry_and_planted_wrong_exit_fails() {
    assert_registered_constant(FQUARRY_REF_491, FQUARRY_REF_491_EXIT)
        .expect("fquarry-wire FQUARRY_REF_491 constant must match registry");
    assert_eq!(FQUARRY_REF_491, RefusalCode::Ref491.as_str());
    assert_eq!(FQUARRY_REF_491_EXIT, 8);
    assert_eq!(FQUARRY_REF_491_EXIT, RefusalCode::Ref491.exit().as_u8());
    assert_eq!(FQUARRY_REF_491_NEXT_ACTION, RefusalCode::Ref491.remedy());

    // Negative control (BD-007 AC #14): planted constant 232 with wrong exit 6 MUST fail!
    let err = assert_registered_constant("FQUARRY-REF-232", 6)
        .expect_err("planted FQUARRY-REF-232 with exit 6 must fail binding check");
    assert!(err.contains("exit 6") && err.contains("exit 8"));
}

fn arb_visibility_level() -> impl Strategy<Value = VisibilityLevel> {
    prop_oneof![
        Just(VisibilityLevel::Public),
        Just(VisibilityLevel::Scoped),
        Just(VisibilityLevel::Tenant),
        Just(VisibilityLevel::Operator),
        Just(VisibilityLevel::Owner),
    ]
}

fn arb_compartment() -> impl Strategy<Value = Option<String>> {
    prop_oneof![
        Just(None),
        Just(Some("comp-a".to_owned())),
        Just(Some("comp-b".to_owned())),
    ]
}

proptest! {
    #[test]
    fn prop_all_143_codes_and_synthetic_visibility_scopes_never_leak_and_preserve_exit(
        code_idx in 0usize..REFUSAL_CODE_COUNT,
        caller_level in arb_visibility_level(),
        caller_comp in arb_compartment(),
        reason_level in arb_visibility_level(),
        reason_comp in arb_compartment(),
        ev_levels in proptest::collection::vec((arb_visibility_level(), arb_compartment()), 0..10),
        hint_level in arb_visibility_level(),
        hint_comp in arb_compartment(),
        use_full_m4 in any::<bool>(),
    ) {
        let code = RefusalCode::ALL[code_idx];
        let scope = if use_full_m4 {
            full_m4_scope_binding_all_refusal_routes()
        } else {
            live_m0_scope()
        };
        let caller_label = match &caller_comp {
            Some(c) => format!("{caller_level:?}:{c}").to_ascii_lowercase(),
            None => format!("{caller_level:?}").to_ascii_lowercase(),
        };
        let caller = VisibilityScope::new(caller_level, caller_comp, caller_label).unwrap();

        let reason_canary = "CANARY_REASON_SECRET_8491";
        let hint_canary = "CANARY_HINT_SECRET_7312";
        let reason = StructuredReason::new("prop_predicate", reason_level, reason_comp.clone())
            .unwrap()
            .with_subject(reason_canary)
            .unwrap();

        let mut evidence = Vec::new();
        let mut forbidden_ev_canaries = Vec::new();
        for (idx, (el, ec)) in ev_levels.into_iter().enumerate() {
            let token = format!("CANARY_EV_{idx}_SECRET");
            if !caller.can_view(el, ec.as_deref()) {
                forbidden_ev_canaries.push(token.clone());
            }
            evidence.push(ScopedEvidenceRef::new(token, el, ec).unwrap());
        }

        let hint = ScopedHint::new(hint_canary, hint_level, hint_comp.clone()).unwrap();
        let mut input = RefusalProjectionInput::new(code, reason)
            .with_evidence(evidence)
            .with_hint(hint);
        if scope.is_route_available(code.remedy_route(), code.remedy_min_milestone())
            && caller.satisfies_scope_kind(code.remedy_scope())
        {
            input.remedy_args = build_args_for_code(code);
        }

        let projected = project_refusal(&input, &scope, &caller).expect("projection succeeds");

        // Invariant 1: exit, status, code, kind, retry, and docs ALWAYS equal the registry row.
        prop_assert_eq!(projected.exit, code.exit());
        prop_assert_eq!(projected.status, code.status());
        prop_assert_eq!(projected.refusal.code.as_str(), code.as_str());
        prop_assert_eq!(projected.refusal.kind, code.kind());
        prop_assert_eq!(projected.refusal.retry, code.retry());
        prop_assert_eq!(projected.refusal.docs.as_str(), code.docs());
        prop_assert!(projected.refusal.why.len() <= MAX_WHY_BYTES);
        prop_assert!(projected.refusal.evidence.len() <= MAX_EVIDENCE_REFS);
        if let Some(ref h) = projected.refusal.hint {
            prop_assert!(h.len() <= MAX_HINT_BYTES);
        }

        // Invariant 2: NO evidence, reason, or hint above caller visibility is ever disclosed!
        let serialized_refusal = serde_json::to_string(&projected.refusal).unwrap();
        let serialized_actions = serde_json::to_string(&projected.next_actions).unwrap();
        let combined = format!("{serialized_refusal}\n{serialized_actions}");

        if !caller.can_view(reason_level, reason_comp.as_deref()) {
            prop_assert!(projected.opaque_absence);
            prop_assert!(!combined.contains(reason_canary));
            prop_assert!(!combined.contains(hint_canary));
            prop_assert!(projected.refusal.evidence.is_empty());
            prop_assert!(projected.refusal.hint.is_none());
        } else {
            prop_assert!(!projected.opaque_absence);
            for secret in &forbidden_ev_canaries {
                prop_assert!(
                    !combined.contains(secret),
                    "leaked higher-scope evidence `{secret}`"
                );
            }
            if !caller.can_view(hint_level, hint_comp.as_deref()) {
                prop_assert!(!combined.contains(hint_canary));
            }
        }

        // Invariant 3: every projection with non-empty next_actions (or non-exit-9) encodes into
        // a G-ENV-1 valid envelope that round-trips through decode_and_verify_refusal_envelope.
        if projected.exit != ExitCode::DurableOutcomeUnknown || !projected.next_actions.is_empty() {
            let env = build_refusal_envelope(
                "robot-docs.refusal",
                WorldRef::Replay,
                sample_as_of(),
                sample_build_digest(),
                LicenceTierWire::T1PublicDomain,
                true,
                &projected,
            )
            .expect("valid FMT-ENV-1 envelope");
            let jcs = env
                .to_canonical_jcs_bytes(DecodeBudget::standard())
                .expect("canonical JCS");
            let (decoded, _) =
                decode_and_verify_refusal_envelope::<serde_json::Value>(&jcs, DecodeBudget::standard())
                    .expect("strict decode and registry check");
            prop_assert_eq!(decoded.exit, code.exit());
            prop_assert_eq!(decoded.flags, NoClaimFlags::FALSE);
        }
    }

    #[test]
    fn prop_refusals_registry_parse_serialize_reparse_is_identity(
        indices in proptest::collection::btree_set(0usize..REFUSAL_CODE_COUNT, 1..25)
    ) {
        let raw = fs::read_to_string(repo_root().join("registries/refusals.toml"))
            .expect("read live registries/refusals.toml");
        let full = load_refusals_registry_str(&raw).expect("load live refusals.toml");

        let subset = RefusalRegistryFile {
            schema_version: full.data.schema_version.clone(),
            edition: full.data.edition.clone(),
            refusals: indices
                .into_iter()
                .map(|i| full.data.refusals[i].clone())
                .collect(),
        };

        let toml_1 = toml::to_string(&subset).expect("serialize RefusalRegistryFile");
        let loaded_1 = load_refusals_registry_str(&toml_1).expect("parse serialized TOML");
        prop_assert_eq!(&loaded_1.data, &subset);

        let toml_2 = toml::to_string(&loaded_1.data).expect("re-serialize RefusalRegistryFile");
        let loaded_2 = load_refusals_registry_str(&toml_2).expect("re-parse serialized TOML");
        prop_assert_eq!(loaded_2.data, loaded_1.data);
        prop_assert_eq!(loaded_2.cut, loaded_1.cut);
        prop_assert_eq!(loaded_2.canonical_jcs_bytes, loaded_1.canonical_jcs_bytes);
    }
}
