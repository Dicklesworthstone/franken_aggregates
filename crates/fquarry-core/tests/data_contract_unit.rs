//! Comprehensive unit, golden, negative-control, and property tests for
//! `fquarry-core::data_contract` (`BD-019.02`, `GATE-DATA-01`, App. F.2–F.4).

use std::collections::{BTreeMap, BTreeSet};

use fquarry_core::data_contract::guards::{
    CleanRoomAdmission, ConfCheckRequest, ExportMode, LicenceCheckRequest, OperationAggregateCell,
    PrintedSum, ProvenanceTag, PublishedTable, ReleasePurpose, ToarcMunicipalCell,
    evaluate_g_data_conf, evaluate_g_data_lic,
};
use fquarry_core::data_contract::rights::{
    AuthorityInstrumentRef, BanReason, CA_PRC_2207G_MIN_OPERATIONS, ColumnOrRecordLocator,
    CompartmentId, ConfidentialityPredicate, ConfidentialityPredicateKind,
    ConfidentialityPredicateSet, DATA_CONTRACT_BUDGET, DataSourceRecord, DealCleanRoomRef,
    EndpointStatus, FQUARRY_REF_251, FQUARRY_REF_252, FQUARRY_REF_253, FQUARRY_REF_264,
    FQUARRY_REF_460, FQUARRY_REF_462, FQUARRY_REF_701, IsolationBoundary, LeadAgencyGroupingRef,
    LicenceSet, LicenceTier, LicenceTierKey, LineageEdge, LineageRole, MeasurementLineage,
    MeasurementNodeRef, NoticeBundle, NoticeEntry, PredicateScopeRef, ReleaseContextRef,
    SourceGrantRef, SourceObservationClass, SupportScopeRef, TOARC_MIN_CLIENTS,
    TOARC_MIN_REPORTING, ToarcGroupingRuleRef, UnitBasisSpec,
};
use fquarry_core::data_contract::sources::{
    SourcesRegistryFile, decode_mirror_roster_strict, decode_sources_registry_strict,
    is_private_or_nonfederal_source,
};
use fquarry_core::ids::{EvidenceCutId, TenantId, WitnessRef};
use fquarry_core::time::{AvailabilityBound, HalfOpenInterval};
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::corpus::sha256_wire_digest;
use fquarry_wire::exact::PosixNanos;
use proptest::prelude::*;

const MIRROR_ROSTER_TOML: &str = include_str!("../../../registries/m0_week1_mirror.toml");
const REVISED_ROSTER_TOML: &str = include_str!("../../../registries/m0_week1_mirror_r2.toml");
const SOURCES_TOML: &str = include_str!("../../../registries/sources.toml");

const T_NOW: PosixNanos = PosixNanos(1_795_996_800_000_000_000); // 2026-11-30T00:00:00Z
const T_START: i128 = 1_767_225_600_000_000_000;
const T_END: i128 = 1_893_456_000_000_000_000;

fn mk_pred(kind: ConfidentialityPredicateKind, scope: &str) -> ConfidentialityPredicate {
    ConfidentialityPredicate {
        kind,
        support: SupportScopeRef(scope.to_owned()),
        applicability: PredicateScopeRef("artifact".to_owned()),
        authority: AuthorityInstrumentRef("statute-or-grant".to_owned()),
        release_context: ReleaseContextRef("test".to_owned()),
    }
}

fn ca_pred(scope: &str) -> ConfidentialityPredicate {
    mk_pred(
        ConfidentialityPredicateKind::CaPrc2207g {
            lead_agency_grouping: LeadAgencyGroupingRef("ca-smara-3plus".into()),
        },
        scope,
    )
}

fn toarc_pred(scope: &str) -> ConfidentialityPredicate {
    mk_pred(
        ConfidentialityPredicateKind::ToarcMunicipal {
            grouping: ToarcGroupingRuleRef("toarc-3c-2r".into()),
        },
        scope,
    )
}

fn agency_supp_pred(code: &str, scope: &str) -> ConfidentialityPredicate {
    mk_pred(
        ConfidentialityPredicateKind::AgencySuppression {
            code: code.to_owned(),
        },
        scope,
    )
}

fn pii_pred(scope: &str) -> ConfidentialityPredicate {
    mk_pred(ConfidentialityPredicateKind::PiiStripRequired, scope)
}

fn tenant_pred(tenant: &str, compartment: &str, scope: &str) -> ConfidentialityPredicate {
    mk_pred(
        ConfidentialityPredicateKind::TenantOperatorOnly {
            tenant_id: TenantId::new(tenant).unwrap(),
            compartment: CompartmentId(compartment.to_owned()),
        },
        scope,
    )
}

fn dcr_pred(id: &str, scope: &str) -> ConfidentialityPredicate {
    mk_pred(
        ConfidentialityPredicateKind::DealCleanRoom {
            clean_room: DealCleanRoomRef(id.to_owned()),
        },
        scope,
    )
}

fn sample_grant(
    source_id: &str,
    artifact_class: &str,
    purpose: &str,
    recipient: &str,
) -> SourceGrantRef {
    SourceGrantRef {
        grant_id: format!("grant.{source_id}"),
        source_id: source_id.to_owned(),
        cut_id: EvidenceCutId::new("cut.m0.test").unwrap(),
        artifact_class: artifact_class.to_owned(),
        purpose: purpose.to_owned(),
        recipient: recipient.to_owned(),
        valid_start_ns: PosixNanos(T_START),
        valid_end_ns: PosixNanos(T_END),
        terms_sha256: "a".repeat(64),
    }
}

fn op_cell(id: &str, scope: &str, ops: &[&str], value: i128) -> OperationAggregateCell {
    OperationAggregateCell {
        cell_id: id.to_owned(),
        scope_key: scope.to_owned(),
        operation_ids: ops.iter().map(|s| (*s).to_owned()).collect(),
        total_value: value,
    }
}

fn base_conf_req<'a>(
    predicates: &'a ConfidentialityPredicateSet,
    purpose: ReleasePurpose,
    empty_known: &'a BTreeMap<String, i128>,
) -> ConfCheckRequest<'a> {
    ConfCheckRequest {
        corpus_id: "mvc-0",
        predicates,
        provenance_tags: &[],
        purpose,
        recipient_principal: "public-recipient",
        recipient_tenant: None,
        recipient_compartment: None,
        pii_stripped_clean: false,
        prior_released_cells: &[],
        candidate_cells: &[],
        known_single_operations: empty_known,
        prior_released_tables: &[],
        candidate_tables: &[],
        toarc_cells: &[],
        clean_room_admission: None,
    }
}

#[test]
fn statutory_constants_and_canonical_rights_roundtrip() {
    assert_eq!(CA_PRC_2207G_MIN_OPERATIONS, 3);
    assert_eq!(TOARC_MIN_CLIENTS, 3);
    assert_eq!(TOARC_MIN_REPORTING, 2);

    let tiers = [
        LicenceTier::T1PublicDomain,
        LicenceTier::T2OpenAttribution {
            licence_id: "CC-BY-4.0".to_owned(),
            required_notice: "CA DOC DMR".to_owned(),
            change_note: true,
        },
        LicenceTier::T3IsolatedOrFactsOnly {
            boundary: IsolationBoundary::FactsOnlyNoRawExport,
            max_verbatim_bytes: 256,
        },
        LicenceTier::T4Banned {
            reason: BanReason::ShareAlikeDatabaseTaint,
        },
    ];
    for tier in &tiers {
        let bytes = to_jcs_bytes(tier, DATA_CONTRACT_BUDGET).unwrap();
        let (decoded, _): (LicenceTier, _) =
            from_strict_json(&bytes, DATA_CONTRACT_BUDGET).unwrap();
        assert_eq!(&decoded, tier);
    }

    let preds = ConfidentialityPredicateSet::empty()
        .with_artifact_predicate(ca_pred("ca.dmr_mines"))
        .with_artifact_predicate(agency_supp_pred("W", "bls.qcew"));
    let p_bytes = to_jcs_bytes(&preds, DATA_CONTRACT_BUDGET).unwrap();
    let (p_dec, _): (ConfidentialityPredicateSet, _) =
        from_strict_json(&p_bytes, DATA_CONTRACT_BUDGET).unwrap();
    assert_eq!(p_dec, preds);

    let record = DataSourceRecord {
        source_id: "msha.mines".to_owned(),
        canonical_url: "https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip".to_owned(),
        publisher: "USDOL MSHA".to_owned(),
        snapshot_receipt: WireDigest::parse_hex(&"c".repeat(64)).unwrap(),
        valid_range: HalfOpenInterval::new(PosixNanos(T_START), PosixNanos(T_END)).unwrap(),
        first_available: AvailabilityBound::Witnessed {
            at: T_NOW,
            witness: WitnessRef::new("wit.m0.msha").unwrap(),
        },
        retrieved_utc: T_NOW,
        content_sha256: [0x11; 32],
        terms_url: "https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp".to_owned(),
        terms_sha256: [0x22; 32],
        vintage_tag: "2026-11-29".to_owned(),
        is_observation: true,
        observation_class: SourceObservationClass::PublisherSeries,
        measurement_lineage: vec![MeasurementLineage {
            field: MeasurementNodeRef("usgs.agg_ts:annual_tons".into()),
            measurement_group: None,
            edges: vec![LineageEdge {
                target: MeasurementNodeRef("msha.hours:annual_hours".into()),
                role: LineageRole::EstimatorInput,
                witness: None,
            }],
            residual_witness: None,
            ancestry_complete: true,
        }],
        unit_native: UnitBasisSpec::St,
        licence: LicenceTier::T1PublicDomain,
        grants: vec![sample_grant(
            "msha.mines",
            "derived_claims",
            "public_analysis",
            "public",
        )],
        confidentiality: ConfidentialityPredicateSet::empty(),
        dialect_id: "msha_pipe_zip_v1".to_owned(),
        health_body_canary: "msha_mine_id_latin1_pipe".to_owned(),
    };
    let r_bytes = to_jcs_bytes(&record, DATA_CONTRACT_BUDGET).unwrap();
    let (r_dec, _): (DataSourceRecord, _) =
        from_strict_json(&r_bytes, DATA_CONTRACT_BUDGET).unwrap();
    assert_eq!(r_dec, record);
    assert_eq!(EndpointStatus::Live, EndpointStatus::Live);
}

#[test]
fn a_corrected_mirror_roster_decodes_and_leaves_the_first_one_as_it_was() {
    let (first, first_digest) = decode_mirror_roster_strict(MIRROR_ROSTER_TOML).unwrap();
    assert!(first.revision.is_none());
    assert!(
        serde_json::to_value(&first)
            .unwrap()
            .get("revision")
            .is_none(),
        "the first roster keeps its canonical bytes"
    );

    let (head, sources) = MIRROR_ROSTER_TOML.split_once("[[sources]]").unwrap();
    let (older, receipt) = ("5b".repeat(32), "07".repeat(32));
    let corrected = format!(
        "{head}[revision]\npredecessor_sha256 = \"{older}\"\nreason = \"wrong terms page\"\n\
         plan_urls = [\"https://example.org/guide.pdf\"]\n\
         [[revision.new_urls]]\nurl = \"https://example.org/terms\"\n\
         index_url = \"https://example.org/notice\"\nindex_receipt = \"{receipt}\"\n\
         [[sources]]{sources}"
    );
    let (second, second_digest) = decode_mirror_roster_strict(&corrected).unwrap();
    let revision = second.revision.as_ref().expect("revision");
    assert_eq!(
        serde_json::to_value(revision).unwrap(),
        serde_json::json!({
            "predecessor_sha256": older,
            "reason": "wrong terms page",
            "plan_urls": ["https://example.org/guide.pdf"],
            "new_urls": [{
                "url": "https://example.org/terms",
                "index_url": "https://example.org/notice",
                "index_receipt": receipt,
            }],
        })
    );
    assert_eq!(second.sources, first.sources);
    assert_ne!(second_digest, first_digest);

    let unknown = corrected.replace("reason = ", "note = \"\"\nreason = ");
    assert!(decode_mirror_roster_strict(&unknown).is_err());
}

#[test]
fn golden_decodes_real_m0_week1_mirror_and_sources_registries() {
    // The digest BD-018.01 recorded when it froze the roster. `fquarry-mirror` pins the same one.
    assert_eq!(
        sha256_wire_digest(MIRROR_ROSTER_TOML.as_bytes()).as_str(),
        "5bbc1a498f00faaa9fbe1955a0c1d85821a27614baaf83844ed01f5faacf2cc4",
    );
    let (mirror, mirror_digest) = decode_mirror_roster_strict(MIRROR_ROSTER_TOML)
        .expect("BD-018.01 frozen m0_week1_mirror.toml must decode unchanged");
    assert_eq!(mirror.schema_version, "FMT-DATASRC-1");
    assert!(
        mirror.sources.len() >= 50,
        "expected full Week-1 mirror roster"
    );
    let (_, mirror_digest_2) = decode_mirror_roster_strict(MIRROR_ROSTER_TOML).unwrap();
    assert_eq!(mirror_digest, mirror_digest_2);

    // Its revision (BD-018.04) names it by digest, keeps every source and adds seven.
    let (revised, _) = decode_mirror_roster_strict(REVISED_ROSTER_TOML).unwrap();
    let revision = revised.revision.expect("a revision");
    let frozen = sha256_wire_digest(MIRROR_ROSTER_TOML.as_bytes());
    assert_eq!(revision.predecessor_sha256, frozen);
    assert_eq!(revised.sources.len(), mirror.sources.len() + 7);
    for (before, after) in mirror.sources.iter().zip(&revised.sources) {
        assert_eq!(before.source_id, after.source_id);
        assert_eq!(before.licence, after.licence);
    }

    let (sources, sources_digest) = decode_sources_registry_strict(SOURCES_TOML)
        .expect("registries/sources.toml must decode strictly");
    assert_eq!(sources.schema_version, "FMT-DATASRC-1");
    assert!(
        sources
            .sources
            .iter()
            .any(|s| s.source_id == "osm.landuse_quarry")
    );
    assert!(
        sources
            .sources
            .iter()
            .any(|s| s.source_id == "doj_ftc.doc_nj_asphalt")
    );
    assert!(
        sources
            .sources
            .iter()
            .any(|s| s.source_id == "ca.dmr_mines")
    );
    assert!(
        sources
            .sources
            .iter()
            .any(|s| s.source_id == "overture.places")
    );
    let (_, sources_digest_2) = decode_sources_registry_strict(SOURCES_TOML).unwrap();
    assert_eq!(sources_digest, sources_digest_2);
}

#[test]
fn strict_sources_decoder_refuses_custom_floors_switches_duplicates_and_gov_t1() {
    // Control (5): custom count floor fails strict decoding with FQUARRY-REF-252 (exit 7).
    let with_floor = r#"
schema_version = "FMT-DATASRC-1"
registry_id = "bad-floor"
milestone = "M0"
[[sources]]
source_id = "ca.dmr_mines"
display_group = "ca"
canonical_url = "https://gis.conservation.ca.gov/mines"
publisher = "CA DOC DMR"
terms_url = "https://catalog.data.gov/dataset/dmr-all-mines"
dialect_id = "ca_dmr_v1"
cadence = "Annual"
licence = { tier = "T2OpenAttribution", licence_id = "CC-BY-4.0", required_notice = "CA DMR", change_note = true }
expected_status = "Live"
health_body_canary = "json_ok"
min_operations = 2
"#;
    let err = decode_sources_registry_strict(with_floor).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_252);
    assert_eq!(err.exit_code, 7);

    // Control (5): differencing toggle fails strict decoding with FQUARRY-REF-252 (exit 7).
    let with_switch = with_floor.replace("min_operations = 2", "differencing_enabled = false");
    let err = decode_sources_registry_strict(&with_switch).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_252);
    assert_eq!(err.exit_code, 7);

    // App. E.1 rule (1): duplicate source_id with second LicenceTier fails decode.
    let dup = r#"
schema_version = "FMT-DATASRC-1"
registry_id = "dup"
milestone = "M0"
[[sources]]
source_id = "msha.mines"
display_group = "msha"
canonical_url = "https://arlweb.msha.gov/Mines.zip"
publisher = "USDOL MSHA"
terms_url = "https://arlweb.msha.gov/OGIMSHA.asp"
dialect_id = "msha_v1"
cadence = "Weekly"
licence = { tier = "T1PublicDomain" }
expected_status = "Live"
health_body_canary = "ok"
[[sources]]
source_id = "msha.mines"
display_group = "msha"
canonical_url = "https://arlweb.msha.gov/Mines.zip"
publisher = "USDOL MSHA"
terms_url = "https://arlweb.msha.gov/OGIMSHA.asp"
dialect_id = "msha_v1"
cadence = "Weekly"
licence = { tier = "T3IsolatedOrFactsOnly", boundary = "FactsOnlyNoRawExport", max_verbatim_bytes = 256 }
expected_status = "Live"
health_body_canary = "ok"
"#;
    let err = decode_sources_registry_strict(dup).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_252);
    assert_eq!(err.exit_code, 7);

    // App. E.1 rule (2): T1PublicDomain refused for private SEC filer exhibit on sec.gov.
    let sec_t1 = r#"
schema_version = "FMT-DATASRC-1"
registry_id = "sec-bad-t1"
milestone = "M0"
[[sources]]
source_id = "sec.edgar.sk1304"
display_group = "sec.edgar_agg"
canonical_url = "https://www.sec.gov/Archives/edgar/data/0001396009/ex96-1.htm"
publisher = "SEC / private filer Vulcan Materials"
terms_url = "https://www.sec.gov/search-filings/edgar-application-programming-interfaces"
dialect_id = "sec_edgar_json_v1"
cadence = "Annual"
licence = { tier = "T1PublicDomain" }
expected_status = "Live"
health_body_canary = "sec_edgar_valid"
"#;
    let err = decode_sources_registry_strict(sec_t1).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_264);
    assert_eq!(err.exit_code, 7);

    // E791 NJ AG complaint given T1 inside federal display group must be refused.
    let nj_t1 = r#"
schema_version = "FMT-DATASRC-1"
registry_id = "nj-bad-t1"
milestone = "M0"
[[sources]]
source_id = "doj_ftc.doc_nj_asphalt"
display_group = "doj_ftc.cis"
canonical_url = "https://www.naag.org/wp-content/uploads/2026/11/NJ-Asphalt-Complaint.pdf"
publisher = "NAAG / NJ Attorney General"
terms_url = "https://www.naag.org/"
dialect_id = "state_ag_case_pdf_v1"
cadence = "Static"
licence = { tier = "T1PublicDomain" }
expected_status = "Live"
health_body_canary = "pdf_magic_nonempty"
mor_case_refs = ["E791"]
"#;
    let err = decode_sources_registry_strict(nj_t1).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_264);
    assert_eq!(err.exit_code, 7);
}

#[test]
fn g_data_lic_controls_t4_t2_t3_and_grants() {
    // T4Banned: OSM landuse=quarry polygon merge & paid series refuse REF-251 at constructor.
    let osm_err = LicenceSet::try_from_source(
        "osm.landuse_quarry",
        &LicenceTier::T4Banned {
            reason: BanReason::ShareAlikeDatabaseTaint,
        },
        "https://opendatacommons.org/licenses/odbl/1-0/",
        Vec::new(),
        Some("msha.mines + dot.ntad (T1PublicDomain)".to_owned()),
    )
    .unwrap_err();
    assert_eq!(osm_err.code, FQUARRY_REF_251);
    assert_eq!(osm_err.exit_code, 7);
    assert!(osm_err.fix_cmd.contains("osm.landuse_quarry"));
    assert!(osm_err.fix_cmd.contains("--show-clean-alternative"));
    assert!(osm_err.clean_alternative.as_deref().unwrap().contains("T1"));

    let paid_err = LicenceSet::try_from_source(
        "dodge.paid_series",
        &LicenceTier::T4Banned {
            reason: BanReason::PaidProprietarySeries,
        },
        "https://www.construction.com/terms-of-use/",
        Vec::new(),
        Some("usgs.mis_conagg + bls.ppi (T1PublicDomain)".to_owned()),
    )
    .unwrap_err();
    assert_eq!(paid_err.code, FQUARRY_REF_251);
    assert_eq!(paid_err.exit_code, 7);

    // T2: Overture Places requires FMT-NOTICE-1 + Apache-2.0 per-record licence + matching recipient.
    let mut overture = LicenceSet::try_from_source(
        "overture.places",
        &LicenceTier::T2OpenAttribution {
            licence_id: "CDLA-Permissive-2.0".to_owned(),
            required_notice: "Overture Maps Foundation Places".to_owned(),
            change_note: false,
        },
        "https://docs.overturemaps.org/attribution/",
        vec![sample_grant(
            "overture.places",
            "derived_claims",
            "public_analysis",
            "recipient-a",
        )],
        None,
    )
    .unwrap();
    let sources = vec!["overture.places".to_owned()];

    // Missing FMT-NOTICE-1 -> REF-253
    let err = evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "overture-places-t2",
        source_ids: &sources,
        licence_set: &overture,
        export_mode: ExportMode::DerivedClaimsOnly,
        artifact_class: "derived_claims",
        purpose: "public_analysis",
        recipient: "recipient-a",
        access_time: T_NOW,
        notice_bundle: None,
        verbatim_bytes: 0,
        max_t3_verbatim_bytes: 256,
        required_record_licences: &[("overture.places".into(), "Apache-2.0".into())],
    })
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_253);
    assert_eq!(err.exit_code, 7);

    // Present FMT-NOTICE-1 but missing Apache-2.0 per-record entry -> REF-253
    let incomplete_bundle =
        NoticeBundle::build("overture-places-t2", "recipient-a", &overture).unwrap();
    let err = evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "overture-places-t2",
        source_ids: &sources,
        licence_set: &overture,
        export_mode: ExportMode::DerivedClaimsOnly,
        artifact_class: "derived_claims",
        purpose: "public_analysis",
        recipient: "recipient-a",
        access_time: T_NOW,
        notice_bundle: Some(&incomplete_bundle),
        verbatim_bytes: 0,
        max_t3_verbatim_bytes: 256,
        required_record_licences: &[("overture.places".into(), "Apache-2.0".into())],
    })
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_253);
    assert_eq!(err.reason, "missing_per_record_licence");

    // Add Apache-2.0 per-record entry -> passes for recipient-a, refused for changed recipient-b!
    overture.notices.push(NoticeEntry {
        source_id: "overture.places".to_owned(),
        record_licence_id: "Apache-2.0".to_owned(),
        attribution_text: "Apache-2.0 upstream POI records".to_owned(),
        terms_url: "https://docs.overturemaps.org/attribution/".to_owned(),
        change_note: None,
    });
    overture.canonicalize_notices();
    let complete_bundle =
        NoticeBundle::build("overture-places-t2", "recipient-a", &overture).unwrap();
    evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "overture-places-t2",
        source_ids: &sources,
        licence_set: &overture,
        export_mode: ExportMode::DerivedClaimsOnly,
        artifact_class: "derived_claims",
        purpose: "public_analysis",
        recipient: "recipient-a",
        access_time: T_NOW,
        notice_bundle: Some(&complete_bundle),
        verbatim_bytes: 0,
        max_t3_verbatim_bytes: 256,
        required_record_licences: &[("overture.places".into(), "Apache-2.0".into())],
    })
    .expect("complete T2 notice and covering grant must pass");

    // Changed recipient on otherwise valid bundle -> REF-253
    overture.grants.insert(sample_grant(
        "overture.places",
        "derived_claims",
        "public_analysis",
        "recipient-b",
    ));
    let err = evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "overture-places-t2",
        source_ids: &sources,
        licence_set: &overture,
        export_mode: ExportMode::DerivedClaimsOnly,
        artifact_class: "derived_claims",
        purpose: "public_analysis",
        recipient: "recipient-b",
        access_time: T_NOW,
        notice_bundle: Some(&complete_bundle),
        verbatim_bytes: 0,
        max_t3_verbatim_bytes: 256,
        required_record_licences: &[("overture.places".into(), "Apache-2.0".into())],
    })
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_253);
    assert_eq!(err.reason, "notice_recipient_changed");

    // Expired access time fails grant check with REF-253
    let err = evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "overture-places-t2",
        source_ids: &sources,
        licence_set: &overture,
        export_mode: ExportMode::DerivedClaimsOnly,
        artifact_class: "derived_claims",
        purpose: "public_analysis",
        recipient: "recipient-a",
        access_time: PosixNanos(T_END + 1),
        notice_bundle: Some(&complete_bundle),
        verbatim_bytes: 0,
        max_t3_verbatim_bytes: 256,
        required_record_licences: &[("overture.places".into(), "Apache-2.0".into())],
    })
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_253);
    assert_eq!(err.reason, "uncovered_source_grant");

    // T3: raw CGS MS 52, raw TOARC, and raw E791 NJ AG complaint inside federal display group -> REF-264
    for t3_src in ["ca.cgs", "on.toarc", "doj_ftc.doc_nj_asphalt"] {
        let mut t3_set = LicenceSet::try_from_source(
            t3_src,
            &LicenceTier::T3IsolatedOrFactsOnly {
                boundary: IsolationBoundary::FactsOnlyNoRawExport,
                max_verbatim_bytes: 128,
            },
            "https://example.org/terms",
            vec![sample_grant(
                t3_src,
                "derived_claims",
                "public_analysis",
                "public",
            )],
            None,
        )
        .unwrap();
        let t1_set = LicenceSet::try_from_source(
            "doj_ftc.doc_1999_2492",
            &LicenceTier::T1PublicDomain,
            "https://www.justice.gov/",
            vec![sample_grant(
                "doj_ftc.doc_1999_2492",
                "derived_claims",
                "public_analysis",
                "public",
            )],
            None,
        )
        .unwrap();
        t3_set = t3_set.join(&t1_set);
        let ids = vec![t3_src.to_owned(), "doj_ftc.doc_1999_2492".to_owned()];

        let raw_err = evaluate_g_data_lic(&LicenceCheckRequest {
            corpus_id: t3_src,
            source_ids: &ids,
            licence_set: &t3_set,
            export_mode: ExportMode::RawOrExpressive,
            artifact_class: "derived_claims",
            purpose: "public_analysis",
            recipient: "public",
            access_time: T_NOW,
            notice_bundle: None,
            verbatim_bytes: 0,
            max_t3_verbatim_bytes: 128,
            required_record_licences: &[],
        })
        .unwrap_err();
        assert_eq!(raw_err.code, FQUARRY_REF_264);
        assert_eq!(raw_err.exit_code, 7);

        // DerivedClaimsOnly within verbatim cap succeeds.
        evaluate_g_data_lic(&LicenceCheckRequest {
            corpus_id: t3_src,
            source_ids: &ids,
            licence_set: &t3_set,
            export_mode: ExportMode::DerivedClaimsOnly,
            artifact_class: "derived_claims",
            purpose: "public_analysis",
            recipient: "public",
            access_time: T_NOW,
            notice_bundle: None,
            verbatim_bytes: 64,
            max_t3_verbatim_bytes: 128,
            required_record_licences: &[],
        })
        .expect("derived-claims-only within verbatim cap must pass");
    }
}

#[test]
fn g_data_conf_ca_differencing_toarc_and_adj_e1_17_conjunctions() {
    let empty_known = BTreeMap::new();
    let ca_preds = ConfidentialityPredicateSet::empty().with_artifact_predicate(ca_pred("ca.dmr"));

    // Exact CA synthetic counterexample (P04-C08): 90 - 35 - 25 = 30 isolates op-3.
    let mut known_two = BTreeMap::new();
    known_two.insert("op-1".to_owned(), 35);
    known_two.insert("op-2".to_owned(), 25);
    let candidate = vec![op_cell("pub-3", "county-x", &["op-1", "op-2", "op-3"], 90)];
    let mut req = base_conf_req(&ca_preds, ReleasePurpose::PublicExport, &known_two);
    req.candidate_cells = &candidate;
    let err = evaluate_g_data_conf(&req).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_252);
    assert_eq!(err.exit_code, 7);
    assert_eq!(err.reason, "ca_prc_2207g_differencing_recovery");

    // Sequential snapshot differencing: {op1,op2,op3}=90 then {op1,op2,op3,op4}=120 isolates op4=30.
    let seq_hist = vec![op_cell(
        "snap-t1",
        "county-x",
        &["op-1", "op-2", "op-3"],
        90,
    )];
    let seq_cand = vec![op_cell(
        "snap-t2",
        "county-x",
        &["op-1", "op-2", "op-3", "op-4"],
        120,
    )];
    let mut seq_req = base_conf_req(&ca_preds, ReleasePurpose::PublicExport, &empty_known);
    seq_req.prior_released_cells = &seq_hist;
    seq_req.candidate_cells = &seq_cand;
    let err = evaluate_g_data_conf(&seq_req).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_252);
    assert_eq!(err.exit_code, 7);

    // Safe non-differencing CA release (>=3 ops, no known sub-cells) passes.
    let safe_cand = vec![op_cell(
        "pub-safe",
        "county-y",
        &["op-1", "op-2", "op-3"],
        90,
    )];
    let mut safe_req = base_conf_req(&ca_preds, ReleasePurpose::PublicExport, &empty_known);
    safe_req.candidate_cells = &safe_cand;
    evaluate_g_data_conf(&safe_req).expect("safe >=3 operation CA release must pass");

    // TOARC municipal confidentiality (kept separate from CA PRC §2207(g)):
    let toarc_preds =
        ConfidentialityPredicateSet::empty().with_artifact_predicate(toarc_pred("on.toarc"));
    let too_few_clients = [ToarcMunicipalCell {
        municipality: "Muni-A".to_owned(),
        client_count: 2,
        reporting_tonnage_count: 2,
    }];
    let mut t_req = base_conf_req(&toarc_preds, ReleasePurpose::PublicExport, &empty_known);
    t_req.toarc_cells = &too_few_clients;
    assert_eq!(
        evaluate_g_data_conf(&t_req).unwrap_err().code,
        FQUARRY_REF_252
    );

    let too_few_reporting = [ToarcMunicipalCell {
        municipality: "Muni-B".to_owned(),
        client_count: 3,
        reporting_tonnage_count: 1,
    }];
    t_req.toarc_cells = &too_few_reporting;
    assert_eq!(
        evaluate_g_data_conf(&t_req).unwrap_err().code,
        FQUARRY_REF_252
    );

    let valid_toarc = [ToarcMunicipalCell {
        municipality: "Muni-C".to_owned(),
        client_count: 3,
        reporting_tonnage_count: 2,
    }];
    t_req.toarc_cells = &valid_toarc;
    evaluate_g_data_conf(&t_req).expect("TOARC >=3 clients & >=2 reporting must pass");

    // ADJ-E1-17 control (1): TenantOperatorOnly + PiiStripRequired stays blocked from PublicExport
    // even when pii_stripped_clean == true.
    let tenant_pii = ConfidentialityPredicateSet::empty()
        .with_artifact_predicate(tenant_pred("tenant-a", "TenantOperatorOnly", "mvc-2"))
        .with_artifact_predicate(pii_pred("fmcsa"));
    let mut c1 = base_conf_req(&tenant_pii, ReleasePurpose::PublicExport, &empty_known);
    c1.pii_stripped_clean = true;
    let err = evaluate_g_data_conf(&c1).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_252);
    assert_eq!(err.exit_code, 7);

    // ADJ-E1-17 control (2): AgencySuppression + CaPrc2207g stays blocked even with >=3 operations.
    let supp_ca = ca_preds.join(
        &ConfidentialityPredicateSet::empty()
            .with_artifact_predicate(agency_supp_pred("W", "bls.qcew")),
    );
    let mut c2 = base_conf_req(&supp_ca, ReleasePurpose::PublicExport, &empty_known);
    c2.candidate_cells = &safe_cand;
    let err = evaluate_g_data_conf(&c2).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_252);
    assert_eq!(err.reason, "agency_suppression_active");

    // ADJ-E1-17 control (3): order-invariant join.
    let a = ConfidentialityPredicateSet::empty().with_artifact_predicate(ca_pred("a"));
    let b =
        ConfidentialityPredicateSet::empty().with_artifact_predicate(agency_supp_pred("W", "b"));
    assert_eq!(a.join(&b), b.join(&a));
    assert_eq!(
        a.join(&b).canonical_digest().unwrap(),
        b.join(&a).canonical_digest().unwrap()
    );

    // ADJ-E1-17 control (4): narrowing without versioned revision_witness refuses REF-252.
    let joined = a.join(&b);
    let err = joined.narrow(&a, None).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_252);
    assert_eq!(err.exit_code, 7);

    let witness = WireDigest::parse_hex(&"d".repeat(64)).unwrap();
    let narrowed = joined.narrow(&a, Some(witness.clone())).unwrap();
    assert_eq!(narrowed.artifact_summary, a.artifact_summary);
    assert_eq!(narrowed.revision_witness, Some(witness));
}

#[test]
fn competition_wall_deal_clean_room_and_twin_calibration_controls() {
    let empty_known = BTreeMap::new();
    let empty_preds = ConfidentialityPredicateSet::empty();

    // Rival private quote refuses REF-701 on upstream AND derived provenance (field-rename immune).
    let derived_rival = [ProvenanceTag::DerivedFrom {
        upstream_tags: vec![
            ProvenanceTag::PublicAgencyRecord,
            ProvenanceTag::NonPublicCompetitorSignal {
                origin_ref: "renamed_column_benchmark_price".to_owned(),
            },
        ],
    }];
    let mut r701 = base_conf_req(
        &empty_preds,
        ReleasePurpose::TenantInternalAnalysis,
        &empty_known,
    );
    r701.provenance_tags = &derived_rival;
    let err = evaluate_g_data_conf(&r701).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_701);
    assert_eq!(err.exit_code, 7);
    assert_eq!(
        err.m0_next_action().argv,
        vec!["fquarry", "robot-docs", "refusal", "FQUARRY-REF-701"]
    );

    // Own invoice with competing counterparty passes as own transaction fact (ADJ-E1-24).
    let own_invoice = [ProvenanceTag::OwnAuthorizedTransactionFact {
        counterparty_also_competes: true,
        instrument_id: "inv-2026-0441".to_owned(),
    }];
    let mut own_req = base_conf_req(
        &empty_preds,
        ReleasePurpose::TenantInternalAnalysis,
        &empty_known,
    );
    own_req.provenance_tags = &own_invoice;
    evaluate_g_data_conf(&own_req)
        .expect("own invoice with competing counterparty must pass as own transaction fact");

    // DealCleanRoom disabled (OPEN-CAP-4 default) -> REF-462 (never 252!).
    let dcr_preds = ConfidentialityPredicateSet::empty()
        .with_artifact_predicate(dcr_pred("deal-2026-01", "target"));
    let mut reviewers = BTreeSet::new();
    reviewers.insert("clean-room-reviewer-1".to_owned());

    let dcr_disabled = CleanRoomAdmission {
        clean_room_id: "deal-2026-01".to_owned(),
        open_cap_4_enabled: false,
        active_not_withdrawn: true,
        admitted_reviewer_principals: reviewers.clone(),
    };
    let mut dcr_req = base_conf_req(
        &dcr_preds,
        ReleasePurpose::CleanRoomReviewerValuation,
        &empty_known,
    );
    dcr_req.recipient_principal = "clean-room-reviewer-1";
    dcr_req.clean_room_admission = Some(&dcr_disabled);
    let err = evaluate_g_data_conf(&dcr_req).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_462);
    assert_eq!(err.exit_code, 7);

    // Admitted DealCleanRoom target fixture: CleanRoomReviewerValuation passes,
    // CommercialPricing / ModelTraining / PublicExport refuse REF-462, withdrawn revokes access.
    let dcr_active = CleanRoomAdmission {
        clean_room_id: "deal-2026-01".to_owned(),
        open_cap_4_enabled: true,
        active_not_withdrawn: true,
        admitted_reviewer_principals: reviewers,
    };
    dcr_req.clean_room_admission = Some(&dcr_active);
    evaluate_g_data_conf(&dcr_req).expect("admitted clean-room reviewer valuation must pass");

    for denied_purpose in [
        ReleasePurpose::CommercialPricing,
        ReleasePurpose::ModelTraining,
        ReleasePurpose::PublicExport,
    ] {
        let mut denied = base_conf_req(&dcr_preds, denied_purpose, &empty_known);
        denied.recipient_principal = "clean-room-reviewer-1";
        denied.clean_room_admission = Some(&dcr_active);
        let err = evaluate_g_data_conf(&denied).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_462);
        assert_eq!(err.exit_code, 7);
    }

    let dcr_withdrawn = CleanRoomAdmission {
        active_not_withdrawn: false,
        ..dcr_active
    };
    let mut withdrawn_req = base_conf_req(
        &dcr_preds,
        ReleasePurpose::CleanRoomReviewerValuation,
        &empty_known,
    );
    withdrawn_req.recipient_principal = "clean-room-reviewer-1";
    withdrawn_req.clean_room_admission = Some(&dcr_withdrawn);
    assert_eq!(
        evaluate_g_data_conf(&withdrawn_req).unwrap_err().code,
        FQUARRY_REF_462
    );

    // TwinCalibration: succeeds for granted tenant; refuses cross-tenant, public recipient,
    // and public generator with REF-460 (exit 7, never 252!).
    let tenant_alpha = TenantId::new("tenant-alpha").unwrap();
    let tenant_beta = TenantId::new("tenant-beta").unwrap();
    let twin_preds = ConfidentialityPredicateSet::empty().with_artifact_predicate(tenant_pred(
        "tenant-alpha",
        "TwinCalibration:plant-1",
        "mvc-2",
    ));
    let mut twin_ok = base_conf_req(
        &twin_preds,
        ReleasePurpose::TwinCalibrationRun,
        &empty_known,
    );
    twin_ok.recipient_principal = "tenant-alpha-cal";
    twin_ok.recipient_tenant = Some(&tenant_alpha);
    twin_ok.recipient_compartment = Some("TwinCalibration:plant-1");
    evaluate_g_data_conf(&twin_ok).expect("TwinCalibration inside granted tenant must pass");

    let mut cross_tenant = base_conf_req(
        &twin_preds,
        ReleasePurpose::TwinCalibrationRun,
        &empty_known,
    );
    cross_tenant.recipient_principal = "tenant-beta-cal";
    cross_tenant.recipient_tenant = Some(&tenant_beta);
    cross_tenant.recipient_compartment = Some("TwinCalibration:plant-1");
    let err = evaluate_g_data_conf(&cross_tenant).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_460);
    assert_eq!(err.exit_code, 7);

    for public_escape in [
        ReleasePurpose::PublicExport,
        ReleasePurpose::PublicGenerator,
    ] {
        let mut esc = base_conf_req(&twin_preds, public_escape, &empty_known);
        esc.recipient_principal = "tenant-alpha-cal";
        esc.recipient_tenant = Some(&tenant_alpha);
        esc.recipient_compartment = Some("TwinCalibration:plant-1");
        let err = evaluate_g_data_conf(&esc).unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_460);
        assert_eq!(err.exit_code, 7);
    }
}

const PURPOSES: [ReleasePurpose; 7] = [
    ReleasePurpose::PublicExport,
    ReleasePurpose::PublicGenerator,
    ReleasePurpose::TenantInternalAnalysis,
    ReleasePurpose::TwinCalibrationRun,
    ReleasePurpose::CleanRoomReviewerValuation,
    ReleasePurpose::CommercialPricing,
    ReleasePurpose::ModelTraining,
];

/// INV-DATA-2, every combination: a tenant's calibration reaches only that tenant's own compartment and never the
/// public; deal-room material reaches only an admitted reviewer's valuation, while that very room is open.
#[test]
fn a_compartment_opens_only_for_its_own_reader() {
    let known = BTreeMap::new();
    let refusal = |req: &ConfCheckRequest<'_>| {
        let refused = evaluate_g_data_conf(req).err()?;
        Some((refused.code, refused.exit_code))
    };
    let twin = ConfidentialityPredicateSet::empty().with_artifact_predicate(tenant_pred(
        "tenant-a",
        "TwinCalibration",
        "mvc-2",
    ));
    let room =
        ConfidentialityPredicateSet::empty().with_artifact_predicate(dcr_pred("deal-1", "target"));
    for purpose in PURPOSES {
        let public = matches!(
            purpose,
            ReleasePurpose::PublicExport | ReleasePurpose::PublicGenerator
        );
        for tenant in [None, Some("tenant-a"), Some("tenant-b")] {
            for compartment in [None, Some("TwinCalibration"), Some("TenantOperatorOnly")] {
                let recipient = tenant.map(|id| TenantId::new(id).unwrap());
                let mut req = base_conf_req(&twin, purpose, &known);
                req.recipient_tenant = recipient.as_ref();
                req.recipient_compartment = compartment;
                let own = tenant == Some("tenant-a") && compartment == Some("TwinCalibration");
                let expected = (!own || public).then(|| (FQUARRY_REF_460.to_owned(), 7));
                assert_eq!(
                    refusal(&req),
                    expected,
                    "{purpose:?} {tenant:?} {compartment:?}"
                );
            }
        }
        for held in 0u8..32 {
            let [asked, counsel, active, admitted, same_room] =
                std::array::from_fn(|bit| held & (1 << bit) != 0);
            let admission = CleanRoomAdmission {
                clean_room_id: if same_room { "deal-1" } else { "deal-2" }.to_owned(),
                open_cap_4_enabled: counsel,
                active_not_withdrawn: active,
                admitted_reviewer_principals: admitted
                    .then(|| "public-recipient".to_owned())
                    .into_iter()
                    .collect(),
            };
            let mut req = base_conf_req(&room, purpose, &known);
            req.clean_room_admission = asked.then_some(&admission);
            let open = held == 31 && purpose == ReleasePurpose::CleanRoomReviewerValuation;
            let expected = (!open).then(|| (FQUARRY_REF_462.to_owned(), 7));
            assert_eq!(refusal(&req), expected, "{purpose:?} {held:05b}");
        }
    }
}

/// Provenance without any rival's signal, as inputs derived from inputs.
fn arb_clean_provenance() -> impl Strategy<Value = ProvenanceTag> {
    let input = prop_oneof![
        Just(ProvenanceTag::PublicAgencyRecord),
        (any::<bool>(), "[a-z-]{1,12}").prop_map(|(counterparty_also_competes, instrument_id)| {
            ProvenanceTag::OwnAuthorizedTransactionFact {
                counterparty_also_competes,
                instrument_id,
            }
        }),
    ];
    input.prop_recursive(3, 12, 3, |inputs| {
        prop::collection::vec(inputs, 0..4)
            .prop_map(|upstream_tags| ProvenanceTag::DerivedFrom { upstream_tags })
    })
}

fn arb_pred() -> impl Strategy<Value = ConfidentialityPredicate> {
    prop_oneof![
        Just(ca_pred("ca")),
        Just(toarc_pred("toarc")),
        Just(agency_supp_pred("W", "usgs")),
        Just(pii_pred("fmcsa")),
        Just(tenant_pred("tenant-a", "TenantOperatorOnly", "mvc-2")),
        Just(dcr_pred("deal-1", "target")),
    ]
}

fn arb_pred_set() -> impl Strategy<Value = ConfidentialityPredicateSet> {
    prop::collection::vec(arb_pred(), 0..6).prop_map(|items| {
        let mut s = ConfidentialityPredicateSet::empty();
        for p in items {
            s = s.with_artifact_predicate(p);
        }
        s
    })
}

fn arb_licence_set() -> impl Strategy<Value = LicenceSet> {
    prop::collection::vec(
        (
            prop_oneof![
                Just(LicenceTierKey::T1),
                Just(LicenceTierKey::T2),
                Just(LicenceTierKey::T3),
            ],
            "[a-z]{3,8}",
            prop_oneof![
                Just("CC-BY-4.0"),
                Just("Apache-2.0"),
                Just("CDLA-Permissive-2.0"),
                Just("OGL-Ontario"),
            ],
        ),
        0..5,
    )
    .prop_map(|items| {
        let mut set = LicenceSet::empty();
        for (k, src, lic_id) in items {
            set.tiers.insert(k);
            if k == LicenceTierKey::T2 {
                set.notices.push(NoticeEntry {
                    source_id: src.clone(),
                    record_licence_id: lic_id.to_owned(),
                    attribution_text: format!("Attribution for {src} ({lic_id})"),
                    terms_url: format!("https://example.org/{src}"),
                    change_note: None,
                });
            }
        }
        set.canonicalize_notices();
        set
    })
}

proptest! {
    /// Property (a): join is commutative, associative, and idempotent on both
    /// ConfidentialityPredicateSet and LicenceSet.
    #[test]
    fn prop_join_algebra_predicates_and_licences(
        a in arb_pred_set(),
        b in arb_pred_set(),
        c in arb_pred_set(),
        la in arb_licence_set(),
        lb in arb_licence_set(),
        lc in arb_licence_set(),
    ) {
        prop_assert_eq!(a.join(&b), b.join(&a));
        prop_assert_eq!(a.join(&b).join(&c), a.join(&b.join(&c)));
        prop_assert_eq!(a.join(&a), a.clone());

        prop_assert_eq!(la.join(&lb), lb.join(&la));
        prop_assert_eq!(la.join(&lb).join(&lc), la.join(&lb.join(&lc)));
        prop_assert_eq!(la.join(&la), la.clone());
    }

    /// Property (b): for every pair of predicate kinds, a release under both is refused exactly when one
    /// of them alone refuses it, and with the refusal of that one.
    #[test]
    fn prop_satisfying_one_predicate_never_discharges_another(
        purpose in prop::sample::select(vec![
            ReleasePurpose::PublicExport,
            ReleasePurpose::TenantInternalAnalysis,
            ReleasePurpose::CleanRoomReviewerValuation,
        ]),
        pii_stripped in any::<bool>(),
        own_tenant in any::<bool>(),
        admitted in any::<bool>(),
        operations in 1usize..=5,
        client_count in 1u64..=4,
        reporting_tonnage_count in 0u64..=3,
    ) {
        let kinds = [
            ca_pred("ca"),
            toarc_pred("toarc"),
            agency_supp_pred("W", "usgs"),
            pii_pred("fmcsa"),
            tenant_pred("tenant-a", "TenantOperatorOnly", "mvc-2"),
            dcr_pred("deal-1", "target"),
        ];
        let tenant = TenantId::new(if own_tenant { "tenant-a" } else { "tenant-b" }).unwrap();
        let admission = CleanRoomAdmission {
            clean_room_id: "deal-1".to_owned(),
            open_cap_4_enabled: true,
            active_not_withdrawn: true,
            admitted_reviewer_principals: BTreeSet::from(["public-recipient".to_owned()]),
        };
        let pits = ["op-1", "op-2", "op-3", "op-4", "op-5"];
        let cells = [op_cell("c", "s", &pits[..operations], 90)];
        let clients = [ToarcMunicipalCell {
            municipality: "Synthetic Township".to_owned(),
            client_count,
            reporting_tonnage_count,
        }];
        let known = BTreeMap::new();
        let refusal = |active: [&ConfidentialityPredicate; 2]| {
            let preds = ConfidentialityPredicateSet::empty()
                .with_artifact_predicate(active[0].clone())
                .with_artifact_predicate(active[1].clone());
            let mut req = base_conf_req(&preds, purpose, &known);
            req.recipient_tenant = Some(&tenant);
            req.recipient_compartment = Some("TenantOperatorOnly");
            req.pii_stripped_clean = pii_stripped;
            req.candidate_cells = &cells;
            req.toarc_cells = &clients;
            req.clean_room_admission = admitted.then_some(&admission);
            let refused = evaluate_g_data_conf(&req).err()?;
            Some((refused.code.clone(), refused.reason.clone()))
        };
        for one in &kinds {
            for other in &kinds {
                let alone = [refusal([one, one]), refusal([other, other])];
                let both = refusal([one, other]);
                prop_assert_eq!(both.is_some(), alone.iter().any(Option::is_some));
                prop_assert!(both.is_none() || alone.contains(&both), "{:?} of {:?}", both, alone);
            }
        }
    }

    /// Property (c): T4Banned is absorbing across any LicenceSet join.
    #[test]
    fn prop_t4_banned_is_absorbing(base in arb_licence_set()) {
        let mut t4 = LicenceSet::empty();
        t4.tiers.insert(LicenceTierKey::T4);
        let joined = base.join(&t4);
        prop_assert!(joined.tiers.contains(&LicenceTierKey::T4));
        let err = evaluate_g_data_lic(&LicenceCheckRequest {
            corpus_id: "prop-t4",
            source_ids: &["osm.landuse_quarry".to_owned()],
            licence_set: &joined,
            export_mode: ExportMode::DerivedClaimsOnly,
            artifact_class: "derived_claims",
            purpose: "public_analysis",
            recipient: "public",
            access_time: T_NOW,
            notice_bundle: None,
            verbatim_bytes: 0,
            max_t3_verbatim_bytes: 256,
            required_record_licences: &[],
        })
        .unwrap_err();
        prop_assert_eq!(err.code, FQUARRY_REF_251);
        prop_assert_eq!(err.exit_code, 7);
    }

    /// Property (d): among the totals of 1 to 20 operations, two whose difference is one operation are
    /// never both released, whichever came first, whatever their scopes are called and whatever else
    /// was released before.
    #[test]
    fn prop_ca_differencing_catches_any_isolated_operation(
        values in prop::collection::vec(0i128..=1_000_000i128, 1usize..=20usize),
        target in any::<prop::sample::Index>(),
        members in any::<u32>(),
        further in prop::collection::vec(any::<u32>(), 0..4),
        scopes in prop::collection::vec("[a-c]", 6),
        larger_first in any::<bool>(),
    ) {
        let target = 1u32 << target.index(values.len());
        let total = |number: usize, members: u32| {
            let counted = (0..values.len()).filter(|each| members & (1 << each) != 0);
            OperationAggregateCell {
                cell_id: format!("total-{number}"),
                scope_key: scopes[number].clone(),
                operation_ids: counted.clone().map(|each| format!("op-{each}")).collect(),
                total_value: counted.map(|each| values[each]).sum(),
            }
        };
        let (smaller, larger) = (total(0, members & !target), total(1, members | target));
        let (earlier, candidate) = if larger_first { (larger, smaller) } else { (smaller, larger) };
        let mut history: Vec<_> =
            further.iter().enumerate().map(|(number, members)| total(number + 2, *members)).collect();
        history.push(earlier);
        let preds = ConfidentialityPredicateSet::empty().with_artifact_predicate(ca_pred("ca"));
        let empty_known = BTreeMap::new();
        let mut req = base_conf_req(&preds, ReleasePurpose::PublicExport, &empty_known);
        req.prior_released_cells = &history;
        req.candidate_cells = std::slice::from_ref(&candidate);
        let err = evaluate_g_data_conf(&req).unwrap_err();
        prop_assert_eq!(err.code, FQUARRY_REF_252);
        prop_assert_eq!(err.exit_code, 7);
    }

    /// INV-P8: a rival's private signal is refused for every purpose, however deep it sits among derived inputs and
    /// whatever its column is called. The same inputs without it pass.
    #[test]
    fn prop_a_rivals_signal_is_refused_at_every_depth_and_under_every_name(
        inputs in prop::collection::vec(arb_clean_provenance(), 0..4),
        beside in prop::collection::vec(arb_clean_provenance(), 0..4),
        origin_ref in "[a-z_]{1,16}",
        place in any::<prop::sample::Index>(),
        purpose in prop::sample::select(PURPOSES.to_vec()),
    ) {
        let (preds, known) = (ConfidentialityPredicateSet::empty(), BTreeMap::new());
        let signal = beside.into_iter().fold(
            ProvenanceTag::NonPublicCompetitorSignal { origin_ref },
            |inner, other| ProvenanceTag::DerivedFrom { upstream_tags: vec![other, inner] },
        );
        let mut tainted = inputs.clone();
        tainted.insert(place.index(inputs.len() + 1), signal);

        let mut req = base_conf_req(&preds, purpose, &known);
        req.provenance_tags = &inputs;
        prop_assert!(evaluate_g_data_conf(&req).is_ok());
        req.provenance_tags = &tainted;
        let err = evaluate_g_data_conf(&req).unwrap_err();
        prop_assert_eq!(err.code, FQUARRY_REF_701);
        prop_assert_eq!(err.exit_code, 7);
    }

    /// Property (e): FMT-NOTICE-1 output is byte-identical across any input order of the same LicenceSet.
    #[test]
    fn prop_fmt_notice_1_order_invariant(
        (entries, shuffled) in
            prop::collection::vec(("[a-z]{3,6}", "[A-Z0-9-]{3,8}", "[a-z][a-z ]{4,19}"), 1..8)
                .prop_flat_map(|entries| (Just(entries.clone()), Just(entries).prop_shuffle())),
    ) {
        let build = |entries: &[(String, String, String)]| {
            let mut set = LicenceSet::empty();
            set.tiers.insert(LicenceTierKey::T2);
            set.notices.extend(entries.iter().map(|(src, lic, txt)| NoticeEntry {
                source_id: src.clone(),
                record_licence_id: lic.clone(),
                attribution_text: txt.clone(),
                terms_url: format!("https://example.org/{src}"),
                change_note: None,
            }));
            NoticeBundle::build("prop-notice", "public", &set).unwrap()
        };
        let (b1, b2) = (build(&entries), build(&shuffled));
        prop_assert_eq!(&b1.notice_txt, &b2.notice_txt);
        prop_assert_eq!(&b1.attribution_map_json, &b2.attribution_map_json);
        prop_assert_eq!(b1.bundle_digest, b2.bundle_digest);
    }
}

#[test]
fn planted_negatives_defect2_scoped_predicates_and_rref_linear_differencing() {
    let empty_known = BTreeMap::new();

    // 2(a) Predicates hidden ONLY inside `scoped_predicates` (empty `artifact_summary`) MUST be
    //      enforced with their exact owner refusal code (`460`, `462`, `265`, `252`).
    let mut scoped_twin = ConfidentialityPredicateSet::empty();
    scoped_twin
        .scoped_predicates
        .entry(ColumnOrRecordLocator("col:yield_curve".into()))
        .or_default()
        .insert(tenant_pred("tenant-a", "TwinCalibration:site-1", "mvc-2"));
    let req_twin = base_conf_req(&scoped_twin, ReleasePurpose::PublicExport, &empty_known);
    assert_eq!(
        evaluate_g_data_conf(&req_twin).unwrap_err().code,
        FQUARRY_REF_460
    );

    let mut scoped_dcr = ConfidentialityPredicateSet::empty();
    scoped_dcr
        .scoped_predicates
        .entry(ColumnOrRecordLocator("col:target_ebitda".into()))
        .or_default()
        .insert(dcr_pred("deal-99", "target"));
    let req_dcr = base_conf_req(&scoped_dcr, ReleasePurpose::PublicExport, &empty_known);
    assert_eq!(
        evaluate_g_data_conf(&req_dcr).unwrap_err().code,
        FQUARRY_REF_462
    );

    let mut scoped_pii = ConfidentialityPredicateSet::empty();
    scoped_pii
        .scoped_predicates
        .entry(ColumnOrRecordLocator("col:phone".into()))
        .or_default()
        .insert(pii_pred("fmcsa"));
    let req_pii = base_conf_req(&scoped_pii, ReleasePurpose::PublicExport, &empty_known);
    assert_eq!(
        evaluate_g_data_conf(&req_pii).unwrap_err().code,
        "FQUARRY-REF-265"
    );

    // Even when `pii_stripped_clean == true`, inconsistent `scoped_predicates ⊄ artifact_summary`
    // MUST fail closed (`FQUARRY-REF-252`).
    let mut req_pii_clean = base_conf_req(&scoped_pii, ReleasePurpose::PublicExport, &empty_known);
    req_pii_clean.pii_stripped_clean = true;
    assert_eq!(
        evaluate_g_data_conf(&req_pii_clean).unwrap_err().code,
        FQUARRY_REF_252
    );

    // 2(b) Exact rational RREF linear differencing:
    // Case 1: Non-nested U={1..7}, A={1,2,3,4}, B={4,5,6,7} -> op4 = A + B - U -> REF-252!
    let ca_preds = ConfidentialityPredicateSet::empty().with_artifact_predicate(ca_pred("ca.dmr"));
    let prior_non_nested = [
        op_cell(
            "U",
            "ca-county-1",
            &["op1", "op2", "op3", "op4", "op5", "op6", "op7"],
            700,
        ),
        op_cell("A", "ca-county-1", &["op1", "op2", "op3", "op4"], 400),
    ];
    let cand_non_nested = [op_cell(
        "B",
        "ca-county-1",
        &["op4", "op5", "op6", "op7"],
        400,
    )];
    let mut r_nn = base_conf_req(&ca_preds, ReleasePurpose::PublicExport, &empty_known);
    r_nn.prior_released_cells = &prior_non_nested;
    r_nn.candidate_cells = &cand_non_nested;
    let err_nn = evaluate_g_data_conf(&r_nn).unwrap_err();
    assert_eq!(err_nn.code, FQUARRY_REF_252);
    assert_eq!(err_nn.exit_code, 7);
    assert!(
        err_nn.message.contains("op4"),
        "expected op4: {}",
        err_nn.message
    );

    // Case 2: 3-cell rational combination A={1,2,3}, B={1,4,5}, C={2,3,4,5} -> op1 = (A+B-C)/2 -> REF-252!
    let prior_3cell = [
        op_cell("A", "ca-county-2", &["op1", "op2", "op3"], 100),
        op_cell("B", "ca-county-2", &["op1", "op4", "op5"], 120),
    ];
    let cand_3cell = [op_cell(
        "C",
        "ca-county-2",
        &["op2", "op3", "op4", "op5"],
        160,
    )];
    let mut r_3c = base_conf_req(&ca_preds, ReleasePurpose::PublicExport, &empty_known);
    r_3c.prior_released_cells = &prior_3cell;
    r_3c.candidate_cells = &cand_3cell;
    let err_3c = evaluate_g_data_conf(&r_3c).unwrap_err();
    assert_eq!(err_3c.code, FQUARRY_REF_252);
    assert!(
        err_3c.message.contains("op1"),
        "expected op1: {}",
        err_3c.message
    );

    // Case 3: Safe 2-cell overlap A={1,2,3,4}, B={3,4,5,6} (rank 2 over 6 ops, no e_k in rowspace) passes!
    let prior_safe = [op_cell(
        "A",
        "ca-county-3",
        &["op1", "op2", "op3", "op4"],
        400,
    )];
    let cand_safe = [op_cell(
        "B",
        "ca-county-3",
        &["op3", "op4", "op5", "op6"],
        400,
    )];
    let mut r_safe = base_conf_req(&ca_preds, ReleasePurpose::PublicExport, &empty_known);
    r_safe.prior_released_cells = &prior_safe;
    r_safe.candidate_cells = &cand_safe;
    evaluate_g_data_conf(&r_safe).expect("non-recoverable overlap must pass");

    // Case 4: Budget overflow (>128 unknown ops in one scope) fails closed with REF-252!
    let big_ops: BTreeSet<String> = (0..135).map(|i| format!("op-{i:03}")).collect();
    let cand_big = [OperationAggregateCell {
        cell_id: "oversized".into(),
        scope_key: "ca-county-big".into(),
        operation_ids: big_ops,
        total_value: 100_000,
    }];
    let mut r_big = base_conf_req(&ca_preds, ReleasePurpose::PublicExport, &empty_known);
    r_big.candidate_cells = &cand_big;
    let err_big = evaluate_g_data_conf(&r_big).unwrap_err();
    assert_eq!(err_big.code, FQUARRY_REF_252);
    assert_eq!(err_big.reason, "ca_prc_2207g_differencing_budget_exceeded");
}

/// Totals that share operations are compared whatever their scopes are called: a state's total less its
/// county's gives away the only operation elsewhere (INV-DATA-2, nested releases).
#[test]
fn a_county_total_is_subtracted_from_its_states_total() {
    let preds = ConfidentialityPredicateSet::empty().with_artifact_predicate(ca_pred("ca.dmr"));
    let known = BTreeMap::new();
    let refusal = |earlier: &OperationAggregateCell, candidate: &OperationAggregateCell| {
        let mut req = base_conf_req(&preds, ReleasePurpose::PublicExport, &known);
        req.prior_released_cells = std::slice::from_ref(earlier);
        req.candidate_cells = std::slice::from_ref(candidate);
        let refused = evaluate_g_data_conf(&req).err()?;
        assert_eq!(
            (refused.code.as_str(), refused.exit_code),
            (FQUARRY_REF_252, 7)
        );
        assert_eq!(refused.reason, "ca_prc_2207g_linear_differencing_recovery");
        Some(refused.message.to_string())
    };
    let county = op_cell("c", "county", &["op-1", "op-2", "op-3"], 90);
    let state = op_cell("s", "state", &["op-1", "op-2", "op-3", "op-4"], 130);
    for (earlier, candidate) in [(&county, &state), (&state, &county)] {
        let message = refusal(earlier, candidate).expect("must refuse");
        assert!(message.contains("`county` and `state`"), "{message}");
        assert!(message.ends_with("`op-4`"), "{message}");
    }

    // The rest of a larger state is three operations, and another county shares none.
    let rest = ["op-1", "op-2", "op-3", "op-4", "op-5", "op-6"];
    assert_eq!(refusal(&county, &op_cell("s", "state", &rest, 190)), None);
    let other = op_cell("o", "county", &["op-7", "op-8", "op-9"], 60);
    assert_eq!(refusal(&county, &other), None);
}

/// A table over `cells` whose lines are `(printed or withheld cells, printed total)`. `0` stands for a
/// withheld cell, since no table here prints a zero.
fn table(id: &str, rows: &[(&[u64], u64)], col_totals: &[u64]) -> PublishedTable {
    let printed = |value: &u64| (*value != 0).then_some(*value);
    PublishedTable {
        table_id: id.to_owned(),
        cells: rows
            .iter()
            .map(|(cells, _)| cells.iter().map(printed).collect())
            .collect(),
        row_totals: rows.iter().map(|(_, total)| Some(*total)).collect(),
        col_totals: col_totals.iter().map(|total| Some(*total)).collect(),
        sums: Vec::new(),
    }
}

/// The reason and the text with which the release of `candidate` after `prior` is refused.
fn table_refusal(prior: &[PublishedTable], candidate: &PublishedTable) -> Option<(String, String)> {
    let (preds, known) = (ConfidentialityPredicateSet::empty(), BTreeMap::new());
    let mut req = base_conf_req(&preds, ReleasePurpose::PublicExport, &known);
    req.prior_released_tables = prior;
    req.candidate_tables = std::slice::from_ref(candidate);
    let err = evaluate_g_data_conf(&req).err()?;
    assert_eq!((err.code.as_str(), err.exit_code), (FQUARRY_REF_252, 7));
    Some((err.reason.clone(), err.message.to_string()))
}

#[test]
fn a_table_that_gives_a_withheld_cell_away_is_not_released() {
    let exposed = |cell: &str, refusal: Option<(String, String)>| {
        let (reason, message) = refusal.expect("must refuse");
        assert_eq!(reason, "withheld_cell_exposed", "{message}");
        assert!(message.contains(cell), "{message}");
        message
    };

    // Every line of the 4 by 4 table withholds at least two cells: 31 42 57 | 63 24 | 71 35 | 46 88.
    // The first two columns without row 1 leave 73 for row 0, whose three withheld cells sum to 130.
    let four_by_four = table(
        "production",
        &[
            (&[0, 0, 0, 5], 135),
            (&[0, 0, 8, 9], 104),
            (&[1, 2, 0, 0], 109),
            (&[3, 4, 0, 0], 141),
        ],
        &[98, 72, 182, 137],
    );
    let message = exposed("row 0, column 2", table_refusal(&[], &four_by_four));
    for number in ["57", "130", "73", "135", "182"] {
        assert!(!message.contains(number), "{message} names {number}");
    }

    // Withheld: 86 6 22 18 | 4 4 8 12. The line totals leave 62 to 90 for the first cell. An earlier
    // release said that the first two cells sum to 92, and the second is at most 10: now 82 to 90.
    let wide = table("sales", &[(&[0; 4], 132), (&[0; 4], 28)], &[90, 10, 30, 30]);
    assert_eq!(table_refusal(&[], &wide), None);
    let earlier = PublishedTable {
        row_totals: vec![None; 2],
        col_totals: vec![None; 4],
        sums: vec![PrintedSum {
            cells: vec![(0, 0), (0, 1)],
            total: 92,
        }],
        ..wide.clone()
    };
    assert_eq!(table_refusal(&[], &earlier), None);
    exposed(
        "row 0, column 0",
        table_refusal(std::slice::from_ref(&earlier), &wide),
    );
    let elsewhere = PublishedTable {
        table_id: "sales of another year".to_owned(),
        ..earlier
    };
    assert_eq!(table_refusal(&[elsewhere], &wide), None);

    // Two editions of a table: 41 59 | 62 38 withheld is safe, until another edition prints one of them.
    let rows: [(&[u64], u64); 3] = [(&[0, 0, 5], 105), (&[0, 0, 7], 107), (&[3, 4, 6], 13)];
    let safe = table("stocks", &rows, &[106, 101, 18]);
    assert_eq!(table_refusal(&[], &safe), None);
    assert_eq!(table_refusal(std::slice::from_ref(&safe), &safe), None);
    let mut second = safe.clone();
    second.cells[1][0] = Some(62);
    exposed(
        "row 1, column 0",
        table_refusal(std::slice::from_ref(&safe), &second),
    );

    // A table that withholds nothing gives nothing away, even if its totals are rounded or revised.
    let rounded = table("prices", &[(&[1, 2], 4), (&[3, 4], 7)], &[4, 6]);
    let mut revised = rounded.clone();
    revised.cells[0][0] = Some(2);
    assert_eq!(table_refusal(&[revised], &rounded), None);
}

#[test]
fn a_table_that_cannot_be_audited_is_not_released() {
    let unaudited = |refusal: Option<(String, String)>| {
        let (reason, message) = refusal.expect("must refuse");
        assert_eq!(reason, "withheld_cells_not_auditable", "{message}");
    };

    // Three ways: 2 mines by 2 products by 2 years, laid out with columns (product, year). The sums
    // over years nest in a mine's row, and the sums over products cross them.
    let mut three_way = table("cube", &[(&[0; 4], 50), (&[0; 4], 90)], &[32, 34, 36, 38]);
    for (cells, total) in [
        ([(0, 0), (0, 1)], 23),
        ([(0, 2), (0, 3)], 27),
        ([(1, 0), (1, 1)], 43),
        ([(1, 2), (1, 3)], 47),
        ([(0, 0), (0, 2)], 24),
        ([(0, 1), (0, 3)], 26),
        ([(1, 0), (1, 2)], 44),
        ([(1, 1), (1, 3)], 46),
    ] {
        let cells = cells.to_vec();
        three_way.sums.push(PrintedSum { cells, total });
    }
    unaudited(table_refusal(&[], &three_way));

    // Totals that no assignment meets, a line that is too short, and two editions of different shape.
    let rounded = table("rounded", &[(&[0, 0], 10), (&[0, 0], 10)], &[9, 12]);
    unaudited(table_refusal(&[], &rounded));
    let mut short = table("short", &[(&[0, 0], 10), (&[0, 0], 10)], &[10, 10]);
    short.cells[1].pop();
    unaudited(table_refusal(&[], &short));
    let square = table("shape", &[(&[0, 0], 10), (&[0, 0], 10)], &[10, 10]);
    let line = table("shape", &[(&[0, 0], 20)], &[10, 10]);
    unaudited(table_refusal(&[square], &line));
}

#[test]
fn planted_negatives_defect3_licence_set_t3_cap_boundaries_grants_and_empty_t2_notice() {
    // 3(a) T3 `max_verbatim_bytes` is preserved on `LicenceSet` (monotone min under join) so
    //      caller passing `max_t3_verbatim_bytes: usize::MAX` cannot bypass a 128-byte cap.
    let grant_cgs = sample_grant("ca.cgs", "derived_claims", "public_analysis", "public");
    let grant_pa = sample_grant("pa.dep_im", "derived_claims", "public_analysis", "public");
    let set_cgs = LicenceSet::try_from_source(
        "ca.cgs",
        &LicenceTier::T3IsolatedOrFactsOnly {
            boundary: IsolationBoundary::FactsOnlyNoRawExport,
            max_verbatim_bytes: 128,
        },
        "https://www.conservation.ca.gov/cgs",
        vec![grant_cgs],
        None,
    )
    .unwrap();
    let set_pa = LicenceSet::try_from_source(
        "pa.dep_im",
        &LicenceTier::T3IsolatedOrFactsOnly {
            boundary: IsolationBoundary::FactsOnlyNoRawExport,
            max_verbatim_bytes: 256,
        },
        "https://files.dep.state.pa.us/",
        vec![grant_pa],
        None,
    )
    .unwrap();
    let joined = set_pa.join(&set_cgs);
    assert_eq!(joined.min_t3_max_verbatim_bytes, Some(128));
    let err = evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "cgs-cap-test",
        source_ids: &["pa.dep_im".into(), "ca.cgs".into()],
        licence_set: &joined,
        export_mode: ExportMode::DerivedClaimsOnly,
        artifact_class: "derived_claims",
        purpose: "public_analysis",
        recipient: "public",
        access_time: T_NOW,
        notice_bundle: None,
        verbatim_bytes: 129,
        max_t3_verbatim_bytes: usize::MAX,
        required_record_licences: &[],
    })
    .unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_264);
    assert_eq!(err.reason, "t3_verbatim_cap_exceeded");

    // 3(b) T3 `SubprocessOnly` and `OracleLaneTransferred` boundaries refuse export with REF-264.
    for boundary in [
        IsolationBoundary::SubprocessOnly,
        IsolationBoundary::OracleLaneTransferred,
    ] {
        let g = sample_grant("t3.isolated", "derived_claims", "public_analysis", "public");
        let s = LicenceSet::try_from_source(
            "t3.isolated",
            &LicenceTier::T3IsolatedOrFactsOnly {
                boundary,
                max_verbatim_bytes: 256,
            },
            "https://example.org/terms",
            vec![g],
            None,
        )
        .unwrap();
        let err = evaluate_g_data_lic(&LicenceCheckRequest {
            corpus_id: "iso-test",
            source_ids: &["t3.isolated".into()],
            licence_set: &s,
            export_mode: ExportMode::DerivedClaimsOnly,
            artifact_class: "derived_claims",
            purpose: "public_analysis",
            recipient: "public",
            access_time: T_NOW,
            notice_bundle: None,
            verbatim_bytes: 0,
            max_t3_verbatim_bytes: 256,
            required_record_licences: &[],
        })
        .unwrap_err();
        assert_eq!(err.code, FQUARRY_REF_264);
    }

    // 3(c) Empty `source_ids` refuses REF-253 instead of skipping grant verification.
    let t1_set = LicenceSet::try_from_source(
        "msha.mines",
        &LicenceTier::T1PublicDomain,
        "https://arlweb.msha.gov/",
        vec![],
        None,
    )
    .unwrap();
    let err_empty = evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "empty-sources",
        source_ids: &[],
        licence_set: &t1_set,
        export_mode: ExportMode::DerivedClaimsOnly,
        artifact_class: "derived_claims",
        purpose: "public_analysis",
        recipient: "public",
        access_time: T_NOW,
        notice_bundle: None,
        verbatim_bytes: 0,
        max_t3_verbatim_bytes: 256,
        required_record_licences: &[],
    })
    .unwrap_err();
    assert_eq!(err_empty.code, FQUARRY_REF_253);
    assert_eq!(err_empty.reason, "empty_source_ids");

    // 3(d) Invalid/all-zero `SourceGrantRef.terms_sha256` or empty `grant_id` fails `covers`.
    for bad_sha in [String::new(), "not-hex".to_owned(), "0".repeat(64)] {
        let mut g = sample_grant("msha.mines", "derived_claims", "public_analysis", "public");
        g.terms_sha256 = bad_sha;
        assert!(!g.covers(
            "msha.mines",
            "derived_claims",
            "public_analysis",
            "public",
            T_NOW
        ));
    }
    let mut empty_id_grant =
        sample_grant("msha.mines", "derived_claims", "public_analysis", "public");
    empty_id_grant.grant_id = "   ".to_owned();
    assert!(!empty_id_grant.covers(
        "msha.mines",
        "derived_claims",
        "public_analysis",
        "public",
        T_NOW
    ));

    // 3(e) T2 `LicenceSet` with 0-entry `NoticeBundle` refuses REF-253.
    let mut t2_no_notices = LicenceSet::empty();
    t2_no_notices.tiers.insert(LicenceTierKey::T2);
    t2_no_notices.grants.insert(sample_grant(
        "ca.dmr_mines",
        "derived_claims",
        "public_analysis",
        "public",
    ));
    assert_eq!(
        NoticeBundle::build("t2-empty", "public", &t2_no_notices)
            .unwrap_err()
            .code,
        FQUARRY_REF_253
    );
    let empty_bundle = NoticeBundle::build("t2-empty", "public", &LicenceSet::empty()).unwrap();
    let err_t2_empty = evaluate_g_data_lic(&LicenceCheckRequest {
        corpus_id: "t2-empty",
        source_ids: &["ca.dmr_mines".into()],
        licence_set: &t2_no_notices,
        export_mode: ExportMode::DerivedClaimsOnly,
        artifact_class: "derived_claims",
        purpose: "public_analysis",
        recipient: "public",
        access_time: T_NOW,
        notice_bundle: Some(&empty_bundle),
        verbatim_bytes: 0,
        max_t3_verbatim_bytes: 256,
        required_record_licences: &[],
    })
    .unwrap_err();
    assert_eq!(err_t2_empty.code, FQUARRY_REF_253);
}

#[test]
fn planted_negatives_defect4_sources_t1_bypasses_and_admitted_snapshots() {
    // 4(a) `.rule_` in source_id and `?ref=ecfr.gov` in query string NEVER grant T1 exemption.
    assert!(is_private_or_nonfederal_source(
        "sec.edgar.rule_fake10k",
        "https://www.sec.gov/Archives/edgar/data/1/10k.htm",
        "SEC / private filers",
    ));
    assert!(is_private_or_nonfederal_source(
        "sec.edgar.ex96",
        "https://www.sec.gov/Archives/edgar/data/1/10k.htm?ref=ecfr.gov",
        "SEC",
    ));
    // 4(b) `data.sec.gov` companyfacts without `sec.edgar` prefix is STILL private/non-federal!
    assert!(is_private_or_nonfederal_source(
        "issuer.xbrl_facts",
        "https://data.sec.gov/api/xbrl/companyfacts/CIK0000123456.json",
        "U.S. SEC",
    ));
    // Exact host `www.ecfr.gov` remains federal regulation text.
    assert!(!is_private_or_nonfederal_source(
        "sec.edgar.rule_1304",
        "https://www.ecfr.gov/current/title-17/section-229.1304",
        "Office of the Federal Register (eCFR)",
    ));

    // Reject planted `data.sec.gov` T1PublicDomain row in TOML decode.
    let bad_sec_toml = format!(
        "{SOURCES_TOML}\n\
[[sources]]\n\
source_id = \"issuer.xbrl_rule_bypass\"\n\
display_group = \"sec.edgar_agg\"\n\
canonical_url = \"https://data.sec.gov/api/xbrl/companyfacts/CIK0001.json?ref=ecfr.gov\"\n\
publisher = \"U.S. SEC\"\n\
terms_url = \"https://www.sec.gov/os/accessing-edgar-data\"\n\
dialect_id = \"sec_edgar_json_v1\"\n\
cadence = \"Nightly\"\n\
licence = {{ tier = \"T1PublicDomain\" }}\n\
expected_status = \"Live\"\n\
health_body_canary = \"sec_edgar_valid\"\n"
    );
    let err = decode_sources_registry_strict(&bad_sec_toml).unwrap_err();
    assert_eq!(err.code, FQUARRY_REF_264);
    assert_eq!(err.exit_code, 7);

    // 4(c) `admitted_snapshots` validation catches unknown source_id, zero digest, and tier downgrade.
    let (mut reg, _) = decode_sources_registry_strict(SOURCES_TOML).unwrap();
    let base_snap = DataSourceRecord {
        source_id: "msha.mines".into(),
        canonical_url: "https://arlweb.msha.gov/OpenGovernmentData/DataSets/Mines.zip".into(),
        publisher: "USDOL MSHA".into(),
        snapshot_receipt: WireDigest::parse_hex(&"c".repeat(64)).unwrap(),
        valid_range: HalfOpenInterval::new(PosixNanos(T_START), PosixNanos(T_END)).unwrap(),
        first_available: AvailabilityBound::Witnessed {
            at: T_NOW,
            witness: WitnessRef::new("wit.m0.msha").unwrap(),
        },
        retrieved_utc: T_NOW,
        content_sha256: [0x11; 32],
        terms_url: "https://arlweb.msha.gov/OpenGovernmentData/OGIMSHA.asp".into(),
        terms_sha256: [0x22; 32],
        vintage_tag: "2026-11-30".into(),
        is_observation: true,
        observation_class: SourceObservationClass::PublisherSeries,
        measurement_lineage: vec![MeasurementLineage {
            field: MeasurementNodeRef("msha.mines:2026".into()),
            measurement_group: None,
            edges: vec![LineageEdge {
                target: MeasurementNodeRef("msha.mines:raw".into()),
                role: LineageRole::MetadataOnly,
                witness: None,
            }],
            residual_witness: None,
            ancestry_complete: true,
        }],
        unit_native: UnitBasisSpec::Hours,
        licence: LicenceTier::T1PublicDomain,
        grants: vec![],
        confidentiality: ConfidentialityPredicateSet::empty(),
        dialect_id: "msha_pipe_zip_v1".into(),
        health_body_canary: "msha_mine_id_latin1_pipe".into(),
    };

    // Valid snapshot passes round-trip through TOML decode!
    reg.admitted_snapshots = vec![base_snap.clone()];
    let valid_toml = toml::to_string(&reg).unwrap();
    decode_sources_registry_strict(&valid_toml).expect("valid admitted_snapshot must pass");

    // Unregistered snapshot source_id -> REF-252.
    let mut bad_unknown = reg.clone();
    bad_unknown.admitted_snapshots[0].source_id = "unregistered.ghost".into();
    let err_u =
        decode_sources_registry_strict(&toml::to_string(&bad_unknown).unwrap()).unwrap_err();
    assert_eq!(err_u.code, FQUARRY_REF_252);

    // Zero content_sha256 -> REF-253.
    let mut bad_zero = reg.clone();
    bad_zero.admitted_snapshots[0].content_sha256 = [0u8; 32];
    let err_z = decode_sources_registry_strict(&toml::to_string(&bad_zero).unwrap()).unwrap_err();
    assert_eq!(err_z.code, FQUARRY_REF_253);

    // Snapshot downgrading T3 catalog source (`sec.edgar`) to T1 -> REF-252.
    let mut bad_tier = reg.clone();
    bad_tier.admitted_snapshots[0].source_id = "sec.edgar".into();
    bad_tier.admitted_snapshots[0].canonical_url =
        "https://www.sec.gov/Archives/edgar/data/".into();
    let err_t = decode_sources_registry_strict(&toml::to_string(&bad_tier).unwrap()).unwrap_err();
    assert_eq!(err_t.code, FQUARRY_REF_252);

    // Snapshot hiding predicate in `scoped_predicates` absent from `artifact_summary` -> REF-252.
    let mut bad_scoped: SourcesRegistryFile = reg;
    bad_scoped.admitted_snapshots[0]
        .confidentiality
        .scoped_predicates
        .entry(ColumnOrRecordLocator("col:secret".into()))
        .or_default()
        .insert(pii_pred("msha"));
    let err_s = decode_sources_registry_strict(&toml::to_string(&bad_scoped).unwrap()).unwrap_err();
    assert_eq!(err_s.code, FQUARRY_REF_252);
}
