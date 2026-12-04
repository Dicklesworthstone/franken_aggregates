//! `G-DATA-SYNTH` synthetic partition and `FMT-CORPUS-1` MVC-0 compilation & audit
//! (`BD-019.03`, `ADR-DATA-06`, `INV-DATA-5`, `INV-DATA-6`).

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::{
    ArtifactOriginWire, CompiledSourceRef, CorpusTier, FMT_CORPUS_1, MeasurementLineageWire,
    ValidationCorpusManifest, is_zero_digest,
};
use serde::{Deserialize, Serialize};

use crate::lineage::{LineageProofReport, SplitEvaluationPurpose, prove_lineage_split};
use crate::{
    FQUARRY_REF_251, FQUARRY_REF_254, FQUARRY_REF_259, FQUARRY_REF_267, FQUARRY_REF_270,
    IngestError,
};

fn is_banned_licence_tier_str(tier: &str) -> bool {
    let lower = tier.trim().to_ascii_lowercase();
    lower.contains("t4") || lower.contains("banned")
}

fn validate_corpus_sources(
    corpus_id: &str,
    sources: &[CompiledSourceRef],
) -> Result<(), IngestError> {
    if sources.is_empty() {
        return Err(IngestError::new(
            FQUARRY_REF_259,
            8,
            "G-DATA-SYNTH",
            "empty_corpus_sources",
            format!("FMT-CORPUS-1 corpus `{corpus_id}` must declare at least one compiled source"),
            "fquarry corpus build --tier mvc-0 --real-only --out <manifest>",
        ));
    }
    for src in sources {
        if is_banned_licence_tier_str(&src.licence_tier) {
            return Err(IngestError::new(
                FQUARRY_REF_251,
                7,
                "G-DATA-LIC",
                "t4_banned_source_in_corpus",
                format!(
                    "source `{}` in corpus `{corpus_id}` carries banned licence_tier `{}` (INV-DATA-1)",
                    src.source_id, src.licence_tier
                ),
                format!(
                    "fquarry data license-check --source {} --show-clean-alternative",
                    src.source_id
                ),
            ));
        }
        if is_zero_digest(&src.content_sha256)
            || is_zero_digest(&src.terms_sha256)
            || is_zero_digest(&src.quarantine_sha256)
        {
            return Err(IngestError::new(
                FQUARRY_REF_267,
                8,
                "G-DATA-MIRROR",
                "zero_source_digest_in_corpus",
                format!(
                    "source `{}` in corpus `{corpus_id}` carries an all-zero content/terms/quarantine digest",
                    src.source_id
                ),
                format!("fquarry data verify --ref {}", src.source_id),
            ));
        }
    }
    Ok(())
}

/// Enforce `G-DATA-SYNTH` (`INV-DATA-6`): `synthetic: true`, `RealEntityAnalog`, and oracle
/// `Transferred` artifacts are NEVER admitted to a real-data gate (`FQUARRY-REF-259`, exit 8).
pub fn enforce_real_gate_partition(
    manifest: &ValidationCorpusManifest,
    real_only_gate: bool,
) -> Result<(), IngestError> {
    if !real_only_gate {
        return Ok(());
    }
    if manifest.synthetic {
        return Err(IngestError::new(
            FQUARRY_REF_259,
            8,
            "G-DATA-SYNTH",
            "synthetic_manifest_in_real_gate",
            format!(
                "corpus `{}` has synthetic=true and cannot satisfy a real-data gate (INV-DATA-6)",
                manifest.corpus_id
            ),
            format!(
                "fquarry corpus build --tier {} --real-only --out <manifest>",
                manifest.tier.as_str().to_ascii_lowercase()
            ),
        ));
    }
    for src in &manifest.sources {
        if src.origin.is_non_real_substitute() {
            return Err(IngestError::new(
                FQUARRY_REF_259,
                8,
                "G-DATA-SYNTH",
                format!("non_real_origin_{:?}", src.origin),
                format!(
                    "source `{}` in corpus `{}` carries non-real origin {:?} and is refused in a real-data gate (FQUARRY-REF-259)",
                    src.source_id, manifest.corpus_id, src.origin
                ),
                format!(
                    "fquarry corpus build --tier {} --real-only --out <manifest>",
                    manifest.tier.as_str().to_ascii_lowercase()
                ),
            ));
        }
    }
    Ok(())
}

/// Inputs to compile an `FMT-CORPUS-1` `ValidationCorpusManifest`.
#[derive(Clone, Debug)]
pub struct CorpusCompileInput {
    pub corpus_id: String,
    pub tier: CorpusTier,
    pub synthetic: bool,
    pub real_only: bool,
    pub sources: Vec<CompiledSourceRef>,
    pub licence_manifest_sha256: WireDigest,
    pub grants_digest: WireDigest,
    pub notice_bundle_sha256: WireDigest,
    pub predicate_set_digest: WireDigest,
    pub calibration_nodes: Vec<String>,
    pub holdout_nodes: Vec<String>,
    pub lineage_graph: Vec<MeasurementLineageWire>,
    pub evaluation_purpose: SplitEvaluationPurpose,
    pub compiled_geo_digests: Vec<WireDigest>,
}

/// Compile, verify, and seal an `FMT-CORPUS-1` `ValidationCorpusManifest` (`GATE-DATA-03`).
pub fn compile_corpus_manifest(
    input: CorpusCompileInput,
) -> Result<(ValidationCorpusManifest, LineageProofReport), IngestError> {
    validate_corpus_sources(&input.corpus_id, &input.sources)?;

    // Check absences first: no zero-coerced suppressed cells may enter a compiled corpus.
    for src in &input.sources {
        if src.zero_coerced_suppressions > 0 {
            return Err(IngestError::new(
                FQUARRY_REF_254,
                3,
                "G-DATA-SYNTH",
                "zero_coerced_suppression_in_corpus",
                format!(
                    "source `{}` contains {} zero-coerced suppressed cell(s)",
                    src.source_id, src.zero_coerced_suppressions
                ),
                "fquarry corpus audit --manifest <path> --check-absences",
            ));
        }
    }

    // Prove typed non-circular validation lineage (`INV-DATA-5`, `G-DATA-CIRC`).
    let lineage_report = prove_lineage_split(
        &input.corpus_id,
        &input.lineage_graph,
        &input.calibration_nodes,
        &input.holdout_nodes,
        &input.evaluation_purpose,
    )?;

    let placeholder = WireDigest::parse_hex(&"0".repeat(64)).expect("valid placeholder digest");
    let mut manifest = ValidationCorpusManifest {
        schema_version: FMT_CORPUS_1.to_owned(),
        corpus_id: input.corpus_id,
        tier: input.tier,
        synthetic: input.synthetic,
        sources: input.sources,
        licence_manifest_sha256: input.licence_manifest_sha256,
        grants_digest: input.grants_digest,
        notice_bundle_sha256: input.notice_bundle_sha256,
        predicate_set_digest: input.predicate_set_digest,
        calibration_nodes: input.calibration_nodes,
        holdout_nodes: input.holdout_nodes,
        lineage_graph: input.lineage_graph,
        lineage_proof: Some(lineage_report.proof_digest.clone()),
        compiled_geo_digests: input.compiled_geo_digests,
        manifest_sha256: placeholder,
    };

    // Enforce synthetic partition before finalizing if `--real-only` was requested.
    enforce_real_gate_partition(&manifest, input.real_only)?;

    manifest.manifest_sha256 = manifest.compute_manifest_digest().map_err(|e| {
        IngestError::new(
            FQUARRY_REF_259,
            8,
            "G-DATA-SYNTH",
            "manifest_hash_failed",
            format!("cannot compute FMT-CORPUS-1 manifest_sha256: {e}"),
            "fquarry corpus build --tier mvc-0 --real-only --out <manifest>",
        )
    })?;
    manifest.validate().map_err(|e| {
        IngestError::new(
            FQUARRY_REF_259,
            8,
            "G-DATA-SYNTH",
            "manifest_validate_failed",
            format!("compiled FMT-CORPUS-1 manifest failed validation: {e}"),
            "fquarry corpus build --tier mvc-0 --real-only --out <manifest>",
        )
    })?;

    Ok((manifest, lineage_report))
}

/// Summary produced by `audit_corpus_manifest` (`fquarry corpus audit`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CorpusAuditReport {
    pub corpus_id: String,
    pub tier: CorpusTier,
    pub synthetic: bool,
    pub source_count: usize,
    pub suppressed_cells_total: u64,
    pub manifest_sha256: WireDigest,
    pub notice_bundle_sha256: WireDigest,
    pub grants_digest: WireDigest,
    pub lineage_proof: Option<LineageProofReport>,
}

/// Audit a compiled `FMT-CORPUS-1` manifest for wire integrity, synthetic partition, honest
/// absences, and `G-DATA-CIRC` non-circular lineage (`GATE-DATA-03`).
pub fn audit_corpus_manifest(
    manifest: &ValidationCorpusManifest,
    require_real_only: bool,
    require_noncircular: bool,
    check_absences: bool,
    purpose: &SplitEvaluationPurpose,
) -> Result<CorpusAuditReport, IngestError> {
    manifest.validate().map_err(|e| {
        IngestError::new(
            FQUARRY_REF_259,
            8,
            "G-DATA-SYNTH",
            "manifest_integrity_failed",
            format!("FMT-CORPUS-1 manifest failed integrity check: {e}"),
            "fquarry corpus audit --manifest <path> --require-noncircular",
        )
    })?;

    validate_corpus_sources(&manifest.corpus_id, &manifest.sources)?;
    enforce_real_gate_partition(manifest, require_real_only)?;

    let mut suppressed_total = 0u64;
    if check_absences {
        for src in &manifest.sources {
            if src.zero_coerced_suppressions > 0 {
                return Err(IngestError::new(
                    FQUARRY_REF_254,
                    3,
                    "G-DATA-SYNTH",
                    "zero_coerced_suppression_detected",
                    format!(
                        "source `{}` in corpus `{}` has {} zero-coerced suppressed cell(s)",
                        src.source_id, manifest.corpus_id, src.zero_coerced_suppressions
                    ),
                    "fquarry corpus audit --manifest <path> --check-absences",
                ));
            }
            suppressed_total = suppressed_total.saturating_add(src.suppressed_cells_count);
        }
    }

    let lineage_proof = if require_noncircular {
        let report = prove_lineage_split(
            &manifest.corpus_id,
            &manifest.lineage_graph,
            &manifest.calibration_nodes,
            &manifest.holdout_nodes,
            purpose,
        )?;
        let Some(ref recorded) = manifest.lineage_proof else {
            return Err(IngestError::new(
                FQUARRY_REF_270,
                3,
                "G-DATA-CIRC",
                "missing_lineage_proof",
                format!(
                    "manifest `{}` omits required lineage_proof under --require-noncircular",
                    manifest.corpus_id
                ),
                "fquarry corpus audit --manifest <path> --require-noncircular",
            ));
        };
        if recorded != &report.proof_digest {
            return Err(IngestError::new(
                FQUARRY_REF_270,
                3,
                "G-DATA-CIRC",
                "lineage_proof_digest_mismatch",
                format!(
                    "manifest lineage_proof {} does not match recomputed closure proof {}",
                    recorded.as_str(),
                    report.proof_digest.as_str()
                ),
                "fquarry corpus audit --manifest <path> --require-noncircular",
            ));
        }
        Some(report)
    } else {
        None
    };

    Ok(CorpusAuditReport {
        corpus_id: manifest.corpus_id.clone(),
        tier: manifest.tier,
        synthetic: manifest.synthetic,
        source_count: manifest.sources.len(),
        suppressed_cells_total: suppressed_total,
        manifest_sha256: manifest.manifest_sha256.clone(),
        notice_bundle_sha256: manifest.notice_bundle_sha256.clone(),
        grants_digest: manifest.grants_digest.clone(),
        lineage_proof,
    })
}

/// Helper to build a synthetic `CompiledSourceRef` for testing non-real origin rejection.
pub fn non_real_source_ref(
    source_id: &str,
    origin: ArtifactOriginWire,
    digest: WireDigest,
) -> CompiledSourceRef {
    CompiledSourceRef {
        source_id: source_id.to_owned(),
        dialect_id: "msha_pipe_zip_v1".to_owned(),
        vintage_tag: "2026-11-29".to_owned(),
        licence_tier: "T1PublicDomain".to_owned(),
        origin,
        content_sha256: digest.clone(),
        terms_sha256: digest.clone(),
        quarantine_sha256: digest,
        unit_native: "st".to_owned(),
        suppressed_cells_count: 0,
        zero_coerced_suppressions: 0,
        week1_roster_member: false,
    }
}
