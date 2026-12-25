//! BD-004 AC12/AC13: `WorldRef` and the §14.4 shared ids, keys and units are defined once.
//!
//! The scan covers every `.rs` file under `src/` of every crate in the repository (the main
//! workspace plus the `ingest/` and `oracle/` closures). A definition is `struct`, `enum`,
//! `type` or `trait` NAME, or NAME listed inside an `opaque_ids!` or `economic_ref_ids!`
//! invocation (how `ids.rs` and `contract/economic.rs` declare their newtypes).
//!
//! `KNOWN_MIRRORS` lists the only other definitions that exist today, all outside the crates
//! that can depend on `fquarry-core`: `fquarry-wire` sits below core and carries the wire
//! projection of `WorldRef`; `fquarry-verify` is independent of `fquarry-core` by design and
//! mirrors `TimeWindow`/`Pounds` in its known-answer oracles. Whether the AC's "workspace
//! grep check" should cover those crates is an open owner decision recorded on BD-004
//! (fq-csp); until then the list must match exactly, so a new duplicate anywhere fails.

use std::fs;
use std::path::{Path, PathBuf};

const SHARED: &[(&str, &str)] = &[
    ("WorldRef", "crates/fquarry-core/src/ids.rs"),
    ("RevisionId", "crates/fquarry-core/src/ids.rs"),
    ("OccurrenceId", "crates/fquarry-core/src/ids.rs"),
    ("DomainEffectKey", "crates/fquarry-core/src/ids.rs"),
    ("EffectTransitionKey", "crates/fquarry-core/src/ids.rs"),
    ("TimeWindow", "crates/fquarry-core/src/time.rs"),
    ("Pounds", "crates/fquarry-core/src/units.rs"),
    ("SiteId", "crates/fquarry-core/src/contract/identity.rs"),
    (
        "LegalEntityId",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    (
        "SiteRevisionId",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    (
        "OperationEpisodeId",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    ("PartyId", "crates/fquarry-core/src/contract/identity.rs"),
    (
        "PrincipalRoleRef",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    (
        "ObligationCaseRef",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    ("HoldEpoch", "crates/fquarry-core/src/contract/identity.rs"),
    ("MovementId", "crates/fquarry-core/src/contract/identity.rs"),
    (
        "FeasibleScheduleRef",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    (
        "CapacitySlotRef",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    (
        "TourCertificateRef",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    (
        "ReclaimWitnessRef",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    (
        "QualificationReceiptRef",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    (
        "SupportMappingId",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    (
        "VerifierReceiptId",
        "crates/fquarry-core/src/contract/identity.rs",
    ),
    (
        "EvaluationDesign",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "EvaluationEvidence",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "EstimandAdmission",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "ExperimentalUnitKind",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "ScenarioPairSpecRef",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "ObservationDesignRef",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "CausalEvidenceCardRef",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "InterventionId",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "AssignmentSpecRef",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "InterferenceSpecRef",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "CounterfactualDefRef",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "InformationTargetRef",
        "crates/fquarry-core/src/contract/evaluation.rs",
    ),
    (
        "CountedPopulationRef",
        "crates/fquarry-core/src/contract/population.rs",
    ),
    (
        "PopulationResolution",
        "crates/fquarry-core/src/contract/population.rs",
    ),
    (
        "NumericalProofReceipt",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "SetCoverageReceipt",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "CoverageContract",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    ("BoundReceipt", "crates/fquarry-core/src/contract/bounds.rs"),
    (
        "BoundStatuses",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "FeasibilityStatus",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "DirectionStatus",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "MaterialityStatus",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "CoverageStatus",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "NumericalProofStatus",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "AdmissibleSetRef",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "CoverageTargetRef",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "CoverageContractRef",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "CoverageProofRef",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "CoverageGapRef",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "PhysicalScopeProofRef",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "PairedFeasibilityAuditRef",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "FeasibleWitnessRef",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "InformationCutProofId",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "NumericalEnclosureMethodRef",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "FailureGuaranteeRef",
        "crates/fquarry-core/src/contract/bounds.rs",
    ),
    (
        "DecisionCard",
        "crates/fquarry-core/src/contract/decision_card.rs",
    ),
    (
        "EvidenceValueCriterion",
        "crates/fquarry-core/src/contract/decision_card.rs",
    ),
    ("SupportSpec", "crates/fquarry-core/src/contract/support.rs"),
    ("SupportRole", "crates/fquarry-core/src/contract/support.rs"),
    (
        "SpatialSupport",
        "crates/fquarry-core/src/contract/support.rs",
    ),
    ("TimeSupport", "crates/fquarry-core/src/contract/support.rs"),
    ("GeoArtifactId", "crates/fquarry-core/src/ids.rs"),
    ("ClusterId", "crates/fquarry-core/src/ids.rs"),
    ("BasisRef", "crates/fquarry-core/src/contract/authority.rs"),
    (
        "CustodyTransferEventRef",
        "crates/fquarry-core/src/contract/economic.rs",
    ),
    (
        "SourceEventRef",
        "crates/fquarry-core/src/contract/economic.rs",
    ),
    ("PolicyRef", "crates/fquarry-core/src/contract/economic.rs"),
    (
        "CarrierRelationship",
        "crates/fquarry-core/src/contract/economic.rs",
    ),
    (
        "FreightRole",
        "crates/fquarry-core/src/contract/economic.rs",
    ),
    (
        "EconomicEvent",
        "crates/fquarry-core/src/contract/economic.rs",
    ),
    (
        "EconomicEventRef",
        "crates/fquarry-core/src/contract/economic.rs",
    ),
    ("CloseCell", "crates/fquarry-runtime/src/fa_bridge/fold.rs"),
    (
        "CloseDisposition",
        "crates/fquarry-runtime/src/fa_bridge/fold.rs",
    ),
    (
        "SeveranceTrigger",
        "crates/fquarry-runtime/src/fa_bridge/fold.rs",
    ),
];

/// The macros that declare reference newtypes from a list of names.
const ID_MACROS: [&str; 2] = ["opaque_ids", "economic_ref_ids"];

const KNOWN_MIRRORS: &[(&str, &str)] = &[
    ("Pounds", "crates/fquarry-verify/src/known_answers/haul.rs"),
    (
        "TimeWindow",
        "crates/fquarry-verify/src/known_answers/blast.rs",
    ),
    (
        "TimeWindow",
        "crates/fquarry-verify/src/known_answers/dep.rs",
    ),
    ("WorldRef", "crates/fquarry-wire/src/lib.rs"),
    (
        "FeasibleScheduleRef",
        "crates/fquarry-verify/src/known_answers/dep.rs",
    ),
    (
        "FeasibleScheduleRef",
        "crates/fquarry-verify/src/known_answers/plant.rs",
    ),
    (
        "BoundStatuses",
        "crates/fquarry-verify/src/known_answers/twin.rs",
    ),
    (
        "FeasibilityStatus",
        "crates/fquarry-verify/src/known_answers/twin.rs",
    ),
    (
        "DirectionStatus",
        "crates/fquarry-verify/src/known_answers/twin.rs",
    ),
    (
        "MaterialityStatus",
        "crates/fquarry-verify/src/known_answers/twin.rs",
    ),
    (
        "CoverageStatus",
        "crates/fquarry-verify/src/known_answers/twin.rs",
    ),
    (
        "NumericalProofStatus",
        "crates/fquarry-verify/src/known_answers/twin.rs",
    ),
    (
        "CloseCell",
        "crates/fquarry-verify/src/known_answers/fa_pin.rs",
    ),
    (
        "CloseDisposition",
        "crates/fquarry-verify/src/known_answers/fa_pin.rs",
    ),
    (
        "SeveranceTrigger",
        "crates/fquarry-verify/src/known_answers/acct.rs",
    ),
];

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("repository root")
}

fn is_ident_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Byte offsets where `word` occurs as a whole identifier.
fn word_positions(text: &str, word: &str) -> Vec<usize> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(rel) = text[from..].find(word) {
        let at = from + rel;
        let end = at + word.len();
        let left_ok = at == 0 || !is_ident_byte(bytes[at - 1]);
        let right_ok = end == bytes.len() || !is_ident_byte(bytes[end]);
        if left_ok && right_ok {
            out.push(at);
        }
        from = end;
    }
    out
}

/// Drops `//` comments (incl. doc comments) and blanks string-literal contents, line by line,
/// so a name mentioned in prose or inside a string is never counted as a definition.
fn strip_line_comments(src: &str) -> String {
    let mut out: Vec<u8> = Vec::with_capacity(src.len());
    for line in src.lines() {
        let bytes = line.as_bytes();
        let (mut in_str, mut escaped) = (false, false);
        let mut i = 0;
        while i < bytes.len() {
            let b = bytes[i];
            if in_str {
                if escaped {
                    escaped = false;
                } else if b == b'\\' {
                    escaped = true;
                } else if b == b'"' {
                    in_str = false;
                    out.push(b);
                    i += 1;
                    continue;
                }
                out.push(b' ');
            } else if b == b'"' {
                in_str = true;
                out.push(b);
            } else if b == b'/' && bytes.get(i + 1) == Some(&b'/') {
                break;
            } else {
                out.push(b);
            }
            i += 1;
        }
        out.push(b'\n');
    }
    String::from_utf8(out).expect("non-string bytes are copied whole")
}

/// Number of definitions of `name` in one Rust source text.
fn count_definitions(src: &str, name: &str) -> usize {
    let src = &strip_line_comments(src);
    let mut count = 0;
    for at in word_positions(src, name) {
        let before = src[..at].trim_end();
        if ["struct", "enum", "type", "trait"].iter().any(|kw| {
            before.ends_with(kw)
                && word_positions(before, kw).last().map(|p| p + kw.len()) == Some(before.len())
        }) {
            count += 1;
        }
    }
    // `opaque_ids! { A, B, ... }` / `opaque_ids!(...)` invocations (not the macro_rules body).
    let calls = ID_MACROS.iter().flat_map(|name| {
        let ends = word_positions(src, name).into_iter();
        ends.map(|at| at + name.len())
    });
    for end in calls {
        let rest = &src[end..];
        let Some(rest) = rest.trim_start().strip_prefix('!') else {
            continue;
        };
        let rest = rest.trim_start();
        let (open, close) = match rest.chars().next() {
            Some('{') => ('{', '}'),
            Some('(') => ('(', ')'),
            _ => continue,
        };
        let mut depth = 0usize;
        let mut body_end = rest.len();
        for (i, c) in rest.char_indices() {
            if c == open {
                depth += 1;
            } else if c == close {
                depth -= 1;
                if depth == 0 {
                    body_end = i;
                    break;
                }
            }
        }
        let body = &rest[1..body_end];
        count += word_positions(body, name).len();
    }
    count
}

fn rust_sources(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if name == "target" || name.starts_with('.') {
            continue;
        }
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            rust_sources(&path, out);
        } else if kind.is_file() && name.ends_with(".rs") {
            out.push(path);
        }
    }
}

/// Every `(name, repo-relative file)` definition site under any crate's `src/`.
fn definition_sites(root: &Path) -> Vec<(String, String)> {
    let mut files = Vec::new();
    for top in ["crates", "ingest", "oracle"] {
        rust_sources(&root.join(top), &mut files);
    }
    let mut sites = Vec::new();
    for file in files {
        let rel = file
            .strip_prefix(root)
            .unwrap()
            .to_string_lossy()
            .replace('\\', "/");
        if !rel.split('/').any(|part| part == "src") {
            continue;
        }
        let src = fs::read_to_string(&file).unwrap();
        for (name, _) in SHARED {
            for _ in 0..count_definitions(&src, name) {
                sites.push(((*name).to_string(), rel.clone()));
            }
        }
    }
    sites.sort();
    sites
}

#[test]
fn shared_ids_keys_and_units_are_defined_once_outside_the_known_mirrors() {
    let root = repo_root();
    let sites = definition_sites(&root);
    let mut expected: Vec<(String, String)> = SHARED
        .iter()
        .chain(KNOWN_MIRRORS)
        .map(|(n, f)| ((*n).to_string(), (*f).to_string()))
        .collect();
    expected.sort();
    assert_eq!(
        sites, expected,
        "definition sites changed: a new duplicate, a moved definition, or a mirror was removed \
         (update KNOWN_MIRRORS only with the BD-004 owner decision)"
    );
}

#[test]
fn world_ref_is_defined_once_in_fquarry_core() {
    let root = repo_root();
    let core: Vec<_> = definition_sites(&root)
        .into_iter()
        .filter(|(n, f)| n == "WorldRef" && f.starts_with("crates/fquarry-core/"))
        .collect();
    assert_eq!(
        core,
        vec![(
            "WorldRef".to_string(),
            "crates/fquarry-core/src/ids.rs".to_string()
        )]
    );
}

#[test]
fn planted_duplicates_are_caught_in_every_definition_form() {
    // Negative controls: each planted second definition is counted.
    let ids = fs::read_to_string(repo_root().join("crates/fquarry-core/src/ids.rs")).unwrap();
    assert_eq!(count_definitions(&ids, "WorldRef"), 1);
    assert_eq!(count_definitions(&ids, "RevisionId"), 1);
    assert_eq!(count_definitions(&ids, "DomainEffectKey"), 1);
    for planted in [
        "pub enum WorldRef { Sim }",
        "enum WorldRef{}",
        "pub(crate) struct WorldRef;",
        "pub type WorldRef = u8;",
        "opaque_ids! { WorldRef }",
        "opaque_ids!(Other, WorldRef,);",
        "economic_ref_ids! { Other, WorldRef }",
    ] {
        let doctored = format!("{ids}\n{planted}\n");
        assert_eq!(count_definitions(&doctored, "WorldRef"), 2, "{planted}");
    }
    // Uses, imports, longer names and comments are not definitions.
    for benign in [
        "use crate::ids::WorldRef;",
        "fn f(w: WorldRef) -> WorldRefExt { todo() }",
        "struct WorldRefHolder(WorldRef);",
        "let enum_name = \"WorldRefs\";",
        "/// mirrors the core struct WorldRef\nfn g() {}",
        "opaque_ids! {\n    /// Shared with `WorldRef` callers.\n    OtherId,\n}",
        "let url = \"https://x/struct WorldRef\"; // struct WorldRef",
    ] {
        assert_eq!(count_definitions(benign, "WorldRef"), 0, "{benign}");
    }
}

#[test]
fn fquarry_ledger_imports_the_effect_keys_from_core() {
    let mut files = Vec::new();
    rust_sources(&repo_root().join("crates/fquarry-ledger/src"), &mut files);
    let mut imports_domain = false;
    let mut imports_transition = false;
    for file in files {
        let src = fs::read_to_string(&file).unwrap();
        for stmt in src.split(';') {
            let stmt = stmt.trim_start();
            if stmt.starts_with("use fquarry_core::ids::") {
                imports_domain |= !word_positions(stmt, "DomainEffectKey").is_empty();
                imports_transition |= !word_positions(stmt, "EffectTransitionKey").is_empty();
            }
        }
    }
    assert!(imports_domain && imports_transition);
}
