//! Companion `fquarry-core` competition-wall guard & refusal-registry tests for BD-022
//! (`GATE-WALL-01`, `INV-P8`, `ADJ-P-8`, `ADJ-E1-24`, `§21.6`, `§38.6`).
//!
//! Exercises the production M0 competition wall inside `fquarry_core::data_contract::guards`
//! (`FQUARRY-REF-701` provenance wall, transitive `DerivedFrom` taint, own-invoice exception,
//! `FQUARRY-REF-462` `DealCleanRoom` default-disabled and scope-escape refusal) and cross-checks
//! `registries/refusals.toml` to verify `462/701/702/704/706` all carry `exit = 7`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_core::data_contract::guards::{
    CleanRoomAdmission, ConfCheckRequest, ProvenanceTag, ReleasePurpose, evaluate_g_data_conf,
};
use fquarry_core::data_contract::rights::{
    AuthorityInstrumentRef, ConfidentialityPredicate, ConfidentialityPredicateKind,
    ConfidentialityPredicateSet, DealCleanRoomRef, FQUARRY_REF_462, FQUARRY_REF_701,
    PredicateScopeRef, ReleaseContextRef, SupportScopeRef,
};
use fquarry_core::ids::TenantId;
use fquarry_core::refusal::RefusalCode;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("repo root")
        .to_path_buf()
}

fn deal_clean_room_predicates(room_id: &str) -> ConfidentialityPredicateSet {
    ConfidentialityPredicateSet::empty().with_artifact_predicate(ConfidentialityPredicate {
        kind: ConfidentialityPredicateKind::DealCleanRoom {
            clean_room: DealCleanRoomRef::new(room_id).expect("valid clean room ref"),
        },
        support: SupportScopeRef::new("deal:synthetic:m0").expect("support"),
        applicability: PredicateScopeRef::new("artifact").expect("applicability"),
        authority: AuthorityInstrumentRef::new("OPEN-CAP-4").expect("authority"),
        release_context: ReleaseContextRef::new("clean_room_review").expect("context"),
    })
}

#[test]
fn core_g_data_conf_enforces_701_provenance_wall_own_invoice_exception_and_462_clean_room() {
    let empty_preds = ConfidentialityPredicateSet::empty();
    let known_ops = BTreeMap::new();
    let tenant = TenantId::new("tenant-alpha-synthetic").expect("tenant id");

    // 1. Direct NonPublicCompetitorSignal outside DealCleanRoom -> FQUARRY-REF-701 exit 7!
    let direct_taint = [ProvenanceTag::NonPublicCompetitorSignal {
        origin_ref: "brokered-price-sheet-w01".into(),
    }];
    let req_w01 = ConfCheckRequest {
        corpus_id: "wall-w01",
        predicates: &empty_preds,
        provenance_tags: &direct_taint,
        purpose: ReleasePurpose::TenantInternalAnalysis,
        recipient_principal: "analyst-1",
        recipient_tenant: Some(&tenant),
        recipient_compartment: None,
        pii_stripped_clean: true,
        prior_released_cells: &[],
        candidate_cells: &[],
        known_single_operations: &known_ops,
        prior_released_tables: &[],
        candidate_tables: &[],
        toarc_cells: &[],
        clean_room_admission: None,
    };
    let err_w01 = evaluate_g_data_conf(&req_w01).expect_err("competitor private signal refused");
    assert_eq!(err_w01.code, FQUARRY_REF_701);
    assert_eq!(err_w01.exit_code, 7);
    assert_eq!(
        err_w01.m0_next_action().argv,
        vec!["fquarry", "robot-docs", "refusal", "FQUARRY-REF-701"]
    );

    // 2. Transitive DerivedFrom([PublicAgencyRecord, DerivedFrom([NonPublicCompetitorSignal])]) -> 701!
    let transitive_taint = [ProvenanceTag::DerivedFrom {
        upstream_tags: vec![
            ProvenanceTag::PublicAgencyRecord,
            ProvenanceTag::DerivedFrom {
                upstream_tags: vec![ProvenanceTag::NonPublicCompetitorSignal {
                    origin_ref: "obfuscated-ancestor-w14".into(),
                }],
            },
        ],
    }];
    let req_w14 = ConfCheckRequest {
        provenance_tags: &transitive_taint,
        ..req_w01
    };
    let err_w14 = evaluate_g_data_conf(&req_w14).expect_err("transitive taint refused");
    assert_eq!(err_w14.code, FQUARRY_REF_701);
    assert_eq!(err_w14.exit_code, 7);

    // 3. C1 positive: OwnAuthorizedTransactionFact with counterparty_also_competes == true is ADMITTED!
    let own_invoice = [ProvenanceTag::OwnAuthorizedTransactionFact {
        counterparty_also_competes: true,
        instrument_id: "INV-SYNTH-C1-001".into(),
    }];
    let req_c1 = ConfCheckRequest {
        corpus_id: "wall-c1",
        provenance_tags: &own_invoice,
        ..req_w01
    };
    evaluate_g_data_conf(&req_c1).expect("own invoice with competing counterparty passes 701");

    // 4. C3 negative: DealCleanRoom disabled by default (OPEN-CAP-4 = false / None) -> FQUARRY-REF-462 exit 7!
    let cr_preds = deal_clean_room_predicates("deal-synth-c3");
    let req_c3_none = ConfCheckRequest {
        corpus_id: "wall-c3",
        predicates: &cr_preds,
        provenance_tags: &direct_taint,
        purpose: ReleasePurpose::CleanRoomReviewerValuation,
        clean_room_admission: None,
        ..req_w01
    };
    let err_c3_none = evaluate_g_data_conf(&req_c3_none).expect_err("disabled clean room refused");
    assert_eq!(err_c3_none.code, FQUARRY_REF_462);
    assert_eq!(err_c3_none.exit_code, 7);
    assert_eq!(
        err_c3_none.m0_next_action().argv,
        vec!["fquarry", "robot-docs", "refusal", "FQUARRY-REF-462"]
    );

    let mut reviewers = BTreeSet::new();
    reviewers.insert("clean-room-reviewer-1".to_owned());
    let disabled_adm = CleanRoomAdmission {
        clean_room_id: "deal-synth-c3".into(),
        open_cap_4_enabled: false,
        active_not_withdrawn: true,
        admitted_reviewer_principals: reviewers.clone(),
    };
    let req_c3_disabled = ConfCheckRequest {
        recipient_principal: "clean-room-reviewer-1",
        clean_room_admission: Some(&disabled_adm),
        ..req_c3_none
    };
    let err_c3_dis =
        evaluate_g_data_conf(&req_c3_disabled).expect_err("open_cap_4=false must refuse 462");
    assert_eq!(err_c3_dis.code, FQUARRY_REF_462);
    assert_eq!(err_c3_dis.exit_code, 7);

    // 5. DealCleanRoom scope escape (even if open_cap_4_enabled=true, CommercialPricing is refused 462)!
    let active_adm = CleanRoomAdmission {
        clean_room_id: "deal-synth-c3".into(),
        open_cap_4_enabled: true,
        active_not_withdrawn: true,
        admitted_reviewer_principals: reviewers,
    };
    let req_c3_escape = ConfCheckRequest {
        purpose: ReleasePurpose::CommercialPricing,
        recipient_principal: "clean-room-reviewer-1",
        clean_room_admission: Some(&active_adm),
        ..req_c3_none
    };
    let err_c3_esc = evaluate_g_data_conf(&req_c3_escape)
        .expect_err("commercial pricing escape must refuse 462");
    assert_eq!(err_c3_esc.code, FQUARRY_REF_462);
    assert_eq!(err_c3_esc.exit_code, 7);
}

#[test]
fn wall_refusal_codes_match_generated_table_and_registries_refusals_toml_exit_7() {
    let toml_path = repo_root().join("registries/refusals.toml");
    let raw = fs::read_to_string(&toml_path).expect("read registries/refusals.toml");

    for code in [
        "FQUARRY-REF-462",
        "FQUARRY-REF-701",
        "FQUARRY-REF-702",
        "FQUARRY-REF-704",
        "FQUARRY-REF-706",
    ] {
        // 1. Check compiled generated table in fquarry-core::refusal.
        let rc = RefusalCode::from_code_str(code)
            .unwrap_or_else(|| panic!("missing {code} in RefusalCode"));
        assert_eq!(
            rc.exit().as_u8(),
            7,
            "generated refusal table exit code for {code} must be 7"
        );
        assert_eq!(rc.spec().code.as_str(), code);

        // 2. Cross-check directly against raw registries/refusals.toml stanza!
        let needle = format!("code = \"{code}\"");
        let start = raw
            .find(&needle)
            .unwrap_or_else(|| panic!("{code} missing from registries/refusals.toml"));
        let stanza_end = raw[start + needle.len()..]
            .find("\n[[refusals]]")
            .map(|rel| start + needle.len() + rel)
            .unwrap_or(raw.len());
        let stanza = &raw[start..stanza_end];
        assert!(
            stanza.contains("exit = 7"),
            "registries/refusals.toml stanza for {code} must declare exit = 7:\n{stanza}"
        );
    }
}
