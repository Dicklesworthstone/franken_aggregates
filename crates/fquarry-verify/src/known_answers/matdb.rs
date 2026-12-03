//! `BD-021.08` (`GATE-MATDB-01` M0): one lawful synthetic positive dual pack
//! (`v3 material-tsv-v1` + separate `v1 constitutive-v1` under pinned `xtask matdb-pack`
//! semantics v13), `MATDB-02` two-program selector index, 5/5 registered negatives
//! (`MATDB-N1..N5`), separate date-moving swapped-claim integrity control (`MATDB-I1`),
//! and mutated controls (`§18.8`, `§37.4–37.7`, `INV-SUB-2`, `INV-QUAL-3`, `G-QUAL-3`).
//!
//! Ownership note (`§18.4 DESIGN`, `§37.4`):
//! - `AggdbBundleManifest`, `CatalogClaimIdentity`, and `AggdbReadReceipt` here are
//!   fixture-local mirrors inside `fquarry-verify`; production types land in M1 under `BD-026`.
//! - Never imports or reuses producer code (`ADR-VERIFY-06` implementation independence).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;
use crate::oracles::pin_build::{FRANKENSIM_PIN_COMMIT, m0_gate_verify_03_fixtures};
use crate::plan_evidence::SourcePin;

/// Fixed M0 cut identifier for `GATE-MATDB-01`.
pub const GATE_MATDB_01_M0_CUT: &str = "cut.m0.gate_matdb_01.v1";

/// Pinned `xtask matdb-pack` compiler semantics version (`§18.8`, `§37.4`).
pub const COMPILER_SEMANTICS_VERSION_13: u32 = 13;

/// Refusal codes from §18.6 & §37.6 (every refusal is exit 3).
pub const FQUARRY_REF_204: &str = "FQUARRY-REF-204";
pub const FQUARRY_REF_210: &str = "FQUARRY-REF-210";
pub const FQUARRY_REF_872: &str = "FQUARRY-REF-872";
pub const FQUARRY_REF_873: &str = "FQUARRY-REF-873";

/// Typed refusal emitted by `GATE-MATDB-01` checks.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatdbRefusal {
    pub code: String,
    pub exit_code: u8,
    pub reason: String,
    pub detail: String,
    pub date_moving_integrity_failure: bool,
}

impl MatdbRefusal {
    pub fn ref872(reason: &'static str, detail: impl Into<String>, integrity: bool) -> Self {
        Self {
            code: FQUARRY_REF_872.to_owned(),
            exit_code: 3,
            reason: reason.to_owned(),
            detail: detail.into(),
            date_moving_integrity_failure: integrity,
        }
    }

    pub fn ref873(reason: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_873.to_owned(),
            exit_code: 3,
            reason: reason.to_owned(),
            detail: detail.into(),
            date_moving_integrity_failure: false,
        }
    }

    pub fn ref204(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_204.to_owned(),
            exit_code: 3,
            reason: "numeric_cote_unit_unverified".to_owned(),
            detail: detail.into(),
            date_moving_integrity_failure: false,
        }
    }

    pub fn ref210(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_210.to_owned(),
            exit_code: 3,
            reason: "unsupported_matdb_colour_promotion".to_owned(),
            detail: detail.into(),
            date_moving_integrity_failure: false,
        }
    }

    pub fn parity_fail(reason: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_873.to_owned(),
            exit_code: 8,
            reason: reason.to_owned(),
            detail: detail.into(),
            date_moving_integrity_failure: false,
        }
    }
}

impl fmt::Display for MatdbRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (exit {}, {}): {}", self.code, self.exit_code, self.reason, self.detail)
    }
}

impl std::error::Error for MatdbRefusal {}

/// Evidence/colour class for a matdb/aggdb answer (`INV-QUAL-3`, `E323-E325`).
/// Answers from `aggdb`/`matdb` are strictly capped at `Estimated`; promoting to `Validated`
/// refuses `FQUARRY-REF-210` (exit 3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum MatdbAnswerClass {
    Assertion = 0,
    Estimated = 1,
    Validated = 2,
}

impl MatdbAnswerClass {
    /// Enforce the `INV-QUAL-3` `Estimated` ceiling (`MATDB-N5`).
    pub fn check_matdb_ceiling(self) -> Result<Self, MatdbRefusal> {
        if self > Self::Estimated {
            return Err(MatdbRefusal::ref210(format!(
                "aggdb/matdb answers are capped at Estimated; promotion to {:?} is refused (INV-QUAL-3)",
                self
            )));
        }
        Ok(self)
    }
}

/// Supported source profiles in `xtask matdb-pack` semantics v13 (`§37.4`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SourceProfile {
    #[serde(rename = "material-tsv-v1")]
    MaterialTsvV1,
    #[serde(rename = "constitutive-v1")]
    ConstitutiveV1,
}

/// Classified component pack kind returned by [`classify_manifest_header_and_profiles`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClassifiedPackKind {
    MaterialPackV3,
    ConstitutivePackV1,
}

/// Independent manifest-header and source-profile classifier (`v1`–`v9`, semantics v13,
/// `matdb_pack.rs:1485-1504`, `E316`, `MATDB-N1`).
///
/// Enforces:
/// - Header must be `frankensim.matdb-manifest.vN` with `1 <= N <= 9`;
/// - `redistribution` MUST equal `"permitted"` (`E316`, else `redistribution_refused` -> `873`);
/// - Profiles list must be non-empty and homogeneous (zero mixed profiles -> `873`);
/// - Any `v2..=v9` manifest declaring `constitutive-v1` -> `FQUARRY-REF-873` (exit 3);
/// - `v1` requires `constitutive-v1`, `v3` requires `material-tsv-v1`.
pub fn classify_manifest_header_and_profiles(
    header: &str,
    profiles: &[SourceProfile],
    redistribution: &str,
) -> Result<ClassifiedPackKind, MatdbRefusal> {
    if redistribution != "permitted" {
        return Err(MatdbRefusal::ref873(
            "redistribution_refused",
            format!("redistribution `{redistribution}` != `permitted` (E316)"),
        ));
    }
    let Some(ver_str) = header.strip_prefix("frankensim.matdb-manifest.v") else {
        return Err(MatdbRefusal::ref873(
            "invalid_manifest_header",
            format!("unrecognized manifest header `{header}`"),
        ));
    };
    let ver: u32 = ver_str.parse().map_err(|_| {
        MatdbRefusal::ref873(
            "invalid_manifest_version",
            format!("manifest header version `{ver_str}` is not a valid integer"),
        )
    })?;
    if !(1..=9).contains(&ver) {
        return Err(MatdbRefusal::ref873(
            "unsupported_manifest_version",
            format!("compiler semantics v13 accepts headers v1..=v9, got v{ver}"),
        ));
    }
    if profiles.is_empty() {
        return Err(MatdbRefusal::ref873(
            "empty_source_profiles",
            "pack manifest declares zero source profiles",
        ));
    }
    let unique: BTreeSet<SourceProfile> = profiles.iter().copied().collect();
    if unique.len() > 1 {
        return Err(MatdbRefusal::ref873(
            "mixed_source_profiles",
            format!("mixed source profiles {:?} in one pack are forbidden (MATDB-N1)", unique),
        ));
    }
    let profile = profiles[0];
    if ver >= 2 && profile == SourceProfile::ConstitutiveV1 {
        return Err(MatdbRefusal::ref873(
            "v2plus_constitutive_profile",
            format!("v{ver} manifest declaring constitutive-v1 is refused (MATDB-N1, ADJ-X1-1)"),
        ));
    }
    match (ver, profile) {
        (1, SourceProfile::ConstitutiveV1) => Ok(ClassifiedPackKind::ConstitutivePackV1),
        (3, SourceProfile::MaterialTsvV1) => Ok(ClassifiedPackKind::MaterialPackV3),
        _ => Err(MatdbRefusal::ref873(
            "header_profile_mismatch",
            format!("manifest v{ver} does not match profile {:?}", profile),
        )),
    }
}

/// Fixture-local mirror of `CatalogClaimIdentity` (`§18.4`, `§37.4`; production owner: BD-026 M1).
/// Leading zeros in `producer_code` and `material_code` (e.g. `"0050317"`, `"018"`) are
/// preserved verbatim as strings.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CatalogClaimIdentity {
    pub agency_catalog_program: String,
    pub producer_code: String,
    pub material_code: String,
    pub property_name: String,
}

impl CatalogClaimIdentity {
    /// Enforce all mandatory identity fields (`MATDB-N3`, `FQUARRY-REF-872`, exit 3).
    pub fn validate(&self) -> Result<(), MatdbRefusal> {
        if self.agency_catalog_program.trim().is_empty() {
            return Err(MatdbRefusal::ref872(
                "missing_selector_field",
                "CatalogClaimIdentity missing mandatory `agency_catalog_program` (MATDB-N3)",
                false,
            ));
        }
        if self.producer_code.trim().is_empty() {
            return Err(MatdbRefusal::ref872(
                "missing_selector_field",
                "CatalogClaimIdentity missing mandatory `producer_code` (MATDB-N3)",
                false,
            ));
        }
        if self.material_code.trim().is_empty() {
            return Err(MatdbRefusal::ref872(
                "missing_selector_field",
                "CatalogClaimIdentity missing mandatory `material_code` (MATDB-N3)",
                false,
            ));
        }
        if self.property_name.trim().is_empty() {
            return Err(MatdbRefusal::ref872(
                "missing_selector_field",
                "CatalogClaimIdentity missing mandatory `property_name` (MATDB-N3)",
                false,
            ));
        }
        Ok(())
    }
}

/// One source record transcribed independently for M0 `MATDB-01` / `MATDB-02` verification.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceMaterialRecord {
    pub claim_id: String,
    pub identity: CatalogClaimIdentity,
    pub value_raw: String,
    pub unit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_flag: Option<String>,
    pub source_locator: String,
    pub unit_verified: bool,
    pub is_cote_field: bool,
}

/// One constitutive record for the separate `v1 constitutive-v1` pack.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceConstitutiveRecord {
    pub claim_id: String,
    pub model: String,
    pub parameter: String,
    pub value_raw: String,
    pub unit: String,
    pub validity_range: String,
    pub source_locator: String,
}

/// One entry in the canonical selector index (`§37.4`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SelectorIndexEntry {
    pub identity: CatalogClaimIdentity,
    pub material_pack_digest: WireDigest,
    pub claim_id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_flag: Option<String>,
}

/// Canonical sorted selector index with its exact BLAKE3-256 `selector_index_digest`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CanonicalSelectorIndex {
    pub entries: Vec<SelectorIndexEntry>,
    pub selector_index_digest: WireDigest,
}

/// Canonicalize selector-index entries into byte-stable sorted order, rejecting missing
/// mandatory fields (`MATDB-N3`) and duplicate or ambiguous keys (`FQUARRY-REF-872`, exit 3).
pub fn canonicalize_selector_index(
    raw_entries: &[SelectorIndexEntry],
) -> Result<CanonicalSelectorIndex, MatdbRefusal> {
    if raw_entries.is_empty() {
        return Err(MatdbRefusal::ref872(
            "empty_selector_index",
            "selector index must contain at least one entry",
            false,
        ));
    }
    let mut seen_keys: BTreeSet<CatalogClaimIdentity> = BTreeSet::new();
    let mut entries = raw_entries.to_vec();
    for e in &entries {
        e.identity.validate()?;
        if e.claim_id.trim().is_empty() {
            return Err(MatdbRefusal::ref872(
                "missing_claim_id",
                "selector index entry has empty claim_id",
                false,
            ));
        }
        if !seen_keys.insert(e.identity.clone()) {
            return Err(MatdbRefusal::ref872(
                "duplicate_or_ambiguous_selector_key",
                format!(
                    "duplicate or ambiguous selector key {:?} in selector index",
                    e.identity
                ),
                false,
            ));
        }
    }
    entries.sort();
    let jcs = to_jcs_bytes(&entries, VERIFY_BUDGET).map_err(|e| {
        MatdbRefusal::ref872("index_canonicalization_failed", e.to_string(), false)
    })?;
    let selector_index_digest = blake3_wire_digest(&jcs);
    Ok(CanonicalSelectorIndex {
        entries,
        selector_index_digest,
    })
}

/// Compiled native pack blob produced deterministically by `compile_component_pack`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CompiledMatdbPack {
    pub header: String,
    pub profile: SourceProfile,
    pub redistribution: String,
    pub synthetic: bool,
    pub compiler_semantics_version: u32,
    pub canonical_bytes: Vec<u8>,
    pub pack_digest: WireDigest,
    pub compiled_claims: BTreeMap<String, SourceMaterialRecord>,
}

/// Deterministically compile a material pack (`v3 material-tsv-v1`) from source records,
/// checking header/profile/redistribution first (`E316`, `MATDB-N1`).
pub fn compile_material_pack_v3(
    header: &str,
    profiles: &[SourceProfile],
    redistribution: &str,
    records: &[SourceMaterialRecord],
) -> Result<CompiledMatdbPack, MatdbRefusal> {
    let kind = classify_manifest_header_and_profiles(header, profiles, redistribution)?;
    if kind != ClassifiedPackKind::MaterialPackV3 {
        return Err(MatdbRefusal::ref873(
            "expected_material_pack_v3",
            "expected v3 material-tsv-v1 pack",
        ));
    }
    let mut claims = BTreeMap::new();
    for rec in records {
        rec.identity.validate()?;
        if claims.insert(rec.claim_id.clone(), rec.clone()).is_some() {
            return Err(MatdbRefusal::ref872(
                "duplicate_claim_id",
                format!("duplicate claim_id `{}` in material pack", rec.claim_id),
                false,
            ));
        }
    }
    let jcs = to_jcs_bytes(&claims, VERIFY_BUDGET)
        .map_err(|e| MatdbRefusal::ref873("pack_encode_failed", e.to_string()))?;
    let pack_digest = blake3_wire_digest(&jcs);
    Ok(CompiledMatdbPack {
        header: header.to_owned(),
        profile: SourceProfile::MaterialTsvV1,
        redistribution: redistribution.to_owned(),
        synthetic: true,
        compiler_semantics_version: COMPILER_SEMANTICS_VERSION_13,
        canonical_bytes: jcs,
        pack_digest,
        compiled_claims: claims,
    })
}

/// Deterministically compile the separate constitutive pack (`v1 constitutive-v1`, `ADJ-X1-1`).
pub fn compile_constitutive_pack_v1(
    header: &str,
    profiles: &[SourceProfile],
    redistribution: &str,
    records: &[SourceConstitutiveRecord],
) -> Result<(Vec<u8>, WireDigest), MatdbRefusal> {
    let kind = classify_manifest_header_and_profiles(header, profiles, redistribution)?;
    if kind != ClassifiedPackKind::ConstitutivePackV1 {
        return Err(MatdbRefusal::ref873(
            "expected_constitutive_pack_v1",
            "expected v1 constitutive-v1 pack",
        ));
    }
    let mut by_id = BTreeMap::new();
    for r in records {
        by_id.insert(r.claim_id.clone(), r.clone());
    }
    let jcs = to_jcs_bytes(&by_id, VERIFY_BUDGET)
        .map_err(|e| MatdbRefusal::ref873("constitutive_encode_failed", e.to_string()))?;
    let digest = blake3_wire_digest(&jcs);
    Ok((jcs, digest))
}

/// Fixture-local mirror of `AggdbBundleManifest` (`§18.4`, `§37.4`; production owner: BD-026 M1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggdbBundleManifest {
    pub bundle_id: String,
    pub synthetic: bool,
    pub source_root_digest: WireDigest,
    pub material_pack_v3_digest: WireDigest,
    pub constitutive_pack_v1_digest: WireDigest,
    pub selector_index_digest: WireDigest,
    pub compiler_pin: SourcePin,
    pub compiler_binary: WireDigest,
    pub compiler_semantics_version: u32,
    pub edition: String,
    pub usage_receipt_blake3: WireDigest,
    pub licence_tier: String,
    pub rights: String,
}

impl AggdbBundleManifest {
    pub fn digest(&self) -> WireDigest {
        let jcs = to_jcs_bytes(self, VERIFY_BUDGET).expect("canonical AggdbBundleManifest");
        blake3_wire_digest(&jcs)
    }
}

/// Fixture-local mirror of `AggdbReadReceipt` (`§37.4`; production owner: BD-026 M1).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggdbReadReceipt {
    pub bundle: WireDigest,
    pub query: WireDigest,
    pub claim: String,
    pub source: String,
    pub value_raw: String,
    pub unit: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub project_flag: Option<String>,
    pub disposition: MatdbAnswerClass,
    /// Full 32-byte (64-hex) BLAKE3 usage digest — never a truncated prefix (`INV-SUB-2`).
    pub digest: WireDigest,
}

/// Query mode for `readback_and_verify` (`MATDB-N4` CoTE raw-only vs numeric rule).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadbackMode {
    RawStringOnly,
    NumericInterpretation,
}

/// Perform full M0 §37.4 readback verification against `manifest`, `index`, `pack`, and
/// independently transcribed `source_records`, enforcing:
/// - `MATDB-N2` (wrong program -> `FQUARRY-REF-872`, exit 3);
/// - `MATDB-N3` (missing selector field -> `FQUARRY-REF-872`, exit 3);
/// - `MATDB-N4` (numeric CoTE with unverified reporting unit -> `FQUARRY-REF-204`, exit 3; raw-only allowed!);
/// - `MATDB-N5` (`Validated` promotion above `Estimated` -> `FQUARRY-REF-210`, exit 3);
/// - `MATDB-I1` (swapped claim mapping -> date-moving `FQUARRY-REF-872`, exit 3);
/// - Dangling claim reference -> `FQUARRY-REF-872` (exit 3);
/// - Compiled pack byte parity check (`blake3(canonical_bytes) == manifest.material_pack_v3_digest`, else exit 8)!
#[allow(clippy::too_many_arguments)]
pub fn readback_and_verify(
    manifest: &AggdbBundleManifest,
    index: &CanonicalSelectorIndex,
    pack: &CompiledMatdbPack,
    transcribed_records: &[SourceMaterialRecord],
    query: &CatalogClaimIdentity,
    mode: ReadbackMode,
    requested_class: MatdbAnswerClass,
) -> Result<AggdbReadReceipt, MatdbRefusal> {
    // 1. Check pack byte parity and selector_index_digest binding (`INV-SUB-2`, exit 8 on tamper).
    let actual_pack_digest = blake3_wire_digest(&pack.canonical_bytes);
    if actual_pack_digest != manifest.material_pack_v3_digest
        || pack.pack_digest != manifest.material_pack_v3_digest
    {
        return Err(MatdbRefusal::parity_fail(
            "compiled_pack_byte_parity_failed",
            format!(
                "compiled material pack bytes digest {} != manifest material_pack_v3_digest {}",
                actual_pack_digest, manifest.material_pack_v3_digest
            ),
        ));
    }
    if index.selector_index_digest != manifest.selector_index_digest {
        return Err(MatdbRefusal::parity_fail(
            "selector_index_digest_mismatch",
            "selector index digest does not match AggdbBundleManifest",
        ));
    }

    // 2. Enforce `Estimated` ceiling (`MATDB-N5`, `INV-QUAL-3` -> `FQUARRY-REF-210`, exit 3).
    let disposition = requested_class.check_matdb_ceiling()?;

    // 3. Validate query identity (`MATDB-N3` -> `FQUARRY-REF-872`, exit 3).
    query.validate()?;

    // 4. Lookup exact identity (`MATDB-N2` wrong program -> `FQUARRY-REF-872`, exit 3).
    let Some(entry) = index.entries.iter().find(|e| &e.identity == query) else {
        return Err(MatdbRefusal::ref872(
            "program_or_selector_not_found",
            format!("no selector entry matches identity {:?} (MATDB-N2)", query),
            false,
        ));
    };

    // 5. Resolve claim_id in compiled native pack (dangling ref -> `FQUARRY-REF-872`, exit 3).
    let Some(compiled) = pack.compiled_claims.get(&entry.claim_id) else {
        return Err(MatdbRefusal::ref872(
            "dangling_claim_reference",
            format!("selector references dangling claim_id `{}`", entry.claim_id),
            false,
        ));
    };

    // 6. MATDB-I1 integrity cross-check: compiled claim identity & flag MUST match index key
    //    AND independently transcribed source record (detects swapped claim mappings!).
    if &compiled.identity != query || compiled.project_flag != entry.project_flag {
        return Err(MatdbRefusal::ref872(
            "swapped_claim_mapping_detected",
            format!(
                "MATDB-I1 integrity violation: selector key {:?} points to claim `{}` belonging to {:?}!",
                query, entry.claim_id, compiled.identity
            ),
            true,
        ));
    }
    let Some(transcribed) = transcribed_records.iter().find(|r| &r.identity == query) else {
        return Err(MatdbRefusal::ref872(
            "missing_transcribed_record",
            format!("no independently transcribed source record for {:?}", query),
            true,
        ));
    };
    if transcribed.claim_id != compiled.claim_id
        || transcribed.value_raw != compiled.value_raw
        || transcribed.unit != compiled.unit
        || transcribed.project_flag != compiled.project_flag
    {
        return Err(MatdbRefusal::ref872(
            "transcribed_record_mismatch",
            format!(
                "readback mismatch vs independent transcription for `{}`",
                compiled.claim_id
            ),
            true,
        ));
    }

    // 7. MATDB-N4: numeric CoTE with unverified reporting unit refuses `FQUARRY-REF-204` (exit 3);
    //    raw-only readback stays allowed!
    if compiled.is_cote_field
        && mode == ReadbackMode::NumericInterpretation
        && !compiled.unit_verified
    {
        return Err(MatdbRefusal::ref204(format!(
            "numeric CoTE use on `{}` refused until OPEN-MATDB-1 verifies reporting unit (raw-only readback allowed)",
            compiled.claim_id
        )));
    }

    let bundle_digest = manifest.digest();
    let query_digest =
        blake3_wire_digest(&to_jcs_bytes(query, VERIFY_BUDGET).expect("canonical query"));
    let receipt_digest = blake3_wire_digest(
        &to_jcs_bytes(
            &(
                &bundle_digest,
                &query_digest,
                &compiled.claim_id,
                &compiled.value_raw,
                &compiled.unit,
            ),
            VERIFY_BUDGET,
        )
        .expect("canonical receipt preimage"),
    );

    Ok(AggdbReadReceipt {
        bundle: bundle_digest,
        query: query_digest,
        claim: compiled.claim_id.clone(),
        source: compiled.source_locator.clone(),
        value_raw: compiled.value_raw.clone(),
        unit: compiled.unit.clone(),
        project_flag: compiled.project_flag.clone(),
        disposition,
        digest: receipt_digest,
    })
}

/// Reject any truncated digest prefix on readback (`INV-SUB-2`, exit 8 parity control).
pub fn verify_full_32_byte_usage_digest(hex_str: &str) -> Result<WireDigest, MatdbRefusal> {
    if hex_str.len() != 64 {
        return Err(MatdbRefusal::parity_fail(
            "digest_prefix_refused",
            format!(
                "usage receipt digest must be a full 64-hex (32-byte) BLAKE3 digest, got {} chars (INV-SUB-2)",
                hex_str.len()
            ),
        ));
    }
    WireDigest::parse_hex(hex_str).map_err(|e| {
        MatdbRefusal::parity_fail("invalid_usage_digest_hex", e.to_string())
    })
}

/// Project-authored M0 synthetic positive record set (`synthetic = true`, `redistribution = permitted`,
/// `§18.8`, `MATDB-01` & `MATDB-02` `0050317/018` BRSQC `31*` vs CRSQC `12` + CoTE raw record).
pub fn m0_synthetic_positive_records() -> (Vec<SourceMaterialRecord>, Vec<SourceConstitutiveRecord>) {
    let mat_records = vec![
        SourceMaterialRecord {
            claim_id: "claim.m0.synth.0050317.018.brsqc.soundness".into(),
            identity: CatalogClaimIdentity {
                agency_catalog_program: "BRSQC".into(),
                producer_code: "0050317".into(),
                material_code: "018".into(),
                property_name: "magnesium_sulfate_soundness_pct".into(),
            },
            value_raw: "31".into(),
            unit: "percent_loss".into(),
            project_flag: Some("*".into()),
            source_locator: "synthetic://m0/matdb/project_authored_v1#row=1".into(),
            unit_verified: true,
            is_cote_field: false,
        },
        SourceMaterialRecord {
            claim_id: "claim.m0.synth.0050317.018.crsqc.soundness".into(),
            identity: CatalogClaimIdentity {
                agency_catalog_program: "CRSQC".into(),
                producer_code: "0050317".into(),
                material_code: "018".into(),
                property_name: "magnesium_sulfate_soundness_pct".into(),
            },
            value_raw: "12".into(),
            unit: "percent_loss".into(),
            project_flag: None,
            source_locator: "synthetic://m0/matdb/project_authored_v1#row=2".into(),
            unit_verified: true,
            is_cote_field: false,
        },
        SourceMaterialRecord {
            claim_id: "claim.m0.synth.0050317.018.crsqc.cote".into(),
            identity: CatalogClaimIdentity {
                agency_catalog_program: "CRSQC".into(),
                producer_code: "0050317".into(),
                material_code: "018".into(),
                property_name: "cote_raw".into(),
            },
            value_raw: "5.4".into(),
            unit: "unverified_cote_reporting_unit".into(),
            project_flag: None,
            source_locator: "synthetic://m0/matdb/project_authored_v1#row=3".into(),
            unit_verified: false,
            is_cote_field: true,
        },
    ];

    let const_records = vec![SourceConstitutiveRecord {
        claim_id: "claim.m0.synth.constitutive.limestone.bond_wi".into(),
        model: "bond_work_index_v1".into(),
        parameter: "wi_kwh_per_st".into(),
        value_raw: "12.5".into(),
        unit: "kWh/st".into(),
        validity_range: "50..1500_um".into(),
        source_locator: "synthetic://m0/constitutive/project_authored_v1#row=1".into(),
    }];

    (mat_records, const_records)
}

/// Build the complete M0 positive dual-pack bundle (`MATDB-01` + `MATDB-02`) twice and verify
/// build-1 == build-2 digest parity!
pub fn build_m0_positive_dual_pack() -> Result<
    (
        AggdbBundleManifest,
        CanonicalSelectorIndex,
        CompiledMatdbPack,
        Vec<SourceMaterialRecord>,
    ),
    MatdbRefusal,
> {
    let (mat_records, const_records) = m0_synthetic_positive_records();
    let fsim = m0_gate_verify_03_fixtures().frankensim_pinned;
    assert_eq!(fsim.pin.commit_or_version, FRANKENSIM_PIN_COMMIT);

    // Build each component pack twice independently and verify identical output digests!
    let mat_b1 = compile_material_pack_v3(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1],
        "permitted",
        &mat_records,
    )?;
    let mat_b2 = compile_material_pack_v3(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1],
        "permitted",
        &mat_records,
    )?;
    if mat_b1.pack_digest != mat_b2.pack_digest {
        return Err(MatdbRefusal::parity_fail(
            "material_pack_nondeterministic",
            "build 1 and build 2 of v3 material-tsv-v1 pack diverged",
        ));
    }

    let (_, const_d1) = compile_constitutive_pack_v1(
        "frankensim.matdb-manifest.v1",
        &[SourceProfile::ConstitutiveV1],
        "permitted",
        &const_records,
    )?;
    let (_, const_d2) = compile_constitutive_pack_v1(
        "frankensim.matdb-manifest.v1",
        &[SourceProfile::ConstitutiveV1],
        "permitted",
        &const_records,
    )?;
    if const_d1 != const_d2 {
        return Err(MatdbRefusal::parity_fail(
            "constitutive_pack_nondeterministic",
            "build 1 and build 2 of v1 constitutive-v1 pack diverged",
        ));
    }

    let raw_index: Vec<SelectorIndexEntry> = mat_records
        .iter()
        .map(|r| SelectorIndexEntry {
            identity: r.identity.clone(),
            material_pack_digest: mat_b1.pack_digest.clone(),
            claim_id: r.claim_id.clone(),
            project_flag: r.project_flag.clone(),
        })
        .collect();
    let index = canonicalize_selector_index(&raw_index)?;

    let source_root_digest = blake3_wire_digest(
        &to_jcs_bytes(&(&mat_records, &const_records), VERIFY_BUDGET)
            .expect("canonical source root"),
    );
    let usage_receipt_blake3 = blake3_wire_digest(
        &to_jcs_bytes(
            &(&source_root_digest, &mat_b1.pack_digest, &const_d1, &index.selector_index_digest),
            VERIFY_BUDGET,
        )
        .expect("canonical usage receipt"),
    );

    let manifest = AggdbBundleManifest {
        bundle_id: "aggdb.m0.synthetic.positive.v1".into(),
        synthetic: true,
        source_root_digest,
        material_pack_v3_digest: mat_b1.pack_digest.clone(),
        constitutive_pack_v1_digest: const_d1,
        selector_index_digest: index.selector_index_digest.clone(),
        compiler_pin: fsim.pin,
        compiler_binary: fsim.binary_digest,
        compiler_semantics_version: COMPILER_SEMANTICS_VERSION_13,
        edition: "m0-synthetic-2026-11-28".into(),
        usage_receipt_blake3,
        licence_tier: "T1PublicDomain".into(),
        rights: "project_authored_synthetic:redistribution=permitted(E316)".into(),
    };

    Ok((manifest, index, mat_b1, mat_records))
}

/// Canonical digest of the M0 `GATE-MATDB-01` registered fixture roster.
pub fn gate_matdb_01_m0_roster_digest() -> WireDigest {
    let (mat, cons) = m0_synthetic_positive_records();
    let jcs = to_jcs_bytes(&(&mat, &cons, GATE_MATDB_01_M0_CUT), VERIFY_BUDGET)
        .expect("canonical matdb roster");
    blake3_wire_digest(&jcs)
}

/// Independent deterministic rerun of `GATE-MATDB-01` M0 wired into `fquarry-verify bundle`.
pub fn rerun_gate_matdb_01_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    let mut mode: Option<&str> = None;
    let mut cut: Option<&str> = None;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--mode" => {
                mode = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            "--cut" => {
                cut = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            other => {
                return Err(VerifyFailure::RerunExecutionFailed {
                    detail: format!("unrecognized GATE-MATDB-01 arg `{other}`"),
                });
            }
        }
    }
    if mode != Some("gate-matdb-01-m0-v1") || cut != Some(GATE_MATDB_01_M0_CUT) {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("unexpected GATE-MATDB-01 mode `{mode:?}` or cut `{cut:?}`"),
        });
    }
    let expected = gate_matdb_01_m0_roster_digest();
    if !inputs
        .iter()
        .any(|inp| inp.name == "gate_matdb_01_roster" && inp.digest == expected)
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "missing or mismatched `gate_matdb_01_roster` pinned input".into(),
        });
    }

    let (manifest, index, pack, records) = build_m0_positive_dual_pack().map_err(|e| {
        VerifyFailure::RerunExecutionFailed {
            detail: e.to_string(),
        }
    })?;

    // MATDB-02 readbacks: BRSQC `31*` vs CRSQC `12`.
    let r_brsqc = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: e.to_string(),
    })?;
    let r_crsqc = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[1].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: e.to_string(),
    })?;

    // Verify all 5 negatives + MATDB-I1 swapped-claim integrity control!
    let n1 = classify_manifest_header_and_profiles(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::ConstitutiveV1],
        "permitted",
    )
    .expect_err("MATDB-N1 must fail");
    let mut wrong_prog = records[0].identity.clone();
    wrong_prog.agency_catalog_program = "UNREGISTERED_PROG".into();
    let n2 = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &wrong_prog,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .expect_err("MATDB-N2 must fail");
    let mut missing_sel = records[0].identity.clone();
    missing_sel.agency_catalog_program.clear();
    let n3 = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &missing_sel,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .expect_err("MATDB-N3 must fail");
    let n4 = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[2].identity,
        ReadbackMode::NumericInterpretation,
        MatdbAnswerClass::Estimated,
    )
    .expect_err("MATDB-N4 must fail");
    let n5 = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Validated,
    )
    .expect_err("MATDB-N5 must fail");

    let mut swapped_entries = index.entries.clone();
    let idx_b = swapped_entries
        .iter()
        .position(|e| e.identity == records[0].identity)
        .expect("BRSQC entry");
    let idx_c = swapped_entries
        .iter()
        .position(|e| e.identity == records[1].identity)
        .expect("CRSQC entry");
    let tmp_claim = swapped_entries[idx_b].claim_id.clone();
    swapped_entries[idx_b].claim_id = swapped_entries[idx_c].claim_id.clone();
    swapped_entries[idx_c].claim_id = tmp_claim;
    let swapped_index = canonicalize_selector_index(&swapped_entries).expect("canonical swapped");
    let mut swapped_manifest = manifest.clone();
    swapped_manifest.selector_index_digest = swapped_index.selector_index_digest.clone();
    let i1 = readback_and_verify(
        &swapped_manifest,
        &swapped_index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .expect_err("MATDB-I1 must fail");

    if n1.code != FQUARRY_REF_873
        || n2.code != FQUARRY_REF_872
        || n3.code != FQUARRY_REF_872
        || n4.code != FQUARRY_REF_204
        || n5.code != FQUARRY_REF_210
        || i1.code != FQUARRY_REF_872
        || !i1.date_moving_integrity_failure
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "GATE-MATDB-01 negative or integrity control code mismatch".into(),
        });
    }

    Ok(vec![
        OutputDigest {
            name: "matdb_01_manifest".into(),
            digest: manifest.digest(),
        },
        OutputDigest {
            name: "matdb_02_brsqc_readback".into(),
            digest: r_brsqc.digest,
        },
        OutputDigest {
            name: "matdb_02_crsqc_readback".into(),
            digest: r_crsqc.digest,
        },
        OutputDigest {
            name: "matdb_negatives_and_i1".into(),
            digest: blake3_wire_digest(
                &to_jcs_bytes(&(&n1, &n2, &n3, &n4, &n5, &i1), VERIFY_BUDGET).expect("jcs"),
            ),
        },
    ])
}
