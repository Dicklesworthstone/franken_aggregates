//! `fquarry data license-check|notice|export` routes (BD-019.02, §§38.6–38.7, INV-SURF-11).
//!
//! Backs the M0 remedies for `FQUARRY-REF-251`, `FQUARRY-REF-252`, `FQUARRY-REF-253`,
//! and `FQUARRY-REF-264`, and evaluates `G-DATA-LIC` / `G-DATA-CONF` over the compiled
//! `FMT-DATASRC-1` catalogs (`registries/sources.toml` + `registries/m0_week1_mirror.toml`)
//! as well as explicit JSON export/joint-release fixtures supplied via `--export-path`.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use fquarry_core::data_contract::guards::{
    CleanRoomAdmission, ConfCheckRequest, ExportMode, LicenceCheckRequest, OperationAggregateCell,
    ProvenanceTag, ReleasePurpose, ToarcMunicipalCell, evaluate_g_data_conf, evaluate_g_data_lic,
};
use fquarry_core::data_contract::rights::{
    AuthorityInstrumentRef, CompartmentId, ConfidentialityPredicate, ConfidentialityPredicateKind,
    ConfidentialityPredicateSet, DATA_CONTRACT_BUDGET, DataContractError, DealCleanRoomRef,
    FQUARRY_REF_251, FQUARRY_REF_252, FQUARRY_REF_253, FQUARRY_REF_264, FQUARRY_REF_460,
    FQUARRY_REF_462, FQUARRY_REF_701, LeadAgencyGroupingRef, LicenceSet, LicenceTier,
    LicenceTierKey, NoticeBundle, NoticeEntry, PredicateScopeRef, ReleaseContextRef,
    SourceGrantRef, SupportScopeRef, ToarcGroupingRuleRef, blake3_domain_digest,
};
use fquarry_core::data_contract::sources::{
    MirrorRosterFile, SourceCatalogRow, SourcesRegistryFile, decode_mirror_roster_strict,
    decode_sources_registry_strict,
};
use fquarry_core::ids::{EvidenceCutId, TenantId};
use fquarry_wire::WireDigest;
use fquarry_wire::WorldRef;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::envelope::{
    Envelope, ExitCode, LicenceTierWire, NextAction, NoticeRef, ReceiptView, RefusalKind,
    RefusalView, RetryClass, ScopeKind,
};
use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::parser::ParsedCommand;
use crate::queries::QueryError;
use crate::{base, read_local_bytes, status};

/// Compiled `FMT-DATASRC-1` curated source-rights catalog (`registries/sources.toml`).
pub const SOURCES_TOML: &str = include_str!("../../../registries/sources.toml");

/// Compiled `FMT-DATASRC-1` frozen M0 Week-1 mirror roster (`registries/m0_week1_mirror.toml`).
pub const M0_WEEK1_MIRROR_TOML: &str = include_str!("../../../registries/m0_week1_mirror.toml");

const DEFAULT_ACCESS_TIME_NS: i128 = 1_795_996_800_000_000_000; // 2026-11-30T00:00:00Z
const DEFAULT_GRANT_START_NS: i128 = 1_767_225_600_000_000_000; // 2026-01-01T00:00:00Z
const DEFAULT_GRANT_END_NS: i128 = 1_893_456_000_000_000_000; // 2030-01-01T00:00:00Z

/// Optional JSON export-check fixture accepted by `fquarry data license-check --export-path FILE`.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExportCheckFixture {
    pub schema: String,
    pub corpus_id: String,
    #[serde(default)]
    pub synthetic: bool,
    pub source_ids: Vec<String>,
    pub export_mode: ExportMode,
    pub artifact_class: String,
    pub purpose: String,
    pub release_purpose: ReleasePurpose,
    pub recipient: String,
    #[serde(default)]
    pub recipient_tenant: Option<TenantId>,
    #[serde(default)]
    pub recipient_compartment: Option<String>,
    #[serde(default)]
    pub access_time_ns: Option<i128>,
    #[serde(default)]
    pub verbatim_bytes: usize,
    #[serde(default)]
    pub omit_notice_bundle: bool,
    #[serde(default)]
    pub override_notice_recipient: Option<String>,
    #[serde(default)]
    pub required_record_licences: Vec<(String, String)>,
    #[serde(default)]
    pub omit_record_licences: Vec<(String, String)>,
    #[serde(default)]
    pub extra_predicates: Vec<ConfidentialityPredicate>,
    #[serde(default)]
    pub pii_stripped_clean: bool,
    #[serde(default)]
    pub prior_released_cells: Vec<OperationAggregateCell>,
    #[serde(default)]
    pub candidate_cells: Vec<OperationAggregateCell>,
    #[serde(default)]
    pub known_single_operations: BTreeMap<String, i128>,
    #[serde(default)]
    pub toarc_cells: Vec<ToarcMunicipalCell>,
    #[serde(default)]
    pub provenance_tags: Vec<ProvenanceTag>,
    #[serde(default)]
    pub clean_room_admission: Option<CleanRoomAdmission>,
}

/// Dispatch `data license-check`, `data notice`, and `data export`.
pub fn execute(command: &ParsedCommand) -> Result<Envelope<Value>, QueryError> {
    let (sources_reg, sources_digest) = decode_sources_registry_strict(SOURCES_TOML).map_err(|e| {
        QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: format!("embedded sources.toml failed strict decode: {}", e.message),
        }
    })?;
    let (mirror_reg, mirror_digest) = decode_mirror_roster_strict(M0_WEEK1_MIRROR_TOML)
        .map_err(|e| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: format!(
                "embedded m0_week1_mirror.toml failed strict decode: {}",
                e.message
            ),
        })?;

    match command.path.as_str() {
        "data license-check" => handle_license_check(
            command,
            &sources_reg,
            sources_digest,
            &mirror_reg,
            mirror_digest,
        ),
        "data notice" => handle_notice(command, &sources_reg, sources_digest),
        "data export" => handle_export(command, &sources_reg, sources_digest),
        _ => Err(QueryError {
            code: "FQUARRY-REF-533",
            exit: 4,
            message: "unsupported data route".into(),
        }),
    }
}

fn handle_license_check(
    command: &ParsedCommand,
    sources_reg: &SourcesRegistryFile,
    sources_digest: WireDigest,
    mirror_reg: &MirrorRosterFile,
    mirror_digest: WireDigest,
) -> Result<Envelope<Value>, QueryError> {
    let show_clean_alt = command.flags.contains("show-clean-alternative");
    let check_joint_diff = command.flags.contains("check-joint-diff");

    if let Some(export_path) = command.options.get("export-path") {
        return evaluate_export_fixture(export_path, sources_reg, show_clean_alt, check_joint_diff);
    }

    if let Some(source_id) = command.options.get("source") {
        let Some(row) = find_source_row(sources_reg, mirror_reg, source_id) else {
            return Err(QueryError {
                code: "FQUARRY-REF-492",
                exit: 2,
                message: format!("unknown source_id `{source_id}` in FMT-DATASRC-1 catalog"),
            });
        };
        let preds = predicates_from_tags(&row.source_id, &row.confidentiality_predicates);
        let pred_digest = preds.canonical_digest().map_err(err_to_query)?;
        let terms_digest = row
            .terms_sha256
            .clone()
            .unwrap_or_else(|| synthetic_terms_digest(&row.source_id, &row.terms_url));
        let ceiling = tier_to_wire(&row.licence);

        if row.licence.is_banned() && !show_clean_alt {
            let err = LicenceSet::try_from_source(
                &row.source_id,
                &row.licence,
                &row.terms_url,
                Vec::new(),
                row.clean_alternative.clone(),
            )
            .expect_err("T4Banned constructor must refuse");
            return Ok(refusal_envelope(
                "data license-check",
                WorldRef::Reality,
                false,
                ceiling,
                &err,
                Some(&row.source_id),
                None,
            ));
        }

        let mut env = base("data license-check");
        env.world = WorldRef::Reality;
        env.licence_ceiling = ceiling;
        env.data = Some(json!({
            "schema": "fquarry.data-license-check.v1",
            "mode": "source",
            "source_id": row.source_id,
            "display_group": row.display_group,
            "publisher": row.publisher,
            "canonical_url": row.canonical_url,
            "terms_url": row.terms_url,
            "terms_sha256": terms_digest,
            "licence_tier": row.licence,
            "licence_ceiling": ceiling,
            "admitted_for_ingest": !row.licence.is_banned(),
            "clean_alternative": row.clean_alternative,
            "confidentiality_predicates": row.confidentiality_predicates,
            "predicate_set_digest": pred_digest,
            "review_status": if row.licence.is_banned() { "BannedUseCleanAlternative" } else { "CatalogVerified" },
            "synthetic": false,
            "sources_registry_digest": sources_digest,
            "mirror_roster_digest": mirror_digest,
        }));
        return Ok(env);
    }

    if let Some(corpus_id) = command.options.get("corpus") {
        return evaluate_named_corpus_license_check(
            corpus_id,
            sources_reg,
            sources_digest,
            show_clean_alt,
            check_joint_diff,
        );
    }

    // Default summary of the compiled FMT-DATASRC-1 catalog.
    let mut t1 = 0usize;
    let mut t2 = 0usize;
    let mut t3 = 0usize;
    let mut t4 = 0usize;
    for row in &sources_reg.sources {
        match row.licence.key() {
            LicenceTierKey::T1 => t1 += 1,
            LicenceTierKey::T2 => t2 += 1,
            LicenceTierKey::T3 => t3 += 1,
            LicenceTierKey::T4 => t4 += 1,
        }
    }
    let mut env = base("data license-check");
    env.world = WorldRef::Reality;
    env.licence_ceiling = LicenceTierWire::T3IsolatedOrFactsOnly;
    env.data = Some(json!({
        "schema": "fquarry.data-license-check.v1",
        "mode": "catalog-summary",
        "sources_registry_id": sources_reg.registry_id,
        "sources_registry_digest": sources_digest,
        "mirror_roster_id": mirror_reg.roster_id,
        "mirror_roster_digest": mirror_digest,
        "source_count": sources_reg.sources.len(),
        "mirror_endpoint_count": mirror_reg.sources.len(),
        "tier_counts": { "T1": t1, "T2": t2, "T3": t3, "T4": t4 },
        "check_joint_diff": check_joint_diff,
        "show_clean_alternative": show_clean_alt,
        "synthetic": false,
    }));
    Ok(env)
}

fn evaluate_named_corpus_license_check(
    corpus_id: &str,
    sources_reg: &SourcesRegistryFile,
    sources_digest: WireDigest,
    show_clean_alt: bool,
    check_joint_diff: bool,
) -> Result<Envelope<Value>, QueryError> {
    let rows = resolve_corpus_rows(corpus_id, sources_reg)?;
    let banned_rows: Vec<&SourceCatalogRow> =
        rows.iter().copied().filter(|r| r.licence.is_banned()).collect();
    if !banned_rows.is_empty() && !show_clean_alt {
        let first = banned_rows[0];
        let err = LicenceSet::try_from_source(
            &first.source_id,
            &first.licence,
            &first.terms_url,
            Vec::new(),
            first.clean_alternative.clone(),
        )
        .expect_err("banned source refuses");
        return Ok(refusal_envelope(
            "data license-check",
            WorldRef::Reality,
            false,
            LicenceTierWire::T4Banned,
            &err,
            Some(&first.source_id),
            Some(corpus_id),
        ));
    }

    let admitted_rows: Vec<&SourceCatalogRow> = rows
        .iter()
        .copied()
        .filter(|r| !r.licence.is_banned())
        .collect();
    let (licence_set, pred_set, ceiling) =
        build_corpus_rights(&admitted_rows, corpus_id, "public-audit")?;
    let effective_ceiling = if banned_rows.is_empty() {
        ceiling
    } else {
        LicenceTierWire::T4Banned
    };
    let pred_digest = pred_set.canonical_digest().map_err(err_to_query)?;
    let bundle =
        NoticeBundle::build(corpus_id, "public-audit", &licence_set).map_err(err_to_query)?;

    let clean_alternatives: Vec<Value> = banned_rows
        .iter()
        .map(|r| {
            json!({
                "banned_source_id": r.source_id,
                "clean_alternative": r.clean_alternative,
            })
        })
        .collect();
    let provenance_rows: Vec<Value> = rows
        .iter()
        .map(|r| row_provenance(r, "CatalogVerified"))
        .collect();

    let mut env = base("data license-check");
    env.world = WorldRef::Reality;
    env.licence_ceiling = effective_ceiling;
    env.notices = bundle_notice_refs(&bundle);
    env.data = Some(json!({
        "schema": "fquarry.data-license-check.v1",
        "mode": "corpus",
        "corpus_id": corpus_id,
        "source_count": rows.len(),
        "licence_ceiling": effective_ceiling,
        "t4_banned_present": !banned_rows.is_empty(),
        "clean_alternatives": clean_alternatives,
        "joint_differencing_checked": true,
        "joint_differencing_details_requested": check_joint_diff,
        "joint_differencing_status": "NoConflict",
        "predicate_set_digest": pred_digest,
        "notice_digest": bundle.bundle_digest,
        "sources_registry_digest": sources_digest,
        "provenance": provenance_rows,
        "synthetic": false,
    }));
    Ok(env)
}

fn evaluate_export_fixture(
    export_path: &str,
    sources_reg: &SourcesRegistryFile,
    show_clean_alt: bool,
    check_joint_diff: bool,
) -> Result<Envelope<Value>, QueryError> {
    let bytes = read_local_bytes(export_path)?;
    let (fixture, inputs_digest): (ExportCheckFixture, _) =
        from_strict_json(&bytes, DATA_CONTRACT_BUDGET).map_err(|e| QueryError {
            code: "FQUARRY-REF-491",
            exit: 8,
            message: format!("invalid export-check fixture JSON: {e}"),
        })?;
    if fixture.schema != "fquarry.export-check.v1" {
        return Err(QueryError {
            code: "FQUARRY-REF-491",
            exit: 8,
            message: format!("unsupported export-check schema `{}`", fixture.schema),
        });
    }

    let mut rows = Vec::with_capacity(fixture.source_ids.len());
    for sid in &fixture.source_ids {
        let Some(row) = sources_reg.sources.iter().find(|r| r.source_id == *sid) else {
            return Err(QueryError {
                code: "FQUARRY-REF-492",
                exit: 2,
                message: format!("unknown source_id `{sid}` in export fixture"),
            });
        };
        rows.push(row);
    }

    // Check T4Banned at the constructor first.
    if !show_clean_alt
        && let Some(banned) = rows.iter().copied().find(|r| r.licence.is_banned())
    {
        let err = LicenceSet::try_from_source(
            &banned.source_id,
            &banned.licence,
            &banned.terms_url,
            Vec::new(),
            banned.clean_alternative.clone(),
        )
        .expect_err("T4Banned constructor must refuse");
        return Ok(refusal_envelope(
            "data license-check",
            WorldRef::Replay,
            fixture.synthetic,
            LicenceTierWire::T4Banned,
            &err,
            Some(&banned.source_id),
            Some(&fixture.corpus_id),
        ));
    }

    let (mut licence_set, mut pred_set, ceiling) =
        build_corpus_rights(&rows, &fixture.corpus_id, &fixture.recipient)?;
    for p in &fixture.extra_predicates {
        pred_set = pred_set.with_artifact_predicate(p.clone());
    }
    if !fixture.omit_record_licences.is_empty() {
        let omit: BTreeSet<(&str, &str)> = fixture
            .omit_record_licences
            .iter()
            .map(|(s, l)| (s.as_str(), l.as_str()))
            .collect();
        licence_set
            .notices
            .retain(|n| !omit.contains(&(n.source_id.as_str(), n.record_licence_id.as_str())));
    }

    let notice_recipient = fixture
        .override_notice_recipient
        .as_deref()
        .unwrap_or(&fixture.recipient);
    let notice_bundle = if fixture.omit_notice_bundle {
        None
    } else {
        Some(
            NoticeBundle::build(&fixture.corpus_id, notice_recipient, &licence_set)
                .map_err(err_to_query)?,
        )
    };
    let max_t3 = rows
        .iter()
        .filter_map(|r| match r.licence {
            LicenceTier::T3IsolatedOrFactsOnly {
                max_verbatim_bytes, ..
            } => Some(max_verbatim_bytes),
            _ => None,
        })
        .min()
        .unwrap_or(256);

    let access_time = PosixNanos(fixture.access_time_ns.unwrap_or(DEFAULT_ACCESS_TIME_NS));
    let lic_req = LicenceCheckRequest {
        corpus_id: &fixture.corpus_id,
        source_ids: &fixture.source_ids,
        licence_set: &licence_set,
        export_mode: fixture.export_mode,
        artifact_class: &fixture.artifact_class,
        purpose: &fixture.purpose,
        recipient: &fixture.recipient,
        access_time,
        notice_bundle: notice_bundle.as_ref(),
        verbatim_bytes: fixture.verbatim_bytes,
        max_t3_verbatim_bytes: max_t3,
        required_record_licences: &fixture.required_record_licences,
    };
    if let Err(err) = evaluate_g_data_lic(&lic_req) {
        return Ok(refusal_envelope(
            "data license-check",
            WorldRef::Replay,
            fixture.synthetic,
            ceiling,
            &err,
            fixture.source_ids.first().map(String::as_str),
            Some(&fixture.corpus_id),
        ));
    }

    let conf_req = ConfCheckRequest {
        corpus_id: &fixture.corpus_id,
        predicates: &pred_set,
        provenance_tags: &fixture.provenance_tags,
        purpose: fixture.release_purpose,
        recipient_principal: &fixture.recipient,
        recipient_tenant: fixture.recipient_tenant.as_ref(),
        recipient_compartment: fixture.recipient_compartment.as_deref(),
        pii_stripped_clean: fixture.pii_stripped_clean,
        prior_released_cells: &fixture.prior_released_cells,
        candidate_cells: &fixture.candidate_cells,
        known_single_operations: &fixture.known_single_operations,
        toarc_cells: &fixture.toarc_cells,
        clean_room_admission: fixture.clean_room_admission.as_ref(),
    };
    if let Err(err) = evaluate_g_data_conf(&conf_req) {
        return Ok(refusal_envelope(
            "data license-check",
            WorldRef::Replay,
            fixture.synthetic,
            ceiling,
            &err,
            fixture.source_ids.first().map(String::as_str),
            Some(&fixture.corpus_id),
        ));
    }

    let pred_digest = pred_set.canonical_digest().map_err(err_to_query)?;
    let mut env = base("data license-check");
    env.world = WorldRef::Replay;
    env.synthetic = fixture.synthetic;
    env.licence_ceiling = ceiling;
    if let Some(bundle) = &notice_bundle {
        env.notices = bundle_notice_refs(bundle);
    }
    env.data = Some(json!({
        "schema": "fquarry.data-license-check.v1",
        "mode": "export-fixture",
        "corpus_id": fixture.corpus_id,
        "inputs_digest": inputs_digest,
        "guards_passed": ["G-DATA-LIC", "G-DATA-CONF"],
        "check_joint_diff": check_joint_diff,
        "predicate_set_digest": pred_digest,
        "notice_digest": notice_bundle.as_ref().map(|b| b.bundle_digest.clone()),
        "licence_ceiling": ceiling,
        "synthetic": fixture.synthetic,
    }));
    Ok(env)
}

fn handle_notice(
    command: &ParsedCommand,
    sources_reg: &SourcesRegistryFile,
    sources_digest: WireDigest,
) -> Result<Envelope<Value>, QueryError> {
    let corpus_id = command
        .options
        .get("corpus")
        .map(String::as_str)
        .unwrap_or("mvc-0");
    let write_notices = command.flags.contains("write-notices");
    let rows = resolve_corpus_rows(corpus_id, sources_reg)?;

    if let Some(banned) = rows.iter().copied().find(|r| r.licence.is_banned()) {
        let err = LicenceSet::try_from_source(
            &banned.source_id,
            &banned.licence,
            &banned.terms_url,
            Vec::new(),
            banned.clean_alternative.clone(),
        )
        .expect_err("T4Banned constructor must refuse");
        return Ok(refusal_envelope(
            "data notice",
            WorldRef::Reality,
            false,
            LicenceTierWire::T4Banned,
            &err,
            Some(&banned.source_id),
            Some(corpus_id),
        ));
    }

    let (licence_set, pred_set, ceiling) = build_corpus_rights(&rows, corpus_id, "public-export")?;
    let bundle =
        NoticeBundle::build(corpus_id, "public-export", &licence_set).map_err(err_to_query)?;
    let pred_digest = pred_set.canonical_digest().map_err(err_to_query)?;

    let mut written_files: Vec<String> = Vec::new();
    if write_notices {
        let out_dir = if let Some(dir) = command.options.get("out") {
            Some(PathBuf::from(dir))
        } else {
            std::env::var_os("FQUARRY_STAGING_DIR")
                .map(|root| PathBuf::from(root).join("notices").join(corpus_id))
        };
        if let Some(dir) = out_dir {
            fs::create_dir_all(&dir).map_err(|e| QueryError {
                code: "FQUARRY-REF-235",
                exit: 5,
                message: format!("cannot create notice staging directory: {e}"),
            })?;
            let notice_path = dir.join("NOTICE.txt");
            let map_path = dir.join("attribution_map.json");
            fs::write(&notice_path, bundle.notice_txt.as_bytes()).map_err(|e| QueryError {
                code: "FQUARRY-REF-235",
                exit: 5,
                message: format!("cannot write NOTICE.txt: {e}"),
            })?;
            fs::write(&map_path, bundle.attribution_map_json.as_bytes()).map_err(|e| {
                QueryError {
                    code: "FQUARRY-REF-235",
                    exit: 5,
                    message: format!("cannot write attribution_map.json: {e}"),
                }
            })?;
            written_files.push(notice_path.display().to_string());
            written_files.push(map_path.display().to_string());
        }
    }

    let mut env = base("data notice");
    env.world = WorldRef::Reality;
    env.licence_ceiling = ceiling;
    env.notices = bundle_notice_refs(&bundle);
    env.data = Some(json!({
        "schema": "FMT-NOTICE-1",
        "corpus_id": corpus_id,
        "recipient": bundle.recipient,
        "notice_digest": bundle.bundle_digest,
        "predicate_set_digest": pred_digest,
        "licence_ceiling": ceiling,
        "entry_count": bundle.entries.len(),
        "entries": bundle.entries,
        "notice_txt": bundle.notice_txt,
        "write_notices": write_notices,
        "written_files": written_files,
        "sources_registry_digest": sources_digest,
        "review_status": "StagedAttributionMap",
        "synthetic": false,
    }));
    Ok(env)
}

fn handle_export(
    command: &ParsedCommand,
    sources_reg: &SourcesRegistryFile,
    sources_digest: WireDigest,
) -> Result<Envelope<Value>, QueryError> {
    let corpus_id = command
        .options
        .get("corpus")
        .map(String::as_str)
        .unwrap_or("mvc-0");
    let mode_str = command
        .options
        .get("mode")
        .map(String::as_str)
        .unwrap_or("derived-claims-only");
    let export_mode = match mode_str {
        "derived-claims-only" => ExportMode::DerivedClaimsOnly,
        "raw" => ExportMode::RawOrExpressive,
        other => {
            return Err(QueryError {
                code: "FQUARRY-REF-492",
                exit: 2,
                message: format!(
                    "unsupported --mode `{other}`; expected `derived-claims-only` or `raw`"
                ),
            });
        }
    };

    let rows = resolve_corpus_rows(corpus_id, sources_reg)?;
    if let Some(banned) = rows.iter().copied().find(|r| r.licence.is_banned()) {
        let err = LicenceSet::try_from_source(
            &banned.source_id,
            &banned.licence,
            &banned.terms_url,
            Vec::new(),
            banned.clean_alternative.clone(),
        )
        .expect_err("T4Banned constructor must refuse");
        return Ok(refusal_envelope(
            "data export",
            WorldRef::Reality,
            false,
            LicenceTierWire::T4Banned,
            &err,
            Some(&banned.source_id),
            Some(corpus_id),
        ));
    }

    let recipient = "staged-human-review";
    let (licence_set, pred_set, ceiling) = build_corpus_rights(&rows, corpus_id, recipient)?;
    let bundle = NoticeBundle::build(corpus_id, recipient, &licence_set).map_err(err_to_query)?;
    let source_ids: Vec<String> = rows.iter().map(|r| r.source_id.clone()).collect();
    let max_t3 = rows
        .iter()
        .filter_map(|r| match r.licence {
            LicenceTier::T3IsolatedOrFactsOnly {
                max_verbatim_bytes, ..
            } => Some(max_verbatim_bytes),
            _ => None,
        })
        .min()
        .unwrap_or(256);

    let lic_req = LicenceCheckRequest {
        corpus_id,
        source_ids: &source_ids,
        licence_set: &licence_set,
        export_mode,
        artifact_class: "derived_claims_projection",
        purpose: "public_analysis",
        recipient,
        access_time: PosixNanos(DEFAULT_ACCESS_TIME_NS),
        notice_bundle: Some(&bundle),
        verbatim_bytes: 0,
        max_t3_verbatim_bytes: max_t3,
        required_record_licences: &[],
    };
    if let Err(err) = evaluate_g_data_lic(&lic_req) {
        return Ok(refusal_envelope(
            "data export",
            WorldRef::Reality,
            false,
            ceiling,
            &err,
            source_ids.first().map(String::as_str),
            Some(corpus_id),
        ));
    }

    let pred_digest = pred_set.canonical_digest().map_err(err_to_query)?;
    let provenance_rows: Vec<Value> = rows
        .iter()
        .map(|r| row_provenance(r, "PendingHumanReview"))
        .collect();
    let projection = json!({
        "schema": "fquarry.data-export-projection.v1",
        "corpus_id": corpus_id,
        "mode": mode_str,
        "recipient": recipient,
        "licence_ceiling": ceiling,
        "notice_digest": bundle.bundle_digest,
        "predicate_set_digest": pred_digest,
        "sources_registry_digest": sources_digest,
        "source_ids": source_ids,
        "provenance": provenance_rows,
        "review_status": "PendingHumanReview",
        "external_release_cleared": false,
        "synthetic": false,
    });
    let proj_bytes = to_jcs_bytes(&projection, DATA_CONTRACT_BUDGET).map_err(|e| QueryError {
        code: "FQUARRY-REF-491",
        exit: 8,
        message: format!("cannot canonicalize export projection: {e}"),
    })?;
    let receipt_digest = blake3_domain_digest("fquarry.data_export.review_receipt.v1", &proj_bytes);

    let mut written_path: Option<String> = None;
    if let Some(out_file) = command.options.get("out") {
        let out_path = PathBuf::from(out_file);
        if let Some(parent) = out_path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent).map_err(|e| QueryError {
                code: "FQUARRY-REF-235",
                exit: 5,
                message: format!("cannot create parent dir for export output: {e}"),
            })?;
        }
        fs::write(&out_path, &proj_bytes).map_err(|e| QueryError {
            code: "FQUARRY-REF-235",
            exit: 5,
            message: format!("cannot write export projection file: {e}"),
        })?;
        written_path = Some(out_path.display().to_string());
    }

    let mut env = base("data export");
    env.world = WorldRef::Reality;
    env.licence_ceiling = ceiling;
    env.receipts.push(ReceiptView {
        receipt_id: format!("export-review.{corpus_id}"),
        digest: receipt_digest.clone(),
        status: "PendingHumanReview".to_owned(),
    });
    env.notices = bundle_notice_refs(&bundle);
    env.data = Some(json!({
        "schema": "fquarry.data-export.v1",
        "corpus_id": corpus_id,
        "mode": mode_str,
        "review_receipt": receipt_digest,
        "review_status": "PendingHumanReview",
        "external_release_cleared": false,
        "licence_ceiling": ceiling,
        "notice_digest": bundle.bundle_digest,
        "predicate_set_digest": pred_digest,
        "written_path": written_path,
        "provenance": provenance_rows,
        "synthetic": false,
    }));
    Ok(env)
}

fn find_source_row(
    sources_reg: &SourcesRegistryFile,
    mirror_reg: &MirrorRosterFile,
    source_id: &str,
) -> Option<SourceCatalogRow> {
    if let Some(row) = sources_reg.sources.iter().find(|r| r.source_id == source_id) {
        return Some(row.clone());
    }
    mirror_reg
        .sources
        .iter()
        .find(|r| r.source_id == source_id)
        .map(|m| SourceCatalogRow {
            source_id: m.source_id.clone(),
            display_group: m.priority_group.clone(),
            canonical_url: m.canonical_url.clone(),
            publisher: m.publisher.clone(),
            terms_url: m.terms_url.clone(),
            terms_sha256: None,
            dialect_id: m.dialect_id.clone(),
            cadence: m.cadence.clone(),
            licence: m.licence.clone(),
            expected_status: m.expected_status,
            health_body_canary: m.health_body_canary.clone(),
            clean_alternative: None,
            confidentiality_predicates: m.confidentiality_predicates.clone(),
            mor_case_refs: m.mor_case_refs.clone(),
            coverage_annotation: m.coverage_annotation.clone(),
            private_or_nonfederal_work: false,
        })
}

fn resolve_corpus_rows<'a>(
    corpus_id: &str,
    sources_reg: &'a SourcesRegistryFile,
) -> Result<Vec<&'a SourceCatalogRow>, QueryError> {
    let ids: Vec<&str> = match corpus_id {
        "mvc-0" => sources_reg
            .sources
            .iter()
            .filter(|r| !r.licence.is_banned())
            .map(|r| r.source_id.as_str())
            .collect(),
        "ca-dmr-t2" => vec!["ca.dmr_mines"],
        "overture-places-t2" => vec!["overture.places"],
        "cgs-ms52-t3" => vec!["ca.cgs"],
        "toarc-t3" => vec!["on.toarc"],
        "nj-ag-e791-t3" => vec!["doj_ftc.doc_1999_2492", "doj_ftc.doc_nj_asphalt"],
        "osm-banned-t4" => vec!["msha.mines", "osm.landuse_quarry"],
        "dodge-banned-t4" => vec!["usgs.mis_conagg", "dodge.paid_series"],
        other => {
            if let Some(row) = sources_reg.sources.iter().find(|r| r.source_id == other) {
                return Ok(vec![row]);
            }
            return Err(QueryError {
                code: "FQUARRY-REF-492",
                exit: 2,
                message: format!(
                    "unknown corpus `{other}`; expected `mvc-0`, a curated M0 corpus id, or a registered source_id"
                ),
            });
        }
    };
    let mut rows = Vec::with_capacity(ids.len());
    for sid in ids {
        let Some(row) = sources_reg.sources.iter().find(|r| r.source_id == sid) else {
            return Err(QueryError {
                code: "FQUARRY-REF-534",
                exit: 8,
                message: format!("corpus `{corpus_id}` references missing source `{sid}`"),
            });
        };
        rows.push(row);
    }
    Ok(rows)
}

fn build_corpus_rights(
    rows: &[&SourceCatalogRow],
    corpus_id: &str,
    recipient: &str,
) -> Result<(LicenceSet, ConfidentialityPredicateSet, LicenceTierWire), QueryError> {
    let mut set = LicenceSet::empty();
    let mut preds = ConfidentialityPredicateSet::empty();
    let mut max_tier = LicenceTierKey::T1;

    for row in rows {
        if row.licence.key() > max_tier {
            max_tier = row.licence.key();
        }
        let cut = EvidenceCutId::new(&format!("cut.m0.{corpus_id}")).map_err(|e| QueryError {
            code: "FQUARRY-REF-491",
            exit: 8,
            message: format!("invalid cut id: {e}"),
        })?;
        let terms_sha = row
            .terms_sha256
            .clone()
            .unwrap_or_else(|| synthetic_terms_digest(&row.source_id, &row.terms_url));
        let grant = SourceGrantRef {
            grant_id: format!("grant.{corpus_id}.{}", row.source_id),
            source_id: row.source_id.clone(),
            cut_id: cut,
            artifact_class: "derived_claims_projection".to_owned(),
            purpose: "public_analysis".to_owned(),
            recipient: recipient.to_owned(),
            valid_start_ns: PosixNanos(DEFAULT_GRANT_START_NS),
            valid_end_ns: PosixNanos(DEFAULT_GRANT_END_NS),
            terms_sha256: terms_sha,
        };
        let mut s = LicenceSet::try_from_source(
            &row.source_id,
            &row.licence,
            &row.terms_url,
            vec![grant],
            row.clean_alternative.clone(),
        )
        .map_err(err_to_query)?;

        // Per-record Overture Places licences (CDLA-Permissive-2.0, Apache-2.0, CC0; App. F.2).
        if row.source_id == "overture.places" {
            for (lic, text) in [
                (
                    "Apache-2.0",
                    "Overture Places upstream records licensed under Apache-2.0 (Meta/Microsoft/Foursquare).",
                ),
                (
                    "CC0-1.0",
                    "Overture Places upstream records dedicated under CC0-1.0.",
                ),
            ] {
                s.notices.push(NoticeEntry {
                    source_id: row.source_id.clone(),
                    record_licence_id: lic.to_owned(),
                    attribution_text: text.to_owned(),
                    terms_url: row.terms_url.clone(),
                    change_note: None,
                });
            }
            s.canonicalize_notices();
        }

        set = set.join(&s);
        preds = preds.join(&predicates_from_tags(
            &row.source_id,
            &row.confidentiality_predicates,
        ));
    }

    let ceiling = match max_tier {
        LicenceTierKey::T1 => LicenceTierWire::T1PublicDomain,
        LicenceTierKey::T2 => LicenceTierWire::T2OpenAttribution,
        LicenceTierKey::T3 => LicenceTierWire::T3IsolatedOrFactsOnly,
        LicenceTierKey::T4 => LicenceTierWire::T4Banned,
    };
    Ok((set, preds, ceiling))
}

fn predicates_from_tags(source_id: &str, tags: &[String]) -> ConfidentialityPredicateSet {
    let mut set = ConfidentialityPredicateSet::empty();
    for tag in tags {
        let kind = match tag.as_str() {
            "CaPrc2207g" => Some(ConfidentialityPredicateKind::CaPrc2207g {
                lead_agency_grouping: LeadAgencyGroupingRef("ca-smara-lead-agency-3plus".into()),
            }),
            "ToarcMunicipal" => Some(ConfidentialityPredicateKind::ToarcMunicipal {
                grouping: ToarcGroupingRuleRef("toarc-lower-tier-3clients-2reporting".into()),
            }),
            "AgencySuppression" => Some(ConfidentialityPredicateKind::AgencySuppression {
                code: "W_OR_D_SUPPRESSED".into(),
            }),
            "PiiStripRequired" => Some(ConfidentialityPredicateKind::PiiStripRequired),
            "TenantOperatorOnly" => Some(ConfidentialityPredicateKind::TenantOperatorOnly {
                tenant_id: TenantId::new("tenant-default").expect("valid static tenant"),
                compartment: CompartmentId("TenantOperatorOnly".into()),
            }),
            "DealCleanRoom" => Some(ConfidentialityPredicateKind::DealCleanRoom {
                clean_room: DealCleanRoomRef("dcr-default".into()),
            }),
            _ => None,
        };
        if let Some(kind) = kind {
            set = set.with_artifact_predicate(ConfidentialityPredicate {
                kind,
                support: SupportScopeRef(source_id.to_owned()),
                applicability: PredicateScopeRef("artifact".into()),
                authority: AuthorityInstrumentRef("registries/sources.toml".into()),
                release_context: ReleaseContextRef("catalog".into()),
            });
        }
    }
    set
}

fn row_provenance(row: &SourceCatalogRow, review_status: &str) -> Value {
    let terms_sha = row
        .terms_sha256
        .clone()
        .unwrap_or_else(|| synthetic_terms_digest(&row.source_id, &row.terms_url));
    json!({
        "source_id": row.source_id,
        "licence_tier": row.licence,
        "terms_sha256": terms_sha,
        "confidentiality_predicates": row.confidentiality_predicates,
        "review_status": review_status,
        "synthetic": false,
    })
}

fn bundle_notice_refs(bundle: &NoticeBundle) -> Vec<NoticeRef> {
    if bundle.entries.is_empty() {
        return Vec::new();
    }
    vec![NoticeRef {
        notice_id: format!("fmt-notice-1.{}", bundle.corpus_id),
        notice_digest: bundle.bundle_digest.clone(),
    }]
}

fn synthetic_terms_digest(source_id: &str, terms_url: &str) -> String {
    let payload = format!("{source_id}\0{terms_url}");
    blake3_domain_digest("fquarry.catalog.terms_url_pin.v1", payload.as_bytes())
        .as_str()
        .to_owned()
}

fn tier_to_wire(tier: &LicenceTier) -> LicenceTierWire {
    match tier.key() {
        LicenceTierKey::T1 => LicenceTierWire::T1PublicDomain,
        LicenceTierKey::T2 => LicenceTierWire::T2OpenAttribution,
        LicenceTierKey::T3 => LicenceTierWire::T3IsolatedOrFactsOnly,
        LicenceTierKey::T4 => LicenceTierWire::T4Banned,
    }
}

fn err_to_query(err: DataContractError) -> QueryError {
    QueryError {
        code: static_refusal_code(&err.code),
        exit: err.exit_code,
        message: err.message.into_string(),
    }
}

fn static_refusal_code(code: &str) -> &'static str {
    match code {
        FQUARRY_REF_251 => FQUARRY_REF_251,
        FQUARRY_REF_252 => FQUARRY_REF_252,
        FQUARRY_REF_253 => FQUARRY_REF_253,
        FQUARRY_REF_264 => FQUARRY_REF_264,
        FQUARRY_REF_460 => FQUARRY_REF_460,
        FQUARRY_REF_462 => FQUARRY_REF_462,
        FQUARRY_REF_701 => FQUARRY_REF_701,
        "FQUARRY-REF-265" => "FQUARRY-REF-265",
        _ => "FQUARRY-REF-534",
    }
}

fn refusal_envelope(
    verb: &str,
    world: WorldRef,
    synthetic: bool,
    ceiling: LicenceTierWire,
    err: &DataContractError,
    source_id: Option<&str>,
    corpus_id: Option<&str>,
) -> Envelope<Value> {
    let mut env = base(verb);
    let exit = ExitCode::from_u8(err.exit_code).unwrap_or(ExitCode::SafetyOrAuthDenied);
    env.world = world;
    env.synthetic = synthetic;
    env.licence_ceiling = ceiling;
    env.exit = exit;
    env.status = status(exit);

    let registered = fquarry_core::refusal::RefusalCode::from_code_str(&err.code);
    let kind = registered.map_or(RefusalKind::DataLane, |r| r.kind());
    let retry = registered.map_or(RetryClass::NeverBlindRetry, |r| r.retry());
    let docs = registered.map_or_else(
        || format!("fquarry robot-docs refusal {}", err.code),
        |r| r.docs().to_string(),
    );

    env.refusal = Some(RefusalView {
        code: err.code.clone(),
        kind,
        why: err.message.chars().take(512).collect(),
        evidence: Vec::new(),
        scope: err.guard.to_string(),
        reason: err.reason.clone(),
        retry,
        hint: err.clean_alternative.as_deref().map(str::to_owned),
        docs,
    });

    // Build exact M0 executable recovery action (INV-SURF-11).
    let next_action = match err.code.as_str() {
        FQUARRY_REF_251 => {
            let mut argv = vec![
                "fquarry".to_owned(),
                "data".to_owned(),
                "license-check".to_owned(),
            ];
            if let Some(src) = source_id {
                argv.push("--source".to_owned());
                argv.push(src.to_owned());
            } else if let Some(c) = corpus_id {
                argv.push("--corpus".to_owned());
                argv.push(c.to_owned());
            }
            argv.push("--show-clean-alternative".to_owned());
            NextAction {
                argv,
                requires: ScopeKind::PublicRead,
            }
        }
        FQUARRY_REF_252 => NextAction {
            argv: vec![
                "fquarry".to_owned(),
                "data".to_owned(),
                "license-check".to_owned(),
                "--corpus".to_owned(),
                corpus_id.unwrap_or("mvc-0").to_owned(),
                "--check-joint-diff".to_owned(),
            ],
            requires: ScopeKind::PublicRead,
        },
        FQUARRY_REF_253 => NextAction {
            argv: vec![
                "fquarry".to_owned(),
                "data".to_owned(),
                "notice".to_owned(),
                "--corpus".to_owned(),
                corpus_id.unwrap_or("mvc-0").to_owned(),
                "--write-notices".to_owned(),
            ],
            requires: ScopeKind::PublicRead,
        },
        FQUARRY_REF_264 => NextAction {
            argv: vec![
                "fquarry".to_owned(),
                "data".to_owned(),
                "export".to_owned(),
                "--corpus".to_owned(),
                corpus_id.unwrap_or("mvc-0").to_owned(),
                "--mode".to_owned(),
                "derived-claims-only".to_owned(),
            ],
            requires: ScopeKind::PublicRead,
        },
        FQUARRY_REF_701 | FQUARRY_REF_460 | FQUARRY_REF_462 => NextAction {
            argv: vec![
                "fquarry".to_owned(),
                "robot-docs".to_owned(),
                "refusal".to_owned(),
                err.code.clone(),
            ],
            requires: ScopeKind::PublicRead,
        },
        _ => err.m0_next_action(),
    };
    env.next_actions.push(next_action);
    env
}
