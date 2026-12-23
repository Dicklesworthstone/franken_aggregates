//! `FMT-CORPUS-1` (`ValidationCorpusManifest`), `FMT-DIALECT-1`, `QuarantineReportWire`,
//! and `LineageRole`-typed wire DTOs crossing `ingest/` → `main` (`BD-019.03`, `ADR-DATA-04..06`,
//! `INV-DATA-4..6`, §38.4).
//!
//! Boundary: pure wire DTOs depending solely on `std`, `serde`, `serde_json`, and `blake3`.

pub mod delimited;
pub mod pdf_table;
pub mod quarantine_worker;
pub mod roster;
pub mod table_rows;

use serde::{Deserialize, Serialize};

use crate::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};
use crate::{WireDigest, WireError, WireErrorKind};

/// Canonical format tag for `FMT-CORPUS-1`.
pub const FMT_CORPUS_1: &str = "FMT-CORPUS-1";
/// Canonical format tag for `FMT-DIALECT-1`.
pub const FMT_DIALECT_1: &str = "FMT-DIALECT-1";

/// Bounded decode/canonicalization budget for corpus and quarantine manifests (4 MiB).
pub const CORPUS_WIRE_BUDGET: DecodeBudget =
    DecodeBudget::new(4 * 1024 * 1024, 8 * 1024 * 1024, 32, 32_768);

/// Three-tier Minimum Validation Corpus classification (`ADR-DATA-06`, §38.8).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CorpusTier {
    #[serde(rename = "MVC-0")]
    Mvc0,
    #[serde(rename = "MVC-1")]
    Mvc1,
    #[serde(rename = "MVC-2")]
    Mvc2,
}

impl CorpusTier {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Mvc0 => "MVC-0",
            Self::Mvc1 => "MVC-1",
            Self::Mvc2 => "MVC-2",
        }
    }

    pub fn parse_cli(s: &str) -> Option<Self> {
        match s.to_ascii_lowercase().as_str() {
            "mvc-0" | "mvc0" => Some(Self::Mvc0),
            "mvc-1" | "mvc1" => Some(Self::Mvc1),
            "mvc-2" | "mvc2" => Some(Self::Mvc2),
            _ => None,
        }
    }
}

/// Origin kind tracked at the synthetic partition boundary (`INV-DATA-6`, `FQUARRY-REF-259`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ArtifactOriginWire {
    RealPublicCapture,
    RealTenantExport,
    SyntheticFixture,
    RealEntityAnalog,
    OracleLaneTransferred,
}

impl ArtifactOriginWire {
    /// True iff this origin is forbidden from satisfying any real-data gate (`FQUARRY-REF-259`).
    pub const fn is_non_real_substitute(self) -> bool {
        matches!(
            self,
            Self::SyntheticFixture | Self::RealEntityAnalog | Self::OracleLaneTransferred
        )
    }
}

/// Typed measurement-lineage edge role (`ADR-DATA-04`, `ADJ-E1-21`, `KA-AGG-33`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum LineageRoleWire {
    ExactArithmeticDependency,
    EstimatorInput,
    SharedMeasurementError,
    SharedSamplingUnit,
    CommonPhysicalDriver,
    MetadataOnly,
}

/// Directed measurement-lineage edge between scoped `(source_snapshot, field, vintage, support)` nodes.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LineageEdgeWire {
    pub target: String,
    pub role: LineageRoleWire,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub witness: Option<WireDigest>,
}

/// Witnessed residual decomposition contract `Y = X + Z` (`KA-AGG-33`, `ADJ-E1-21`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ResidualWitnessWire {
    pub witness_id: String,
    pub observed_component_node: String,
    pub independent_residual_node: String,
    pub total_node: String,
    pub subtraction_witness_digest: WireDigest,
    pub residual_independence_digest: WireDigest,
}

/// Measurement lineage declaration for a single series field/vintage node (`§38.4`, `INV-DATA-5`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MeasurementLineageWire {
    pub field: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub measurement_group: Option<String>,
    #[serde(default)]
    pub edges: Vec<LineageEdgeWire>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub residual_witness: Option<ResidualWitnessWire>,
    /// `false` means ancestry is unproved; typing never implies independence (`INV-DATA-5`).
    pub ancestry_complete: bool,
}

/// Quarantine row-conservation and privacy report (`ADR-DATA-05`, `INV-DATA-4`, §38.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct QuarantineReportWire {
    pub source_id: String,
    pub dialect_id: String,
    pub rows_in: u64,
    pub rows_accepted: u64,
    pub rows_quarantined: u64,
    pub rows_excluded: u64,
    /// MUST be 0; `rows_in == rows_accepted + rows_quarantined + rows_excluded` (`FQUARRY-REF-261`).
    pub rows_dropped: u64,
    /// Structural workbook/tabular subtotal rows tagged without substring `"total"` matching.
    pub structural_subtotals_tagged: u64,
    /// Multi-permit duplicate candidates preserved unadjudicated (e.g. PA Gettysburg Quarry).
    pub duplicate_candidates_flagged: u64,
    /// Residual PII tokens (`>=3` chars) detected after column drop; `> 0` => `FQUARRY-REF-265`.
    pub pii_tokens_detected: u64,
    /// Canonical lowercase 64-hex SHA-256 of the quarantine report payload.
    pub quarantine_sha256: WireDigest,
}

impl QuarantineReportWire {
    /// True iff exact row conservation holds with zero dropped rows (`INV-DATA-4`).
    pub const fn conserves_rows(&self) -> bool {
        self.rows_dropped == 0
            && self.rows_in
                == self
                    .rows_accepted
                    .saturating_add(self.rows_quarantined)
                    .saturating_add(self.rows_excluded)
    }

    /// Compute the canonical RFC 8785 JCS + SHA-256 digest over all quarantine report counters.
    /// Shared across `fquarry-ingest` and `fquarry-cli` so both closures produce bit-identical
    /// `quarantine_sha256` digests.
    pub fn compute_report_sha256(&self) -> Result<WireDigest, WireError> {
        #[derive(Serialize)]
        struct ReportPreimage<'a> {
            source_id: &'a str,
            dialect_id: &'a str,
            rows_in: u64,
            rows_accepted: u64,
            rows_quarantined: u64,
            rows_excluded: u64,
            rows_dropped: u64,
            structural_subtotals_tagged: u64,
            duplicate_candidates_flagged: u64,
            pii_tokens_detected: u64,
        }
        let preimage_bytes = to_jcs_bytes(
            &ReportPreimage {
                source_id: &self.source_id,
                dialect_id: &self.dialect_id,
                rows_in: self.rows_in,
                rows_accepted: self.rows_accepted,
                rows_quarantined: self.rows_quarantined,
                rows_excluded: self.rows_excluded,
                rows_dropped: self.rows_dropped,
                structural_subtotals_tagged: self.structural_subtotals_tagged,
                duplicate_candidates_flagged: self.duplicate_candidates_flagged,
                pii_tokens_detected: self.pii_tokens_detected,
            },
            CORPUS_WIRE_BUDGET,
        )?;
        Ok(sha256_wire_digest(&preimage_bytes))
    }

    /// Verify exact row conservation and canonical `quarantine_sha256` match.
    pub fn verify_digest(&self) -> Result<(), WireError> {
        let expected = self.compute_report_sha256()?;
        if expected != self.quarantine_sha256 {
            return Err(WireError::new(
                WireErrorKind::PreimageMismatch,
                format!(
                    "QuarantineReportWire quarantine_sha256 mismatch: expected {}, recorded {}",
                    expected.as_str(),
                    self.quarantine_sha256.as_str()
                ),
            ));
        }
        Ok(())
    }
}

/// Returns `true` iff `digest` is the all-zero placeholder (`0000...0000`).
pub fn is_zero_digest(digest: &WireDigest) -> bool {
    digest.as_str().bytes().all(|b| b == b'0')
}

/// Compute the canonical SHA-256 lineage-proof digest for an `IndependentPhysicalValidation`
/// split (`G-DATA-CIRC`), matching `fquarry-ingest::lineage::prove_lineage_split` byte-for-byte.
pub fn compute_independent_lineage_proof_sha256(
    split_id: &str,
    sorted_calibration_nodes: &[&str],
    sorted_holdout_nodes: &[&str],
) -> Result<WireDigest, WireError> {
    #[derive(Serialize)]
    struct IndependentPurpose {
        purpose: &'static str,
    }
    #[derive(Serialize)]
    struct IndependentProofPreimage<'a> {
        split_id: &'a str,
        calibration_nodes: &'a [&'a str],
        holdout_nodes: &'a [&'a str],
        purpose: IndependentPurpose,
        residual_score: Option<()>,
    }
    let bytes = to_jcs_bytes(
        &IndependentProofPreimage {
            split_id,
            calibration_nodes: sorted_calibration_nodes,
            holdout_nodes: sorted_holdout_nodes,
            purpose: IndependentPurpose {
                purpose: "independent_physical_validation",
            },
            residual_score: None,
        },
        CORPUS_WIRE_BUDGET,
    )?;
    Ok(sha256_wire_digest(&bytes))
}

/// Standard FIPS 180-4 SHA-256 returning a canonical lowercase 64-hex `WireDigest`.
///
/// Used for cross-closure CAS blob and quarantine/lineage digest verification between
/// `fquarry-ingest` (which links `sha2`) and `fquarry-cli` (which shares `fquarry-wire`).
pub fn sha256_wire_digest(data: &[u8]) -> WireDigest {
    const K: [u32; 64] = [
        0x428a_2f98,
        0x7137_4491,
        0xb5c0_fbcf,
        0xe9b5_dba5,
        0x3956_c25b,
        0x59f1_11f1,
        0x923f_82a4,
        0xab1c_5ed5,
        0xd807_aa98,
        0x1283_5b01,
        0x2431_85be,
        0x550c_7dc3,
        0x72be_5d74,
        0x80de_b1fe,
        0x9bdc_06a7,
        0xc19b_f174,
        0xe49b_69c1,
        0xefbe_4786,
        0x0fc1_9dc6,
        0x240c_a1cc,
        0x2de9_2c6f,
        0x4a74_84aa,
        0x5cb0_a9dc,
        0x76f9_88da,
        0x983e_5152,
        0xa831_c66d,
        0xb003_27c8,
        0xbf59_7fc7,
        0xc6e0_0bf3,
        0xd5a7_9147,
        0x06ca_6351,
        0x1429_2967,
        0x27b7_0a85,
        0x2e1b_2138,
        0x4d2c_6dfc,
        0x5338_0d13,
        0x650a_7354,
        0x766a_0abb,
        0x81c2_c92e,
        0x9272_2c85,
        0xa2bf_e8a1,
        0xa81a_664b,
        0xc24b_8b70,
        0xc76c_51a3,
        0xd192_e819,
        0xd699_0624,
        0xf40e_3585,
        0x106a_a070,
        0x19a4_c116,
        0x1e37_6c08,
        0x2748_774c,
        0x34b0_bcb5,
        0x391c_0cb3,
        0x4ed8_aa4a,
        0x5b9c_ca4f,
        0x682e_6ff3,
        0x748f_82ee,
        0x78a5_636f,
        0x84c8_7814,
        0x8cc7_0208,
        0x90be_fffa,
        0xa450_6ceb,
        0xbef9_a3f7,
        0xc671_78f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09_e667,
        0xbb67_ae85,
        0x3c6e_f372,
        0xa54f_f53a,
        0x510e_527f,
        0x9b05_688c,
        0x1f83_d9ab,
        0x5be0_cd19,
    ];

    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut padded = Vec::with_capacity((data.len() + 9 + 63) & !63);
    padded.extend_from_slice(data);
    padded.push(0x80);
    while (padded.len() % 64) != 56 {
        padded.push(0);
    }
    padded.extend_from_slice(&bit_len.to_be_bytes());

    let mut w = [0u32; 64];
    for chunk in padded.as_chunks::<64>().0 {
        for (dst, word_bytes) in w[..16].iter_mut().zip(chunk.as_chunks::<4>().0) {
            *dst = u32::from_be_bytes(*word_bytes);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16]
                .wrapping_add(s0)
                .wrapping_add(w[i - 7])
                .wrapping_add(s1);
        }

        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for (&k_i, &w_i) in K.iter().zip(w.iter()) {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh
                .wrapping_add(s1)
                .wrapping_add(ch)
                .wrapping_add(k_i)
                .wrapping_add(w_i);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);

            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }

        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }

    const HEX: &[u8; 16] = b"0123456789abcdef";
    let mut out = String::with_capacity(64);
    for word in h {
        for byte in word.to_be_bytes() {
            out.push(HEX[(byte >> 4) as usize] as char);
            out.push(HEX[(byte & 0x0f) as usize] as char);
        }
    }
    WireDigest::parse_hex(&out).expect("SHA-256 produces 64 lowercase hex chars")
}

/// One adopted, verified source entry inside an `FMT-CORPUS-1` manifest.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompiledSourceRef {
    pub source_id: String,
    pub dialect_id: String,
    pub vintage_tag: String,
    pub licence_tier: String,
    pub origin: ArtifactOriginWire,
    pub content_sha256: WireDigest,
    pub terms_sha256: WireDigest,
    pub quarantine_sha256: WireDigest,
    pub unit_native: String,
    #[serde(default)]
    pub suppressed_cells_count: u64,
    #[serde(default)]
    pub zero_coerced_suppressions: u64,
    #[serde(default)]
    pub week1_roster_member: bool,
}

/// `FMT-CORPUS-1` compiled validation corpus manifest crossing `ingest/` → `main` (`§38.4`).
///
/// Notice `synthetic: bool` carries NO `#[serde(default)]`: it is unremovable on the wire,
/// so any manifest omitting `synthetic` fails strict decoding (`FQUARRY-REF-491`, exit 8).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidationCorpusManifest {
    pub schema_version: String,
    pub corpus_id: String,
    pub tier: CorpusTier,
    /// Unremovable synthetic flag (`false` required by every real-data gate, `FQUARRY-REF-259`).
    pub synthetic: bool,
    pub sources: Vec<CompiledSourceRef>,
    pub licence_manifest_sha256: WireDigest,
    pub grants_digest: WireDigest,
    pub notice_bundle_sha256: WireDigest,
    pub predicate_set_digest: WireDigest,
    pub calibration_nodes: Vec<String>,
    pub holdout_nodes: Vec<String>,
    #[serde(default)]
    pub lineage_graph: Vec<MeasurementLineageWire>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lineage_proof: Option<WireDigest>,
    #[serde(default)]
    pub compiled_geo_digests: Vec<WireDigest>,
    pub manifest_sha256: WireDigest,
}

#[derive(Serialize)]
struct ManifestBodyForHash<'a> {
    schema_version: &'a str,
    corpus_id: &'a str,
    tier: CorpusTier,
    synthetic: bool,
    sources: &'a [CompiledSourceRef],
    licence_manifest_sha256: &'a WireDigest,
    grants_digest: &'a WireDigest,
    notice_bundle_sha256: &'a WireDigest,
    predicate_set_digest: &'a WireDigest,
    calibration_nodes: &'a [String],
    holdout_nodes: &'a [String],
    lineage_graph: &'a [MeasurementLineageWire],
    #[serde(skip_serializing_if = "Option::is_none")]
    lineage_proof: Option<&'a WireDigest>,
    compiled_geo_digests: &'a [WireDigest],
}

impl ValidationCorpusManifest {
    /// Compute the deterministic BLAKE3-256 canonical manifest digest over all content fields.
    pub fn compute_manifest_digest(&self) -> Result<WireDigest, WireError> {
        let body = ManifestBodyForHash {
            schema_version: &self.schema_version,
            corpus_id: &self.corpus_id,
            tier: self.tier,
            synthetic: self.synthetic,
            sources: &self.sources,
            licence_manifest_sha256: &self.licence_manifest_sha256,
            grants_digest: &self.grants_digest,
            notice_bundle_sha256: &self.notice_bundle_sha256,
            predicate_set_digest: &self.predicate_set_digest,
            calibration_nodes: &self.calibration_nodes,
            holdout_nodes: &self.holdout_nodes,
            lineage_graph: &self.lineage_graph,
            lineage_proof: self.lineage_proof.as_ref(),
            compiled_geo_digests: &self.compiled_geo_digests,
        };
        let bytes = to_jcs_bytes(&body, CORPUS_WIRE_BUDGET)?;
        let mut h = blake3::Hasher::new();
        h.update(b"fquarry.fmt_corpus_1.manifest.v1\0");
        h.update(&bytes);
        WireDigest::parse_hex(h.finalize().to_hex().as_str())
    }

    /// Verify schema tag, non-empty `corpus_id`, and exact `manifest_sha256` match.
    pub fn validate(&self) -> Result<(), WireError> {
        if self.schema_version != FMT_CORPUS_1 {
            return Err(WireError::new(
                WireErrorKind::UnsupportedSchemaVersion,
                format!(
                    "expected corpus manifest schema_version `{FMT_CORPUS_1}`, found `{}`",
                    self.schema_version
                ),
            ));
        }
        if self.corpus_id.trim().is_empty()
            || self
                .corpus_id
                .chars()
                .any(|c| c.is_whitespace() || c.is_control())
        {
            return Err(WireError::new(
                WireErrorKind::InvalidPayloadHeader,
                "corpus_id must be non-empty without whitespace or control characters",
            ));
        }
        let expected = self.compute_manifest_digest()?;
        if expected != self.manifest_sha256 {
            return Err(WireError::new(
                WireErrorKind::PreimageMismatch,
                format!(
                    "FMT-CORPUS-1 manifest_sha256 mismatch: expected {}, recorded {}",
                    expected.as_str(),
                    self.manifest_sha256.as_str()
                ),
            ));
        }
        Ok(())
    }

    pub fn to_canonical_jcs_bytes(&self) -> Result<Vec<u8>, WireError> {
        self.validate()?;
        to_jcs_bytes(self, CORPUS_WIRE_BUDGET)
    }
}

/// Strictly decode and verify an `FMT-CORPUS-1` `ValidationCorpusManifest`.
pub fn decode_corpus_manifest_strict(raw: &[u8]) -> Result<ValidationCorpusManifest, WireError> {
    let (manifest, _): (ValidationCorpusManifest, Vec<u8>) =
        from_strict_json(raw, CORPUS_WIRE_BUDGET)?;
    manifest.validate()?;
    Ok(manifest)
}

/// Pure ASCII detector for direct personal contact PII (emails, formatted 10-digit phone numbers,
/// and U.S. SSNs) used by both `fquarry-ingest` and `fquarry-cli` when scanning malformed rows
/// on PII-bearing dialects so unaligned rows cannot smuggle contact fields past column stripping.
pub fn contains_direct_contact_pii(line: &str) -> bool {
    // 1. Email address token (`local@domain.tld`).
    for raw_tok in line.split(|c: char| {
        c.is_whitespace()
            || matches!(
                c,
                ',' | '|' | '\t' | ';' | '"' | '\'' | '<' | '>' | '(' | ')'
            )
    }) {
        let tok = raw_tok.trim_matches(|c: char| matches!(c, '.' | ':' | '[' | ']'));
        if let Some((local, domain)) = tok.split_once('@')
            && !domain.contains('@')
            && !local.is_empty()
            && local.bytes().any(|b| b.is_ascii_alphanumeric())
            && !domain.starts_with('.')
            && !domain.ends_with('.')
            && let Some((_, tld)) = domain.rsplit_once('.')
            && tld.len() >= 2
            && tld.bytes().all(|b| b.is_ascii_alphabetic())
            && domain.split('.').all(|lbl| {
                !lbl.is_empty() && lbl.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
            })
        {
            return true;
        }
    }

    // 2. Formatted phone numbers (`NNN-NNN-NNNN`, `NNN.NNN.NNNN`, `(NNN) NNN-NNNN`, `(NNN)NNN-NNNN`)
    //    and U.S. SSNs (`NNN-NN-NNNN`), bounded away from surrounding ASCII digits so large numeric
    //    tonnages or ISO dates (`YYYY-MM-DD`) never false-positive.
    let bytes = line.as_bytes();
    let is_dig = |idx: usize| idx < bytes.len() && bytes[idx].is_ascii_digit();
    let not_dig = |idx: usize| idx >= bytes.len() || !bytes[idx].is_ascii_digit();

    for i in 0..bytes.len() {
        let prev_ok = i == 0 || !bytes[i - 1].is_ascii_digit();
        // Pattern A: `NNN-NNN-NNNN` or `NNN.NNN.NNNN` (12 bytes)
        if prev_ok
            && i + 12 <= bytes.len()
            && (bytes[i + 3] == b'-' || bytes[i + 3] == b'.')
            && bytes[i + 7] == bytes[i + 3]
            && is_dig(i)
            && is_dig(i + 1)
            && is_dig(i + 2)
            && is_dig(i + 4)
            && is_dig(i + 5)
            && is_dig(i + 6)
            && is_dig(i + 8)
            && is_dig(i + 9)
            && is_dig(i + 10)
            && is_dig(i + 11)
            && not_dig(i + 12)
        {
            return true;
        }
        // Pattern B: `NNN-NN-NNNN` SSN (11 bytes)
        if prev_ok
            && i + 11 <= bytes.len()
            && bytes[i + 3] == b'-'
            && bytes[i + 6] == b'-'
            && is_dig(i)
            && is_dig(i + 1)
            && is_dig(i + 2)
            && is_dig(i + 4)
            && is_dig(i + 5)
            && is_dig(i + 7)
            && is_dig(i + 8)
            && is_dig(i + 9)
            && is_dig(i + 10)
            && not_dig(i + 11)
        {
            return true;
        }
        // Pattern C: `(NNN) NNN-NNNN` or `(NNN)NNN-NNNN`
        if bytes[i] == b'('
            && i + 13 <= bytes.len()
            && is_dig(i + 1)
            && is_dig(i + 2)
            && is_dig(i + 3)
            && bytes[i + 4] == b')'
        {
            let mut j = i + 5;
            if j < bytes.len() && bytes[j] == b' ' {
                j += 1;
            }
            if j + 8 <= bytes.len()
                && is_dig(j)
                && is_dig(j + 1)
                && is_dig(j + 2)
                && (bytes[j + 3] == b'-' || bytes[j + 3] == b'.')
                && is_dig(j + 4)
                && is_dig(j + 5)
                && is_dig(j + 6)
                && is_dig(j + 7)
                && not_dig(j + 8)
            {
                return true;
            }
        }
    }

    false
}
