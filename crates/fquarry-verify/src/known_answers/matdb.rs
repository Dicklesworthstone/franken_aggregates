//! `BD-021.08` (`GATE-MATDB-01` M0): one lawful synthetic positive dual pack
//! (`v3 material-tsv-v1` + separate `v1 constitutive-v1` under pinned `xtask matdb-pack`
//! semantics v13), `MATDB-02` two-program selector index, 5/5 registered negatives
//! (`MATDB-N1..N5`), separate date-moving swapped-claim integrity control (`MATDB-I1`),
//! and 7 mutated controls (`M01..M07`, `§18.8`, `§37.4–37.7`, `INV-SUB-2`, `INV-QUAL-3`,
//! `G-QUAL-3`).
//!
//! Ownership & honesty notes (`§18.4 DESIGN`, `§37.4`, `ADR-VERIFY-06`):
//! - `AggdbBundleManifest`, `CatalogClaimIdentity`, and `AggdbReadReceipt` here are
//!   fixture-local mirrors inside `fquarry-verify`; production types land in M1 under `BD-026`.
//! - Never imports or reuses producer code (`ADR-VERIFY-06` implementation independence).
//! - At M0, `xtask matdb-pack` does not yet exist; `AggdbBundleManifest::dual_build_execution_mode`
//!   explicitly discloses `InProcessVerifierMirrorPendingXtaskMatdbPack` and records the
//!   synthetic M0 placeholder `compiler_binary` digest from `oracles::pin_build` while still
//!   comparing two independently supplied build artifacts via [`verify_dual_pack_builds_parity`].

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use serde::{Deserialize, Serialize};

use crate::gates::bundle::{FixtureProvenance, OutputDigest, PinnedInput, VERIFY_BUDGET};
use crate::gates::verdict::VerifyFailure;
use crate::known_answers::blake3_wire_digest;
use crate::oracles::pin_build::{FRANKENSIM_PIN_COMMIT, m0_gate_verify_03_fixtures};
use crate::plan_evidence::SourcePin;

/// Canonical gate identifier for `BD-021.08` (`GATE-MATDB-01` M0).
pub const GATE_MATDB_01_ID: &str = "GATE-MATDB-01";

/// Canonical BD-017 step-roster identifier for `GATE-MATDB-01` M0.
pub const GATE_MATDB_01_ROSTER_ID: &str = "bd-021.08.gate-matdb-01.m0.v1";

/// Default M0 cut identifier for `GATE-MATDB-01`.
pub const GATE_MATDB_01_M0_CUT: &str = "cut.m0.gate_matdb_01.v1";

/// Pinned `xtask matdb-pack` compiler semantics version (`§18.8`, `§37.4`).
pub const COMPILER_SEMANTICS_VERSION_13: u32 = 13;

/// Registered domain refusal codes from §18.6, §37.6, and `registries/refusals.toml` (exit 3).
pub const FQUARRY_REF_204: &str = "FQUARRY-REF-204";
pub const FQUARRY_REF_210: &str = "FQUARRY-REF-210";
pub const FQUARRY_REF_872: &str = "FQUARRY-REF-872";
pub const FQUARRY_REF_873: &str = "FQUARRY-REF-873";

/// Registered verifier parity / proof-failure refusal code in `registries/refusals.toml` (exit 8).
pub const FQUARRY_REF_233: &str = "FQUARRY-REF-233";

/// Ordered mutated control IDs executed by `rerun_gate_matdb_01_v1` and `gate_matdb_01_case`.
pub const GATE_MATDB_01_MUTATED_CONTROL_IDS: &[&str] =
    &["M01", "M02", "M03", "M04", "M05", "M06", "M07"];

const FROZEN_MATERIAL_RECORDS_RAW: &str =
    include_str!("../../fixtures/known_answers/gate-matdb-01/material_records.json");
const FROZEN_CONSTITUTIVE_RECORDS_RAW: &str =
    include_str!("../../fixtures/known_answers/gate-matdb-01/constitutive_records.json");

/// Frozen M0 synthetic fixture files (`(pinned_input_name, file_name, embedded_raw)`).
pub const FROZEN_MATDB_FIXTURE_FILES: &[(&str, &str, &str)] = &[
    (
        "fixture:material_records",
        "material_records.json",
        FROZEN_MATERIAL_RECORDS_RAW,
    ),
    (
        "fixture:constitutive_records",
        "constitutive_records.json",
        FROZEN_CONSTITUTIVE_RECORDS_RAW,
    ),
];

/// Typed refusal emitted by `GATE-MATDB-01` checks.
///
/// Every `(code, exit_code)` pair matches `registries/refusals.toml`:
/// - `FQUARRY-REF-204`, `210`, `872`, `873` -> exit `3`;
/// - `FQUARRY-REF-233` (verifier parity / proof failure) -> exit `8`.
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

    /// Verifier parity / digest / pin failure (`FQUARRY-REF-233`, exit 8 per `registries/refusals.toml`).
    pub fn parity_fail(reason: &'static str, detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_233.to_owned(),
            exit_code: 8,
            reason: reason.to_owned(),
            detail: detail.into(),
            date_moving_integrity_failure: false,
        }
    }
}

impl fmt::Display for MatdbRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}, {}): {}",
            self.code, self.exit_code, self.reason, self.detail
        )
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

/// Explicit honesty marker recording how the dual-build parity check was executed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DualBuildExecutionMode {
    /// M0 verifier-mirror dual compilation: compares two independently supplied pack builds
    /// in-process via [`verify_dual_pack_builds_parity`]. `compiler_binary` is a synthetic M0
    /// placeholder digest from `oracles::pin_build` pending live `xtask matdb-pack` in M1 (`BD-026`).
    InProcessVerifierMirrorPendingXtaskMatdbPack,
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
            format!(
                "mixed source profiles {:?} in one pack are forbidden (MATDB-N1)",
                unique
            ),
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
    let jcs = to_jcs_bytes(&entries, VERIFY_BUDGET)
        .map_err(|e| MatdbRefusal::ref872("index_canonicalization_failed", e.to_string(), false))?;
    let selector_index_digest = blake3_wire_digest(&jcs);
    Ok(CanonicalSelectorIndex {
        entries,
        selector_index_digest,
    })
}

/// Compiled native pack blob produced deterministically by `compile_material_pack_v3`.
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
    if records.is_empty() {
        return Err(MatdbRefusal::ref872(
            "empty_material_records",
            "material pack must contain at least one record",
            false,
        ));
    }
    let mut claims = BTreeMap::new();
    for rec in records {
        rec.identity.validate()?;
        if rec.claim_id.trim().is_empty()
            || rec.value_raw.trim().is_empty()
            || rec.unit.trim().is_empty()
            || rec.source_locator.trim().is_empty()
        {
            return Err(MatdbRefusal::ref872(
                "missing_material_field",
                "material record carries empty claim_id, value_raw, unit, or source_locator",
                false,
            ));
        }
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
    if records.is_empty() {
        return Err(MatdbRefusal::ref872(
            "empty_constitutive_records",
            "constitutive pack must contain at least one record",
            false,
        ));
    }
    let mut by_id = BTreeMap::new();
    for r in records {
        if r.claim_id.trim().is_empty()
            || r.model.trim().is_empty()
            || r.parameter.trim().is_empty()
            || r.value_raw.trim().is_empty()
            || r.unit.trim().is_empty()
            || r.source_locator.trim().is_empty()
        {
            return Err(MatdbRefusal::ref872(
                "missing_constitutive_field",
                "constitutive record carries empty claim_id, model, parameter, value_raw, unit, or source_locator",
                false,
            ));
        }
        if by_id.insert(r.claim_id.clone(), r.clone()).is_some() {
            return Err(MatdbRefusal::ref872(
                "duplicate_constitutive_claim_id",
                format!("duplicate claim_id `{}` in constitutive pack", r.claim_id),
                false,
            ));
        }
    }
    let jcs = to_jcs_bytes(&by_id, VERIFY_BUDGET)
        .map_err(|e| MatdbRefusal::ref873("constitutive_encode_failed", e.to_string()))?;
    let digest = blake3_wire_digest(&jcs);
    Ok((jcs, digest))
}

/// Compare two independently supplied dual-pack build outputs (`build 1` vs `build 2`), failing
/// closed with `FQUARRY-REF-233` (exit `8`) on any byte or digest divergence (zero `assert_eq!`).
pub fn verify_dual_pack_builds_parity(
    mat_build_1: &CompiledMatdbPack,
    mat_build_2: &CompiledMatdbPack,
    const_build_1: (&[u8], &WireDigest),
    const_build_2: (&[u8], &WireDigest),
) -> Result<(), MatdbRefusal> {
    let actual_m1 = blake3_wire_digest(&mat_build_1.canonical_bytes);
    let actual_m2 = blake3_wire_digest(&mat_build_2.canonical_bytes);
    if actual_m1 != mat_build_1.pack_digest || actual_m2 != mat_build_2.pack_digest {
        return Err(MatdbRefusal::parity_fail(
            "material_pack_self_digest_mismatch",
            "material pack declared digest does not match blake3(canonical_bytes)",
        ));
    }
    if mat_build_1.pack_digest != mat_build_2.pack_digest
        || mat_build_1.canonical_bytes != mat_build_2.canonical_bytes
    {
        return Err(MatdbRefusal::parity_fail(
            "material_pack_nondeterministic",
            format!(
                "build 1 ({}) and build 2 ({}) of v3 material-tsv-v1 pack diverged",
                mat_build_1.pack_digest, mat_build_2.pack_digest
            ),
        ));
    }
    let actual_c1 = blake3_wire_digest(const_build_1.0);
    let actual_c2 = blake3_wire_digest(const_build_2.0);
    if &actual_c1 != const_build_1.1 || &actual_c2 != const_build_2.1 {
        return Err(MatdbRefusal::parity_fail(
            "constitutive_pack_self_digest_mismatch",
            "constitutive pack declared digest does not match blake3(bytes)",
        ));
    }
    if const_build_1.1 != const_build_2.1 || const_build_1.0 != const_build_2.0 {
        return Err(MatdbRefusal::parity_fail(
            "constitutive_pack_nondeterministic",
            format!(
                "build 1 ({}) and build 2 ({}) of v1 constitutive-v1 pack diverged",
                const_build_1.1, const_build_2.1
            ),
        ));
    }
    Ok(())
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
    pub dual_build_execution_mode: DualBuildExecutionMode,
    pub edition: String,
    pub usage_receipt_blake3: WireDigest,
    pub licence_tier: String,
    pub rights: String,
}

impl AggdbBundleManifest {
    /// Canonical BLAKE3-256 digest of the manifest JCS bytes.
    pub fn digest(&self) -> WireDigest {
        let jcs = to_jcs_bytes(self, VERIFY_BUDGET).expect("canonical AggdbBundleManifest");
        blake3_wire_digest(&jcs)
    }

    /// Recompute the canonical `usage_receipt_blake3` binding `(source_root_digest,
    /// material_pack_v3_digest, constitutive_pack_v1_digest, selector_index_digest)`.
    pub fn compute_usage_receipt_blake3(&self) -> WireDigest {
        blake3_wire_digest(
            &to_jcs_bytes(
                &(
                    &self.source_root_digest,
                    &self.material_pack_v3_digest,
                    &self.constitutive_pack_v1_digest,
                    &self.selector_index_digest,
                ),
                VERIFY_BUDGET,
            )
            .expect("canonical usage receipt"),
        )
    }
}

/// Verify constitutive pack bytes against `manifest.constitutive_pack_v1_digest`, decoding
/// them strictly and confirming canonical JCS roundtrip (`FQUARRY-REF-233`, exit `8` on fail).
pub fn verify_constitutive_pack_bytes(
    manifest: &AggdbBundleManifest,
    const_bytes: &[u8],
) -> Result<BTreeMap<String, SourceConstitutiveRecord>, MatdbRefusal> {
    let actual_digest = blake3_wire_digest(const_bytes);
    if actual_digest != manifest.constitutive_pack_v1_digest {
        return Err(MatdbRefusal::parity_fail(
            "constitutive_pack_byte_parity_failed",
            format!(
                "constitutive pack bytes digest {} != manifest constitutive_pack_v1_digest {}",
                actual_digest, manifest.constitutive_pack_v1_digest
            ),
        ));
    }
    let (decoded, _): (BTreeMap<String, SourceConstitutiveRecord>, _) =
        from_strict_json(const_bytes, VERIFY_BUDGET)
            .map_err(|e| MatdbRefusal::parity_fail("constitutive_pack_decode_failed", e.message))?;
    if decoded.is_empty() {
        return Err(MatdbRefusal::parity_fail(
            "constitutive_pack_empty",
            "constitutive pack decoded to zero records",
        ));
    }
    let reencoded = to_jcs_bytes(&decoded, VERIFY_BUDGET)
        .map_err(|e| MatdbRefusal::parity_fail("constitutive_pack_jcs_failed", e.to_string()))?;
    if reencoded != const_bytes {
        return Err(MatdbRefusal::parity_fail(
            "constitutive_pack_non_canonical",
            "constitutive pack bytes are not canonical RFC 8785 JCS",
        ));
    }
    Ok(decoded)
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReadbackMode {
    RawStringOnly,
    NumericInterpretation,
}

/// Perform full M0 §37.4 readback verification against `manifest`, `index`, `pack`, and
/// independently transcribed `source_records`, enforcing:
/// - Synthetic marker, compiler semantics v13, pinned `compiler_pin`, `usage_receipt_blake3`
///   binding, canonical `pack.canonical_bytes` decode + JCS + digest parity, recomputed sorted
///   `selector_index_digest`, and `entry.material_pack_digest` binding -> `FQUARRY-REF-233` (exit 8);
/// - `MATDB-N2` (wrong program -> `FQUARRY-REF-872`, exit 3);
/// - `MATDB-N3` (missing selector field -> `FQUARRY-REF-872`, exit 3);
/// - `MATDB-N4` (numeric CoTE with unverified reporting unit -> `FQUARRY-REF-204`, exit 3; raw-only allowed!);
/// - `MATDB-N5` (`Validated` promotion above `Estimated` -> `FQUARRY-REF-210`, exit 3);
/// - `MATDB-I1` (swapped claim mapping or transcription mismatch on ANY field including
///   `source_locator`, `is_cote_field`, `unit_verified` -> date-moving `FQUARRY-REF-872`, exit 3);
/// - Dangling claim reference -> `FQUARRY-REF-872` (exit 3).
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
    // 1. Fail-closed parity checks (`INV-SUB-2`, `FQUARRY-REF-233`, exit 8 on any tamper).
    if !manifest.synthetic || !pack.synthetic {
        return Err(MatdbRefusal::parity_fail(
            "non_synthetic_m0_bundle_refused",
            "M0 GATE-MATDB-01 bundles must carry synthetic=true on both manifest and pack",
        ));
    }
    if manifest.compiler_semantics_version != COMPILER_SEMANTICS_VERSION_13
        || pack.compiler_semantics_version != COMPILER_SEMANTICS_VERSION_13
    {
        return Err(MatdbRefusal::parity_fail(
            "compiler_semantics_version_mismatch",
            format!(
                "expected compiler semantics v{COMPILER_SEMANTICS_VERSION_13}, got manifest={} pack={}",
                manifest.compiler_semantics_version, pack.compiler_semantics_version
            ),
        ));
    }
    manifest.compiler_pin.validate().map_err(|e| {
        MatdbRefusal::parity_fail("invalid_compiler_pin", format!("compiler_pin invalid: {e}"))
    })?;
    verify_full_32_byte_usage_digest(manifest.usage_receipt_blake3.as_str())?;
    let expected_usage_digest = manifest.compute_usage_receipt_blake3();
    if manifest.usage_receipt_blake3 != expected_usage_digest {
        return Err(MatdbRefusal::parity_fail(
            "usage_receipt_digest_mismatch",
            format!(
                "manifest usage_receipt_blake3 {} != recomputed {}",
                manifest.usage_receipt_blake3, expected_usage_digest
            ),
        ));
    }

    // Decode claims directly from `pack.canonical_bytes` and verify exact parity with
    // `pack.compiled_claims` and `manifest.material_pack_v3_digest`.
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
    let (decoded_claims, _): (BTreeMap<String, SourceMaterialRecord>, _) =
        from_strict_json(&pack.canonical_bytes, VERIFY_BUDGET)
            .map_err(|e| MatdbRefusal::parity_fail("pack_bytes_decode_failed", e.message))?;
    if decoded_claims != pack.compiled_claims {
        return Err(MatdbRefusal::parity_fail(
            "compiled_claims_bytes_mismatch",
            "pack.compiled_claims diverges from decoded pack.canonical_bytes (in-memory tamper)",
        ));
    }
    let claims_jcs = to_jcs_bytes(&decoded_claims, VERIFY_BUDGET)
        .map_err(|e| MatdbRefusal::parity_fail("pack_claims_jcs_failed", e.to_string()))?;
    if claims_jcs != pack.canonical_bytes {
        return Err(MatdbRefusal::parity_fail(
            "pack_bytes_non_canonical",
            "pack.canonical_bytes is not canonical RFC 8785 JCS",
        ));
    }

    // Recompute sorted canonical selector_index_digest from `index.entries`.
    if index.entries.is_empty()
        || !index
            .entries
            .windows(2)
            .all(|w| w[0] < w[1] && w[0].identity != w[1].identity)
    {
        return Err(MatdbRefusal::parity_fail(
            "selector_index_not_canonical",
            "selector index entries are empty, unsorted, or contain duplicate identities",
        ));
    }
    let recomputed_index_jcs = to_jcs_bytes(&index.entries, VERIFY_BUDGET)
        .map_err(|e| MatdbRefusal::parity_fail("index_jcs_failed", e.to_string()))?;
    let recomputed_index_digest = blake3_wire_digest(&recomputed_index_jcs);
    if recomputed_index_digest != index.selector_index_digest
        || index.selector_index_digest != manifest.selector_index_digest
    {
        return Err(MatdbRefusal::parity_fail(
            "selector_index_digest_mismatch",
            "selector index digest does not match recomputed entries or AggdbBundleManifest",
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
    if entry.material_pack_digest != manifest.material_pack_v3_digest {
        return Err(MatdbRefusal::parity_fail(
            "selector_entry_pack_digest_mismatch",
            format!(
                "selector entry for `{}` points to pack {} != manifest {}",
                entry.claim_id, entry.material_pack_digest, manifest.material_pack_v3_digest
            ),
        ));
    }

    // 5. Resolve claim_id in canonical decoded pack (dangling ref -> `FQUARRY-REF-872`, exit 3).
    let Some(compiled) = decoded_claims.get(&entry.claim_id) else {
        return Err(MatdbRefusal::ref872(
            "dangling_claim_reference",
            format!("selector references dangling claim_id `{}`", entry.claim_id),
            false,
        ));
    };

    // 6. MATDB-I1 integrity cross-check: compiled claim identity & flag MUST match index key
    //    AND ALL fields of the independently transcribed source record (including
    //    `source_locator`, `is_cote_field`, and `unit_verified`!).
    if &compiled.identity != query || compiled.project_flag != entry.project_flag {
        return Err(MatdbRefusal::ref872(
            "swapped_claim_mapping_detected",
            format!(
                "MATDB-I1 integrity violation: selector key {:?} points to claim `{}` belonging to {:?}",
                query, entry.claim_id, compiled.identity
            ),
            true,
        ));
    }
    let transcribed_matches: Vec<&SourceMaterialRecord> = transcribed_records
        .iter()
        .filter(|r| &r.identity == query)
        .collect();
    if transcribed_matches.len() != 1 {
        return Err(MatdbRefusal::ref872(
            "missing_or_ambiguous_transcribed_record",
            format!(
                "expected exactly 1 independently transcribed source record for {:?}, found {}",
                query,
                transcribed_matches.len()
            ),
            true,
        ));
    }
    let transcribed = transcribed_matches[0];
    if transcribed.claim_id != compiled.claim_id
        || transcribed.value_raw != compiled.value_raw
        || transcribed.unit != compiled.unit
        || transcribed.project_flag != compiled.project_flag
        || transcribed.source_locator != compiled.source_locator
        || transcribed.is_cote_field != compiled.is_cote_field
        || transcribed.unit_verified != compiled.unit_verified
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
                &compiled.source_locator,
                &compiled.value_raw,
                &compiled.unit,
                &compiled.project_flag,
                &disposition,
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

/// Reject any truncated digest prefix on readback (`INV-SUB-2`, `FQUARRY-REF-233`, exit 8).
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
    WireDigest::parse_hex(hex_str)
        .map_err(|e| MatdbRefusal::parity_fail("invalid_usage_digest_hex", e.to_string()))
}

/// Load the frozen M0 synthetic material & constitutive JSON fixtures from `dir`, returning
/// both decoded record lists and their exact raw-byte BLAKE3-256 digests.
pub fn load_matdb_fixtures_from_dir(
    dir: &Path,
) -> Result<
    (
        Vec<SourceMaterialRecord>,
        WireDigest,
        Vec<SourceConstitutiveRecord>,
        WireDigest,
    ),
    String,
> {
    let mat_path = dir.join("material_records.json");
    let mat_bytes =
        fs::read(&mat_path).map_err(|e| format!("failed to read {}: {e}", mat_path.display()))?;
    let mat_digest = blake3_wire_digest(&mat_bytes);
    let (mat_records, _): (Vec<SourceMaterialRecord>, _) =
        from_strict_json(&mat_bytes, VERIFY_BUDGET)
            .map_err(|e| format!("failed to decode {}: {}", mat_path.display(), e.message))?;

    let const_path = dir.join("constitutive_records.json");
    let const_bytes = fs::read(&const_path)
        .map_err(|e| format!("failed to read {}: {e}", const_path.display()))?;
    let const_digest = blake3_wire_digest(&const_bytes);
    let (const_records, _): (Vec<SourceConstitutiveRecord>, _) =
        from_strict_json(&const_bytes, VERIFY_BUDGET)
            .map_err(|e| format!("failed to decode {}: {}", const_path.display(), e.message))?;

    Ok((mat_records, mat_digest, const_records, const_digest))
}

/// Project-authored M0 synthetic positive record set decoded strictly from the frozen JSON
/// fixture files under `crates/fquarry-verify/fixtures/known_answers/gate-matdb-01/`.
pub fn m0_synthetic_positive_records() -> (Vec<SourceMaterialRecord>, Vec<SourceConstitutiveRecord>)
{
    let (mat_records, _): (Vec<SourceMaterialRecord>, _) =
        from_strict_json(FROZEN_MATERIAL_RECORDS_RAW.as_bytes(), VERIFY_BUDGET)
            .expect("frozen material_records.json");
    let (const_records, _): (Vec<SourceConstitutiveRecord>, _) =
        from_strict_json(FROZEN_CONSTITUTIVE_RECORDS_RAW.as_bytes(), VERIFY_BUDGET)
            .expect("frozen constitutive_records.json");
    (mat_records, const_records)
}

/// Exact 2-input pinned fixture set required by `rerun_gate_matdb_01_v1` and `VerifyBundle`.
pub fn gate_matdb_01_pinned_inputs() -> Vec<PinnedInput> {
    FROZEN_MATDB_FIXTURE_FILES
        .iter()
        .map(|&(name, _file, raw)| PinnedInput {
            name: name.to_owned(),
            digest: blake3_wire_digest(raw.as_bytes()),
            provenance: FixtureProvenance::SealedGenerated,
        })
        .collect()
}

/// Canonical digest of the M0 `GATE-MATDB-01` registered fixture roster.
pub fn gate_matdb_01_m0_roster_digest() -> WireDigest {
    let inputs = gate_matdb_01_pinned_inputs();
    let jcs = to_jcs_bytes(&(&inputs, GATE_MATDB_01_M0_CUT), VERIFY_BUDGET)
        .expect("canonical matdb roster");
    blake3_wire_digest(&jcs)
}

/// Built M0 positive dual-pack bundle tuple including canonical constitutive pack bytes.
pub type BuiltDualPackWithConstitutive = (
    AggdbBundleManifest,
    CanonicalSelectorIndex,
    CompiledMatdbPack,
    Vec<u8>,
    Vec<SourceMaterialRecord>,
);

/// Build the complete M0 positive dual-pack bundle (`MATDB-01` + `MATDB-02`) from supplied
/// source records, checking independent build-1 vs build-2 parity and constitutive pack bytes.
pub fn build_m0_positive_dual_pack_from_records(
    mat_records: &[SourceMaterialRecord],
    const_records: &[SourceConstitutiveRecord],
) -> Result<BuiltDualPackWithConstitutive, MatdbRefusal> {
    let fsim = m0_gate_verify_03_fixtures().frankensim_pinned;
    if fsim.pin.commit_or_version != FRANKENSIM_PIN_COMMIT {
        return Err(MatdbRefusal::parity_fail(
            "frankensim_pin_mismatch",
            format!(
                "FrankenSim pin `{}` != expected `{FRANKENSIM_PIN_COMMIT}`",
                fsim.pin.commit_or_version
            ),
        ));
    }
    fsim.pin.validate().map_err(|e| {
        MatdbRefusal::parity_fail("invalid_compiler_pin", format!("compiler_pin invalid: {e}"))
    })?;

    // Build each component pack twice independently and compare via `verify_dual_pack_builds_parity`.
    let mat_b1 = compile_material_pack_v3(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1],
        "permitted",
        mat_records,
    )?;
    let mat_b2 = compile_material_pack_v3(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1],
        "permitted",
        mat_records,
    )?;
    let (const_bytes_1, const_d1) = compile_constitutive_pack_v1(
        "frankensim.matdb-manifest.v1",
        &[SourceProfile::ConstitutiveV1],
        "permitted",
        const_records,
    )?;
    let (const_bytes_2, const_d2) = compile_constitutive_pack_v1(
        "frankensim.matdb-manifest.v1",
        &[SourceProfile::ConstitutiveV1],
        "permitted",
        const_records,
    )?;
    verify_dual_pack_builds_parity(
        &mat_b1,
        &mat_b2,
        (&const_bytes_1, &const_d1),
        (&const_bytes_2, &const_d2),
    )?;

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
        &to_jcs_bytes(&(mat_records, const_records), VERIFY_BUDGET).expect("canonical source root"),
    );

    let mut manifest = AggdbBundleManifest {
        bundle_id: "aggdb.m0.synthetic.positive.v1".into(),
        synthetic: true,
        source_root_digest,
        material_pack_v3_digest: mat_b1.pack_digest.clone(),
        constitutive_pack_v1_digest: const_d1,
        selector_index_digest: index.selector_index_digest.clone(),
        compiler_pin: fsim.pin,
        compiler_binary: fsim.binary_digest,
        compiler_semantics_version: COMPILER_SEMANTICS_VERSION_13,
        dual_build_execution_mode:
            DualBuildExecutionMode::InProcessVerifierMirrorPendingXtaskMatdbPack,
        edition: "m0-synthetic-2026-11-28".into(),
        usage_receipt_blake3: blake3_wire_digest(b"placeholder"),
        licence_tier: "T1PublicDomain".into(),
        rights: "project_authored_synthetic:redistribution=permitted(E316)".into(),
    };
    manifest.usage_receipt_blake3 = manifest.compute_usage_receipt_blake3();
    verify_constitutive_pack_bytes(&manifest, &const_bytes_1)?;

    Ok((manifest, index, mat_b1, const_bytes_1, mat_records.to_vec()))
}

/// Build the complete M0 positive dual-pack bundle including constitutive pack bytes.
pub fn build_m0_positive_dual_pack_with_constitutive()
-> Result<BuiltDualPackWithConstitutive, MatdbRefusal> {
    let (mat_records, const_records) = m0_synthetic_positive_records();
    build_m0_positive_dual_pack_from_records(&mat_records, &const_records)
}

/// Build the complete M0 positive dual-pack bundle (`MATDB-01` + `MATDB-02`).
pub fn build_m0_positive_dual_pack() -> Result<
    (
        AggdbBundleManifest,
        CanonicalSelectorIndex,
        CompiledMatdbPack,
        Vec<SourceMaterialRecord>,
    ),
    MatdbRefusal,
> {
    let (manifest, index, mat_pack, _const_bytes, records) =
        build_m0_positive_dual_pack_with_constitutive()?;
    Ok((manifest, index, mat_pack, records))
}

/// Result of executing one mutated control (`M01..M07`) against the matdb verifier.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MatdbControlReport {
    pub control_id: String,
    pub synthetic: bool,
    pub expected_refusal_code: String,
    pub expected_exit_code: u8,
    pub observed_refusal_code: String,
    pub observed_exit_code: u8,
    pub observed_reason: String,
    pub passed_as_expected: bool,
    pub inputs_digest: WireDigest,
}

/// Execute one of the 7 registered mutated controls (`M01..M07`) against an already-built
/// positive dual pack:
/// - `M01`: duplicate selector key -> `FQUARRY-REF-872` (exit 3)
/// - `M02`: dangling claim reference -> `FQUARRY-REF-872` (exit 3)
/// - `M03`: `redistribution = "restricted"` -> `FQUARRY-REF-873` (exit 3, `redistribution_refused`)
/// - `M04`: truncated 16-hex usage digest prefix -> `FQUARRY-REF-233` (exit 8, `digest_prefix_refused`)
/// - `M05`: 1-byte tampered material pack -> `FQUARRY-REF-233` (exit 8)
/// - `M06`: nondeterministic dual-build negative (build-1 != build-2) -> `FQUARRY-REF-233` (exit 8)
/// - `M07`: 1-byte tampered constitutive pack -> `FQUARRY-REF-233` (exit 8)
pub fn run_mutated_control_on(
    manifest: &AggdbBundleManifest,
    index: &CanonicalSelectorIndex,
    pack: &CompiledMatdbPack,
    const_bytes: &[u8],
    records: &[SourceMaterialRecord],
    control_id: &str,
) -> Result<MatdbControlReport, String> {
    match control_id {
        "M01" => {
            let mut dup_entries = index.entries.clone();
            dup_entries.push(dup_entries[0].clone());
            let inputs_digest = blake3_wire_digest(
                &to_jcs_bytes(&dup_entries, VERIFY_BUDGET).expect("jcs dup_entries"),
            );
            let res = canonicalize_selector_index(&dup_entries);
            Ok(build_control_report(
                "M01",
                FQUARRY_REF_872,
                3,
                Some("duplicate_or_ambiguous_selector_key"),
                res.err(),
                inputs_digest,
            ))
        }
        "M02" => {
            let mut dangling_entries = index.entries.clone();
            dangling_entries[0].claim_id = "claim.dangling.nonexistent".into();
            let dangling_idx = canonicalize_selector_index(&dangling_entries)
                .map_err(|e| format!("M02 index build failed: {e}"))?;
            let mut dangling_manifest = manifest.clone();
            dangling_manifest.selector_index_digest = dangling_idx.selector_index_digest.clone();
            dangling_manifest.usage_receipt_blake3 =
                dangling_manifest.compute_usage_receipt_blake3();
            let inputs_digest = blake3_wire_digest(
                &to_jcs_bytes(&(&dangling_manifest, &dangling_idx), VERIFY_BUDGET)
                    .expect("jcs M02"),
            );
            let res = readback_and_verify(
                &dangling_manifest,
                &dangling_idx,
                pack,
                records,
                &dangling_entries[0].identity,
                ReadbackMode::RawStringOnly,
                MatdbAnswerClass::Estimated,
            );
            Ok(build_control_report(
                "M02",
                FQUARRY_REF_872,
                3,
                Some("dangling_claim_reference"),
                res.err(),
                inputs_digest,
            ))
        }
        "M03" => {
            let inputs_digest = blake3_wire_digest(
                &to_jcs_bytes(
                    &(
                        "frankensim.matdb-manifest.v3",
                        &[SourceProfile::MaterialTsvV1],
                        "restricted",
                    ),
                    VERIFY_BUDGET,
                )
                .expect("jcs M03"),
            );
            let res = classify_manifest_header_and_profiles(
                "frankensim.matdb-manifest.v3",
                &[SourceProfile::MaterialTsvV1],
                "restricted",
            );
            Ok(build_control_report(
                "M03",
                FQUARRY_REF_873,
                3,
                Some("redistribution_refused"),
                res.err(),
                inputs_digest,
            ))
        }
        "M04" => {
            let prefix = &manifest.usage_receipt_blake3.as_str()[..16];
            let inputs_digest = blake3_wire_digest(prefix.as_bytes());
            let res = verify_full_32_byte_usage_digest(prefix);
            Ok(build_control_report(
                "M04",
                FQUARRY_REF_233,
                8,
                Some("digest_prefix_refused"),
                res.err(),
                inputs_digest,
            ))
        }
        "M05" => {
            let mut tampered_pack = pack.clone();
            tampered_pack.canonical_bytes[0] ^= 0x01;
            let inputs_digest = blake3_wire_digest(&tampered_pack.canonical_bytes);
            let res = readback_and_verify(
                manifest,
                index,
                &tampered_pack,
                records,
                &records[0].identity,
                ReadbackMode::RawStringOnly,
                MatdbAnswerClass::Estimated,
            );
            Ok(build_control_report(
                "M05",
                FQUARRY_REF_233,
                8,
                Some("compiled_pack_byte_parity_failed"),
                res.err(),
                inputs_digest,
            ))
        }
        "M06" => {
            let mut diverged_records = records.to_vec();
            diverged_records[0].value_raw = "32".into();
            let build_2 = compile_material_pack_v3(
                "frankensim.matdb-manifest.v3",
                &[SourceProfile::MaterialTsvV1],
                "permitted",
                &diverged_records,
            )
            .map_err(|e| format!("M06 build_2 failed: {e}"))?;
            let const_d = blake3_wire_digest(const_bytes);
            let inputs_digest = blake3_wire_digest(
                &to_jcs_bytes(&(&pack.pack_digest, &build_2.pack_digest), VERIFY_BUDGET)
                    .expect("jcs M06"),
            );
            let res = verify_dual_pack_builds_parity(
                pack,
                &build_2,
                (const_bytes, &const_d),
                (const_bytes, &const_d),
            );
            Ok(build_control_report(
                "M06",
                FQUARRY_REF_233,
                8,
                Some("material_pack_nondeterministic"),
                res.err(),
                inputs_digest,
            ))
        }
        "M07" => {
            let mut tampered_const = const_bytes.to_vec();
            tampered_const[0] ^= 0x01;
            let inputs_digest = blake3_wire_digest(&tampered_const);
            let res = verify_constitutive_pack_bytes(manifest, &tampered_const);
            Ok(build_control_report(
                "M07",
                FQUARRY_REF_233,
                8,
                Some("constitutive_pack_byte_parity_failed"),
                res.err(),
                inputs_digest,
            ))
        }
        other => Err(format!("unknown GATE-MATDB-01 mutated control `{other}`")),
    }
}

fn build_control_report(
    control_id: &str,
    expected_code: &str,
    expected_exit: u8,
    expected_reason: Option<&str>,
    observed: Option<MatdbRefusal>,
    inputs_digest: WireDigest,
) -> MatdbControlReport {
    match observed {
        Some(err) => {
            let reason_ok = expected_reason.is_none_or(|r| err.reason == r);
            let passed = err.code == expected_code && err.exit_code == expected_exit && reason_ok;
            MatdbControlReport {
                control_id: control_id.to_owned(),
                synthetic: true,
                expected_refusal_code: expected_code.to_owned(),
                expected_exit_code: expected_exit,
                observed_refusal_code: err.code,
                observed_exit_code: err.exit_code,
                observed_reason: err.reason,
                passed_as_expected: passed,
                inputs_digest,
            }
        }
        None => MatdbControlReport {
            control_id: control_id.to_owned(),
            synthetic: true,
            expected_refusal_code: expected_code.to_owned(),
            expected_exit_code: expected_exit,
            observed_refusal_code: "UNEXPECTED_OK".to_owned(),
            observed_exit_code: 0,
            observed_reason: "unexpected_ok".to_owned(),
            passed_as_expected: false,
            inputs_digest,
        },
    }
}

/// Convenience wrapper running one mutated control (`M01..M07`) against the frozen M0 positive
/// dual pack.
pub fn run_mutated_control(control_id: &str) -> Result<MatdbControlReport, String> {
    let (manifest, index, pack, const_bytes, records) =
        build_m0_positive_dual_pack_with_constitutive()
            .map_err(|e| format!("failed to build M0 positive dual pack: {e}"))?;
    run_mutated_control_on(&manifest, &index, &pack, &const_bytes, &records, control_id)
}

/// Canonical cut-bound digest helper shared between `rerun_gate_matdb_01_v1` and CLI examples.
pub fn cut_bound_digest<T: Serialize>(cut: &str, payload: &T) -> Result<WireDigest, VerifyFailure> {
    let jcs = to_jcs_bytes(&(cut, payload), VERIFY_BUDGET).map_err(|e| {
        VerifyFailure::RerunExecutionFailed {
            detail: format!("failed to canonicalize cut-bound output: {e}"),
        }
    })?;
    Ok(blake3_wire_digest(&jcs))
}

/// Independent deterministic rerun of `GATE-MATDB-01` M0 wired into `fquarry-verify bundle`.
///
/// Enforces:
/// - Typed `--mode gate-matdb-01-m0-v1 --cut <non-empty-cut>` arguments (fail closed on
///   unknown, repeated, missing, or empty flags);
/// - Exact 2-input pinned fixture set matching [`gate_matdb_01_pinned_inputs`] (refuses missing,
///   extra/poisoned, duplicate, or digest/provenance-mismatched inputs);
/// - Full dual-pack build + build-1/build-2 parity + constitutive pack byte verification;
/// - `MATDB-02` BRSQC (`31*`) & CRSQC (`12`) readbacks + `MATDB-N4` raw-only CoTE positive;
/// - All 5 negatives (`MATDB-N1` across `v2..=v9` + mixed profiles, `N2`, `N3`, `N4` numeric, `N5`);
/// - Separate date-moving `MATDB-I1` swapped-claim integrity control;
/// - All 7 mutated controls (`M01..M07`);
/// - Both `code` AND `exit_code` checked on every refusal (zero `.expect_err()` panics);
/// - Emits 17 cut-bound canonical JCS [`OutputDigest`]s.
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
                if mode.is_some() {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--mode (repeated)".into(),
                    });
                }
                let Some(v) = argv.get(i + 1) else {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--mode (missing value)".into(),
                    });
                };
                mode = Some(v.as_str());
                i += 2;
            }
            "--cut" => {
                if cut.is_some() {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--cut (repeated)".into(),
                    });
                }
                let Some(v) = argv.get(i + 1) else {
                    return Err(VerifyFailure::DisallowedArgument {
                        arg: "--cut (missing value)".into(),
                    });
                };
                cut = Some(v.as_str());
                i += 2;
            }
            other => {
                return Err(VerifyFailure::DisallowedArgument {
                    arg: other.to_owned(),
                });
            }
        }
    }
    if mode != Some("gate-matdb-01-m0-v1") {
        return Err(VerifyFailure::DisallowedArgument {
            arg: format!("--mode {}", mode.unwrap_or("<missing>")),
        });
    }
    let Some(cut_val) = cut.filter(|c| !c.trim().is_empty()) else {
        return Err(VerifyFailure::DisallowedArgument {
            arg: "--cut <missing-or-empty>".into(),
        });
    };

    // Enforce exact 2-input pinned fixture set (reject missing, extra/poisoned, duplicate, or hash-mismatched).
    let expected_inputs = gate_matdb_01_pinned_inputs();
    if inputs.len() != expected_inputs.len() {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!(
                "expected exactly {} pinned inputs for GATE-MATDB-01, got {}",
                expected_inputs.len(),
                inputs.len()
            ),
        });
    }
    let mut provided: BTreeMap<&str, &PinnedInput> = BTreeMap::new();
    for inp in inputs {
        if provided.insert(inp.name.as_str(), inp).is_some() {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!("duplicate pinned input `{}`", inp.name),
            });
        }
    }
    for exp in &expected_inputs {
        let Some(got) = provided.get(exp.name.as_str()) else {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!("missing required pinned input `{}`", exp.name),
            });
        };
        if got.digest != exp.digest {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!(
                    "mismatched digest for pinned input `{}`: got {}, expected {}",
                    exp.name, got.digest, exp.digest
                ),
            });
        }
        if got.provenance != exp.provenance {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!(
                    "unexpected provenance for pinned input `{}`: got {:?}, expected {:?}",
                    exp.name, got.provenance, exp.provenance
                ),
            });
        }
    }

    let (manifest, index, pack, const_bytes, records) =
        build_m0_positive_dual_pack_with_constitutive().map_err(|e| {
            VerifyFailure::RerunExecutionFailed {
                detail: e.to_string(),
            }
        })?;
    verify_constitutive_pack_bytes(&manifest, &const_bytes).map_err(|e| {
        VerifyFailure::RerunExecutionFailed {
            detail: e.to_string(),
        }
    })?;

    // MATDB-02 readbacks: BRSQC `31*` vs CRSQC `12`, plus MATDB-N4 raw-only CoTE positive `5.4`.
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
    if r_brsqc.value_raw != "31"
        || r_brsqc.project_flag.as_deref() != Some("*")
        || r_brsqc.disposition != MatdbAnswerClass::Estimated
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "MATDB-02 BRSQC readback value/flag/disposition mismatch".into(),
        });
    }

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
    if r_crsqc.value_raw != "12"
        || r_crsqc.project_flag.is_some()
        || r_crsqc.disposition != MatdbAnswerClass::Estimated
    {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "MATDB-02 CRSQC readback value/flag/disposition mismatch".into(),
        });
    }

    let r_cote_raw = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[2].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    )
    .map_err(|e| VerifyFailure::RerunExecutionFailed {
        detail: format!("MATDB-N4 raw-only CoTE readback failed: {e}"),
    })?;
    if r_cote_raw.value_raw != "5.4" || r_cote_raw.disposition != MatdbAnswerClass::Estimated {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "MATDB-N4 raw-only CoTE readback value/disposition mismatch".into(),
        });
    }

    // MATDB-N1: ALL v2..=v9 with constitutive-v1 + mixed [MaterialTsvV1, ConstitutiveV1].
    let mut n1_refusals = Vec::with_capacity(9);
    for ver in 2..=9u32 {
        let hdr = format!("frankensim.matdb-manifest.v{ver}");
        let Err(err) = classify_manifest_header_and_profiles(
            &hdr,
            &[SourceProfile::ConstitutiveV1],
            "permitted",
        ) else {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!("MATDB-N1 ({hdr} + constitutive-v1) unexpectedly succeeded"),
            });
        };
        if err.code != FQUARRY_REF_873 || err.exit_code != 3 {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!("MATDB-N1 ({hdr}) wrong code/exit: {err}"),
            });
        }
        n1_refusals.push(err);
    }
    let Err(n1_mixed) = classify_manifest_header_and_profiles(
        "frankensim.matdb-manifest.v3",
        &[SourceProfile::MaterialTsvV1, SourceProfile::ConstitutiveV1],
        "permitted",
    ) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "MATDB-N1 mixed profiles unexpectedly succeeded".into(),
        });
    };
    if n1_mixed.code != FQUARRY_REF_873 || n1_mixed.exit_code != 3 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("MATDB-N1 mixed wrong code/exit: {n1_mixed}"),
        });
    }
    n1_refusals.push(n1_mixed);

    // MATDB-N2: wrong program -> FQUARRY-REF-872 (exit 3).
    let mut wrong_prog = records[0].identity.clone();
    wrong_prog.agency_catalog_program = "UNREGISTERED_PROG".into();
    let Err(n2) = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &wrong_prog,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    ) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "MATDB-N2 unexpectedly succeeded".into(),
        });
    };
    if n2.code != FQUARRY_REF_872 || n2.exit_code != 3 || n2.date_moving_integrity_failure {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("MATDB-N2 wrong code/exit/flag: {n2}"),
        });
    }

    // MATDB-N3: missing mandatory selector field -> FQUARRY-REF-872 (exit 3).
    let mut missing_sel = records[0].identity.clone();
    missing_sel.agency_catalog_program.clear();
    let Err(n3) = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &missing_sel,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    ) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "MATDB-N3 unexpectedly succeeded".into(),
        });
    };
    if n3.code != FQUARRY_REF_872 || n3.exit_code != 3 || n3.date_moving_integrity_failure {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("MATDB-N3 wrong code/exit/flag: {n3}"),
        });
    }

    // MATDB-N4: numeric CoTE with unverified reporting unit -> FQUARRY-REF-204 (exit 3).
    let Err(n4) = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[2].identity,
        ReadbackMode::NumericInterpretation,
        MatdbAnswerClass::Estimated,
    ) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "MATDB-N4 numeric CoTE unexpectedly succeeded".into(),
        });
    };
    if n4.code != FQUARRY_REF_204 || n4.exit_code != 3 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("MATDB-N4 wrong code/exit: {n4}"),
        });
    }

    // MATDB-N5: promotion to Validated -> FQUARRY-REF-210 (exit 3).
    let Err(n5) = readback_and_verify(
        &manifest,
        &index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Validated,
    ) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "MATDB-N5 unexpectedly succeeded".into(),
        });
    };
    if n5.code != FQUARRY_REF_210 || n5.exit_code != 3 {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("MATDB-N5 wrong code/exit: {n5}"),
        });
    }

    // MATDB-I1: swapped claim mapping between BRSQC and CRSQC -> date-moving REF-872 (exit 3).
    let mut swapped_entries = index.entries.clone();
    let Some(idx_b) = swapped_entries
        .iter()
        .position(|e| e.identity == records[0].identity)
    else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "BRSQC entry missing from index".into(),
        });
    };
    let Some(idx_c) = swapped_entries
        .iter()
        .position(|e| e.identity == records[1].identity)
    else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "CRSQC entry missing from index".into(),
        });
    };
    let tmp_claim = swapped_entries[idx_b].claim_id.clone();
    swapped_entries[idx_b].claim_id = swapped_entries[idx_c].claim_id.clone();
    swapped_entries[idx_c].claim_id = tmp_claim;
    let swapped_index = canonicalize_selector_index(&swapped_entries).map_err(|e| {
        VerifyFailure::RerunExecutionFailed {
            detail: e.to_string(),
        }
    })?;
    let mut swapped_manifest = manifest.clone();
    swapped_manifest.selector_index_digest = swapped_index.selector_index_digest.clone();
    swapped_manifest.usage_receipt_blake3 = swapped_manifest.compute_usage_receipt_blake3();
    let Err(i1) = readback_and_verify(
        &swapped_manifest,
        &swapped_index,
        &pack,
        &records,
        &records[0].identity,
        ReadbackMode::RawStringOnly,
        MatdbAnswerClass::Estimated,
    ) else {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: "MATDB-I1 unexpectedly succeeded".into(),
        });
    };
    if i1.code != FQUARRY_REF_872 || i1.exit_code != 3 || !i1.date_moving_integrity_failure {
        return Err(VerifyFailure::RerunExecutionFailed {
            detail: format!("MATDB-I1 wrong code/exit/integrity flag: {i1}"),
        });
    }

    let const_digest = blake3_wire_digest(&const_bytes);
    let mut outputs = Vec::with_capacity(10 + GATE_MATDB_01_MUTATED_CONTROL_IDS.len());
    outputs.push(OutputDigest {
        name: "case:matdb-01-manifest".into(),
        digest: cut_bound_digest(
            cut_val,
            &(&manifest, &index.selector_index_digest, &const_digest),
        )?,
    });
    outputs.push(OutputDigest {
        name: "case:matdb-02-brsqc".into(),
        digest: cut_bound_digest(cut_val, &r_brsqc)?,
    });
    outputs.push(OutputDigest {
        name: "case:matdb-02-crsqc".into(),
        digest: cut_bound_digest(cut_val, &r_crsqc)?,
    });
    outputs.push(OutputDigest {
        name: "case:matdb-n4-cote-raw-positive".into(),
        digest: cut_bound_digest(cut_val, &r_cote_raw)?,
    });
    outputs.push(OutputDigest {
        name: "case:matdb-n1".into(),
        digest: cut_bound_digest(cut_val, &n1_refusals)?,
    });
    outputs.push(OutputDigest {
        name: "case:matdb-n2".into(),
        digest: cut_bound_digest(cut_val, &n2)?,
    });
    outputs.push(OutputDigest {
        name: "case:matdb-n3".into(),
        digest: cut_bound_digest(cut_val, &n3)?,
    });
    outputs.push(OutputDigest {
        name: "case:matdb-n4".into(),
        digest: cut_bound_digest(cut_val, &n4)?,
    });
    outputs.push(OutputDigest {
        name: "case:matdb-n5".into(),
        digest: cut_bound_digest(cut_val, &n5)?,
    });
    outputs.push(OutputDigest {
        name: "case:matdb-i1".into(),
        digest: cut_bound_digest(cut_val, &i1)?,
    });

    // Execute ALL 7 mutated controls (`M01..M07`) inside the verifier rerun!
    for &ctrl_id in GATE_MATDB_01_MUTATED_CONTROL_IDS {
        let report =
            run_mutated_control_on(&manifest, &index, &pack, &const_bytes, &records, ctrl_id)
                .map_err(|detail| VerifyFailure::RerunExecutionFailed { detail })?;
        if !report.passed_as_expected {
            return Err(VerifyFailure::RerunExecutionFailed {
                detail: format!(
                    "GATE-MATDB-01 mutated control `{ctrl_id}` failed: expected ({}, exit {}), observed ({}, exit {}, reason={})",
                    report.expected_refusal_code,
                    report.expected_exit_code,
                    report.observed_refusal_code,
                    report.observed_exit_code,
                    report.observed_reason
                ),
            });
        }
        outputs.push(OutputDigest {
            name: format!("control:{ctrl_id}"),
            digest: cut_bound_digest(cut_val, &report)?,
        });
    }

    Ok(outputs)
}

/// Compute the deterministic expected 17 [`OutputDigest`]s for `GATE-MATDB-01` at `cut`.
pub fn gate_matdb_01_expected_outputs(cut: &str) -> Result<Vec<OutputDigest>, VerifyFailure> {
    rerun_gate_matdb_01_v1(
        &gate_matdb_01_pinned_inputs(),
        &[
            "--mode".into(),
            "gate-matdb-01-m0-v1".into(),
            "--cut".into(),
            cut.to_owned(),
        ],
    )
}
