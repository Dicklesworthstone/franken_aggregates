//! Assembles a [`PlanEvidenceBundle`] from the export of one commit (ADR-VERIFY-07).
//!
//! Every digest here is of a file that this module reads. The caller measures what no file of the export can tell: the
//! archives, the build manifests and the mirror's receipts. What is missing stays missing, and the reproduction then
//! refuses the bundle by the name of what it lacks.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::from_strict_json;
use serde::Deserialize;

use super::bundle::{
    BuildRecord, KnownAnswerArtifactRef, M0_REPRODUCED_BATTERIES, MeasuredArchive,
    PLAN_EVIDENCE_BUNDLE_SCHEMA_V1, PlanEvidenceBundle, PlanEvidenceError, PremiseEntry,
    PremiseLabel, PremiseRef, ReproduciblePin, SourceReceiptRef, missing_source_premise,
};
use super::{ClosureId, EvidenceStatus, decode_stack_lock_toml, is_valid_full_commit_hex};
use crate::gates::bundle::{
    CleanBuildManifest, OracleRef, OutputDigest, PathDigest, SOURCE_TREE_SKIP_DIRS, VERIFY_BUDGET,
};
use crate::gates::stage_design::{
    extract_e_ids, paragraph_has_fact_label, parse_mor_case_ids, path_line_commit_anchors,
};
use crate::gates::trust_root::TypedArgRule;
use crate::known_answers::blake3_wire_digest;

pub const PLAN_PATH: &str = "COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md";
pub const MOR_CASE_PATH: &str = "MOR_CASE.md";
pub const ADJUDICATION_PATH: &str = "planning/brenner/analyses/ADJ_lead_X1-X8.md";
pub const ASSEMBLER_PATH: &str = "planning/tools/assemble_plan.py";
pub const STACK_LOCK_PATH: &str = "franken-stack.lock";
pub const KNOWN_ANSWERS_DIR: &str = "crates/fquarry-verify/fixtures/known_answers";
const RESEARCH_SCRIPT_DIRS: [&str; 2] = ["planning/brenner/deliverables/scripts", "tools/oc"];
const REGISTRIES_DIR: &str = "registries";
/// The rights catalog, the current revision of the mirror roster and the two rosters that were captured once. The first
/// row of a source counts.
const SOURCE_REGISTRIES: [&str; 4] = [
    "registries/sources.toml",
    "registries/m0_week1_mirror_r2.toml",
    "registries/dr3_mirror.toml",
    "registries/day1_tape/vmc_sources.toml",
];

/// Commits that the plan cites and `franken-stack.lock` does not pin.
const CITED_COMMITS: [(&str, &str); 2] = [
    (
        "https://github.com/Dicklesworthstone/franken_accounting.git",
        super::bundle::FA_MANIFEST_REFERENCE_COMMIT,
    ),
    (
        "https://github.com/Dicklesworthstone/franken_aggregates.git",
        "a597fdfda24642172b0f9502b94f45d4208211f1",
    ),
];

/// One measured build, before its lock file is read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasuredBuild {
    pub closure: ClosureId,
    pub target_triple: String,
    /// Path of the closure's lock file in the export.
    pub cargo_lock: String,
    pub manifest: CleanBuildManifest,
}

/// What the caller measured.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct AssemblyInputs {
    /// Archive path in the bundle to its measurement.
    pub archives: BTreeMap<String, MeasuredArchive>,
    pub builds: Vec<MeasuredBuild>,
    /// `source_id` to the mirror's receipt of content that it captured. The receipt of a failed attempt is not one.
    pub receipts: BTreeMap<String, WireDigest>,
}

/// Assemble the bundle for the commit exported in `tree`.
pub fn assemble_plan_evidence_bundle(
    tree: &Path,
    inputs: &AssemblyInputs,
) -> Result<PlanEvidenceBundle, PlanEvidenceError> {
    let pins = pins(tree, &inputs.archives)?;
    let sources = sources(tree, &inputs.receipts)?;
    let mut premises = fact_premises(tree, &pins)?;
    let mut blobs = BTreeSet::from([STACK_LOCK_PATH.to_owned()]);
    for entry in &premises {
        if let Some(EvidenceStatus::ReportedInCompanion { doc }) = &entry.status {
            blobs.insert(doc.path.clone());
        }
    }
    collect_files(tree, KNOWN_ANSWERS_DIR, &mut blobs)?;
    premises.extend(
        sources
            .iter()
            .filter(|source| source.receipt_digest.is_none())
            .map(missing_source_premise),
    );
    let builds = inputs
        .builds
        .iter()
        .map(|build| {
            Ok(BuildRecord {
                closure: build.closure,
                target_triple: build.target_triple.clone(),
                cargo_lock: digest_file(tree, &build.cargo_lock)?,
                manifest: build.manifest.clone(),
                manifest_digest: build
                    .manifest
                    .digest()
                    .map_err(|e| PlanEvidenceError::Canonicalization(e.to_string()))?,
            })
        })
        .collect::<Result<_, PlanEvidenceError>>()?;

    let mut bundle = PlanEvidenceBundle {
        schema: PLAN_EVIDENCE_BUNDLE_SCHEMA_V1.into(),
        plan: digest_file(tree, PLAN_PATH)?,
        mor_case: digest_file(tree, MOR_CASE_PATH)?,
        assembler: digest_file(tree, ASSEMBLER_PATH)?,
        pins,
        blob_digests: digest_files(tree, &blobs)?,
        builds,
        sources,
        research_scripts: digest_folders(tree, &RESEARCH_SCRIPT_DIRS)?,
        registries: digest_folders(tree, &[REGISTRIES_DIR])?,
        known_answers: known_answers(tree)?,
        premises,
        bundle_digest: blake3_wire_digest(b""),
    };
    bundle.bundle_digest = bundle.compute_bundle_digest()?;
    Ok(bundle)
}

fn read(tree: &Path, path: &str) -> Result<Vec<u8>, PlanEvidenceError> {
    fs::read(tree.join(path)).map_err(|e| PlanEvidenceError::FileUnreadable {
        path: path.into(),
        detail: e.to_string(),
    })
}

fn read_text(tree: &Path, path: &str) -> Result<String, PlanEvidenceError> {
    String::from_utf8(read(tree, path)?).map_err(|e| malformed(path, e))
}

fn malformed(path: &str, detail: impl ToString) -> PlanEvidenceError {
    PlanEvidenceError::Malformed {
        path: path.into(),
        detail: detail.to_string(),
    }
}

fn digest_file(tree: &Path, path: &str) -> Result<PathDigest, PlanEvidenceError> {
    Ok(PathDigest {
        path: path.into(),
        digest: blake3_wire_digest(&read(tree, path)?),
    })
}

fn digest_files(
    tree: &Path,
    paths: &BTreeSet<String>,
) -> Result<Vec<PathDigest>, PlanEvidenceError> {
    paths.iter().map(|path| digest_file(tree, path)).collect()
}

fn digest_folders(tree: &Path, folders: &[&str]) -> Result<Vec<PathDigest>, PlanEvidenceError> {
    let mut paths = BTreeSet::new();
    for folder in folders {
        collect_files(tree, folder, &mut paths)?;
    }
    digest_files(tree, &paths)
}

/// Add the files under `folder`, except in the folders that are not part of a source tree.
fn collect_files(
    tree: &Path,
    folder: &str,
    out: &mut BTreeSet<String>,
) -> Result<(), PlanEvidenceError> {
    let unreadable = |e: std::io::Error| PlanEvidenceError::FileUnreadable {
        path: folder.into(),
        detail: e.to_string(),
    };
    for entry in fs::read_dir(tree.join(folder)).map_err(unreadable)? {
        let entry = entry.map_err(unreadable)?;
        let name = entry.file_name();
        let name = name
            .to_str()
            .ok_or_else(|| malformed(folder, "it holds a file name that is not UTF-8"))?;
        let path = format!("{folder}/{name}");
        let kind = entry.file_type().map_err(unreadable)?;
        if kind.is_dir() && !SOURCE_TREE_SKIP_DIRS.contains(&name) {
            collect_files(tree, &path, out)?;
        } else if kind.is_file() {
            out.insert(path);
        }
    }
    Ok(())
}

/// The pins of `franken-stack.lock` and the commits that the plan cites, each with its archive if one was measured.
fn pins(
    tree: &Path,
    archives: &BTreeMap<String, MeasuredArchive>,
) -> Result<Vec<ReproduciblePin>, PlanEvidenceError> {
    let lock = decode_stack_lock_toml(&read_text(tree, STACK_LOCK_PATH)?)
        .map_err(|e| malformed(STACK_LOCK_PATH, e))?;
    let locked = lock.records.into_iter().map(|record| {
        let pin = record.pin;
        (
            pin.locator,
            pin.commit_or_version,
            pin.evidence_status,
            pin.archive_bundle,
            false,
        )
    });
    let cited = CITED_COMMITS.iter().map(|(locator, commit)| {
        let status = EvidenceStatus::CheckedAtPinnedSource {
            pin: (*commit).into(),
            archive: None,
        };
        ((*locator).into(), (*commit).into(), status, None, true)
    });

    let mut pins: BTreeMap<String, ReproduciblePin> = BTreeMap::new();
    for (locator, commit_or_version, evidence_status, locked_archive, reference_only) in
        locked.chain(cited)
    {
        let mut pin = ReproduciblePin {
            pin_id: pin_id(&locator, &commit_or_version),
            commit_or_version,
            remote_locator: (!locator.starts_with("local-unpushed://")).then_some(locator),
            archive_bundle: None,
            evidence_status,
            reference_only,
        };
        let identity = pin.identity();
        if let Some((path, measured)) = archives
            .iter()
            .find(|(_, measured)| identity.as_ref() == Some(&measured.identity))
        {
            if let Some(expected) = locked_archive
                && expected != measured.digest
            {
                return Err(PlanEvidenceError::ArchiveDigestMismatch {
                    pin_id: pin.pin_id,
                    expected,
                    actual: measured.digest.clone(),
                });
            }
            // The archive holds the pinned source, whatever kept the lock's author from resolving it.
            let checked = match &pin.evidence_status {
                EvidenceStatus::CheckedAtPinnedSource { pin, .. } => Some(pin.clone()),
                _ => Some(pin.commit_or_version.clone()).filter(|id| is_valid_full_commit_hex(id)),
            };
            if let Some(checked) = checked {
                pin.evidence_status = EvidenceStatus::CheckedAtPinnedSource {
                    pin: checked,
                    archive: Some(measured.digest.clone()),
                };
            }
            pin.archive_bundle = Some(PathDigest {
                path: path.clone(),
                digest: measured.digest.clone(),
            });
        }
        match pins.entry(pin.pin_id.clone()) {
            Entry::Vacant(slot) => {
                slot.insert(pin);
            }
            Entry::Occupied(known) if *known.get() != pin => {
                return Err(PlanEvidenceError::InvalidPin {
                    pin_id: pin.pin_id,
                    detail: "two lock records describe it differently".into(),
                });
            }
            Entry::Occupied(_) => {}
        }
    }
    Ok(pins.into_values().collect())
}

/// `asupersync@0.7.0` or `frankensim@1db0c116`.
fn pin_id(locator: &str, commit_or_version: &str) -> String {
    let name = locator.rsplit(['/', '#']).next().unwrap_or(locator);
    let at = if is_valid_full_commit_hex(commit_or_version) {
        &commit_or_version[..8]
    } else {
        commit_or_version.trim_start_matches('=')
    };
    format!("{}@{at}", name.trim_end_matches(".git"))
}

/// Every source of [`SOURCE_REGISTRIES`] that may be used, with its receipt.
fn sources(
    tree: &Path,
    receipts: &BTreeMap<String, WireDigest>,
) -> Result<Vec<SourceReceiptRef>, PlanEvidenceError> {
    let mut sources: BTreeMap<String, SourceReceiptRef> = BTreeMap::new();
    for path in SOURCE_REGISTRIES {
        for row in source_rows(path, &read_text(tree, path)?)? {
            if row.licence_tier != "T4Banned" {
                sources.entry(row.source_id.clone()).or_insert(row);
            }
        }
    }
    if let Some(id) = receipts.keys().find(|id| !sources.contains_key(*id)) {
        return Err(PlanEvidenceError::Incomplete(format!(
            "a registry row for the source `{id}`, which has a receipt"
        )));
    }
    for (id, receipt) in receipts {
        if let Some(source) = sources.get_mut(id) {
            source.receipt_digest = Some(receipt.clone());
        }
    }
    Ok(sources.into_values().collect())
}

/// Read `source_id`, `canonical_url` and the licence tier of each `[[sources]]` row. `fquarry-core` owns the format and
/// `registry-check` its other rules.
fn source_rows(path: &str, text: &str) -> Result<Vec<SourceReceiptRef>, PlanEvidenceError> {
    let mut rows: Vec<SourceReceiptRef> = Vec::new();
    let mut in_row = false;
    for line in text.lines().map(str::trim) {
        if line.starts_with('[') {
            in_row = line == "[[sources]]";
            if in_row {
                rows.push(SourceReceiptRef {
                    source_id: String::new(),
                    locator: String::new(),
                    licence_tier: String::new(),
                    receipt_digest: None,
                });
            }
            continue;
        }
        let (Some((key, value)), Some(row), true) = (line.split_once('='), rows.last_mut(), in_row)
        else {
            continue;
        };
        let quoted = |text: &str| text.split('"').nth(1).unwrap_or_default().to_owned();
        match key.trim() {
            "source_id" => row.source_id = quoted(value),
            "canonical_url" => row.locator = quoted(value),
            "licence" => {
                row.licence_tier = value
                    .split_once("tier")
                    .map(|(_, tier)| quoted(tier))
                    .unwrap_or_default();
            }
            _ => {}
        }
    }
    if rows.is_empty() {
        return Err(malformed(path, "it has no `[[sources]]` row"));
    }
    if let Some(row) = rows
        .iter()
        .find(|row| row.source_id.is_empty() || row.licence_tier.is_empty())
    {
        return Err(malformed(
            path,
            format!("the row `{}` lacks an id or a tier", row.source_id),
        ));
    }
    Ok(rows)
}

/// The part of a `stage.json` that the reproduction uses.
#[derive(Deserialize)]
struct StageFile {
    registration: StageFileRegistration,
}

#[derive(Deserialize)]
struct StageFileRegistration {
    gate: String,
    allowed_args: Vec<TypedArgRule>,
    allowed_oracles: Vec<OracleRef>,
    expected_outputs: Vec<OutputDigest>,
}

/// Every M0 battery that has a committed stage file. [`super::bundle::require_m0_answers`] names the others.
fn known_answers(tree: &Path) -> Result<Vec<KnownAnswerArtifactRef>, PlanEvidenceError> {
    let mut batteries = Vec::new();
    for (battery_id, gate) in M0_REPRODUCED_BATTERIES {
        let path = format!("{KNOWN_ANSWERS_DIR}/{}/stage.json", gate.to_lowercase());
        if !tree.join(&path).is_file() {
            continue;
        }
        let (stage, _): (StageFile, Vec<u8>) = from_strict_json(&read(tree, &path)?, VERIFY_BUDGET)
            .map_err(|e| malformed(&path, e))?;
        let stage = stage.registration;
        if stage.gate != gate {
            return Err(malformed(&path, format!("it registers {}", stage.gate)));
        }
        let argv = stage
            .allowed_args
            .into_iter()
            .filter_map(|rule| Some([rule.flag, rule.allowed_values.into_iter().next()?]))
            .flatten()
            .collect();
        batteries.push(KnownAnswerArtifactRef {
            battery_id: battery_id.into(),
            gate_id: gate.into(),
            stage: digest_file(tree, &path)?,
            argv,
            oracles: stage.allowed_oracles,
            expected_outputs: stage.expected_outputs,
        });
    }
    Ok(batteries)
}

/// The plan's FACT statements: each labelled paragraph or list item outside code fences, with its first line.
fn fact_statements(plan: &str) -> Vec<(usize, String)> {
    let mut statements: Vec<(usize, String)> = Vec::new();
    let (mut in_fence, mut open) = (false, false);
    for (index, line) in plan.lines().map(str::trim).enumerate() {
        if line.starts_with("```") {
            in_fence = !in_fence;
            open = false;
        } else if in_fence || line.is_empty() {
            open = false;
        } else if let (true, false, Some((_, text))) =
            (open, line.starts_with("- "), statements.last_mut())
        {
            text.push(' ');
            text.push_str(line);
        } else {
            statements.push((index + 1, line.to_owned()));
            open = true;
        }
    }
    statements.retain(|(_, text)| paragraph_has_fact_label(text));
    statements
}

/// Tag every FACT of the plan with the evidence that the bundle holds for it.
fn fact_premises(
    tree: &Path,
    pins: &[ReproduciblePin],
) -> Result<Vec<PremiseEntry>, PlanEvidenceError> {
    let register = read_text(tree, MOR_CASE_PATH)?;
    let rulings = read_text(tree, ADJUDICATION_PATH)?;
    let evidence = Evidence {
        tree,
        pins,
        register_ids: parse_mor_case_ids(&register),
        ruling_ids: ruling_ids(&rulings).map(str::to_owned).collect(),
    };
    fact_statements(&read_text(tree, PLAN_PATH)?)
        .into_iter()
        .map(|(line, text)| {
            let (anchor, status) = evidence.of(&text)?;
            Ok(PremiseEntry {
                premise: PremiseRef {
                    premise_id: format!("plan:{line}"),
                    label: PremiseLabel::Fact,
                    anchor,
                    source_id: None,
                    summary: text.chars().take(160).collect(),
                },
                status: Some(status),
            })
        })
        .collect()
}

/// Ruling ids such as `ADJ-X7-1`.
fn ruling_ids(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_ascii_alphanumeric() && c != '-')
        .filter(|word| word.starts_with("ADJ-"))
}

struct Evidence<'a> {
    tree: &'a Path,
    pins: &'a [ReproduciblePin],
    register_ids: BTreeSet<String>,
    ruling_ids: BTreeSet<String>,
}

impl Evidence<'_> {
    /// The anchor that supports a statement and the status it gives: a line of a pinned source, else a row of
    /// `MOR_CASE.md`, a ruling, or a committed file that the statement names. An anchor that leads nowhere outweighs
    /// the others, and a bare URL is no evidence that a reader of the bundle can check.
    fn of(&self, text: &str) -> Result<(String, EvidenceStatus), PlanEvidenceError> {
        let not_here = |anchor: &str, why: String| {
            Ok((anchor.to_owned(), EvidenceStatus::NotReproducedHere { why }))
        };
        let companion = |anchor: &str, path: &str| {
            let doc = digest_file(self.tree, path)?;
            Ok((
                anchor.to_owned(),
                EvidenceStatus::ReportedInCompanion { doc },
            ))
        };
        let rows = extract_e_ids(text);
        if let Some(id) = rows.iter().find(|id| !self.register_ids.contains(*id)) {
            return not_here(id, format!("{MOR_CASE_PATH} has no row {id}"));
        }
        let mut sources = Vec::new();
        for (place, commit) in path_line_commit_anchors(text) {
            let anchor = format!("{place}@{commit}");
            let mut pinned: Vec<&ReproduciblePin> = self.pins.iter().collect();
            pinned.retain(|pin| pin.commit().is_some_and(|id| id.starts_with(commit)));
            let [pin, others @ ..] = pinned.as_slice() else {
                return not_here(&anchor, format!("no pin of the bundle is at {commit}"));
            };
            if others.iter().any(|other| other.commit() != pin.commit()) {
                return not_here(&anchor, format!("{commit} fits more than one pin"));
            }
            sources.push((anchor, *pin));
        }
        if let Some((anchor, pin)) = sources.into_iter().next() {
            return Ok((
                anchor,
                EvidenceStatus::CheckedAtPinnedSource {
                    pin: pin.commit().unwrap_or_default().to_owned(),
                    archive: pin.archive_bundle.as_ref().map(|a| a.digest.clone()),
                },
            ));
        }
        if let Some(id) = rows.first() {
            return companion(id, MOR_CASE_PATH);
        }
        if let Some(id) = ruling_ids(text).find(|id| self.ruling_ids.contains(*id)) {
            return companion(id, ADJUDICATION_PATH);
        }
        if let Some(path) = self.named_file(text) {
            return companion(path, path);
        }
        not_here(
            "",
            "the statement names nothing that the bundle holds".into(),
        )
    }

    /// The first file of the export that the text names by its path.
    fn named_file<'t>(&self, text: &'t str) -> Option<&'t str> {
        text.split(|c: char| c.is_whitespace() || "`()[],;\"'".contains(c))
            .map(|word| word.trim_end_matches(['.', ':']))
            .find(|word| {
                word.contains('/')
                    && !word.starts_with('/')
                    && !word.split('/').any(|part| part == "..")
                    && self.tree.join(word).is_file()
            })
    }
}
