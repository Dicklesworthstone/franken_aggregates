//! `fquarry-ingest stage`: writes the folder that `fquarry corpus build --tier mvc-0` reads, from the
//! files that `adopt` took over (BD-019.07).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::table_rows::{AcceptedRowsReader, AdoptionRecord};
use fquarry_wire::corpus::{CORPUS_WIRE_BUDGET, MeasurementLineageWire};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::adopt::stored;
use crate::cas_adopt::{publish, store_refusal, write_whole};
use crate::{IngestError, sha256_wire_digest};

const SOURCES_TOML: &str = include_str!("../../../../registries/sources.toml");

/// The groups of `registries/sources.toml` that make up MVC-0 (§38.8), and two sources of a group that
/// is otherwise outside it.
const MVC0_GROUPS: [&str; 11] = [
    "msha.core",
    "usgs.mis_ts",
    "pa.dep_im",
    "va.dmm_prod",
    "ok.dom_prod",
    "txdot.rsqc",
    "dot.lettings",
    "bls.eia_macro",
    "sec.edgar_agg",
    "doj_ftc.cis",
    "mvc0.non_week1",
];
const MVC0_SINGLE_SOURCES: [&str; 2] = ["tceq.apo", "nc.deq_dot"];

/// §38.8: Virginia is for development, Pennsylvania and Oklahoma are held out. Each state collects its
/// own returns from the operators, so no table is computed from another.
const CALIBRATION: [&str; 1] = ["va.dmm"];
const HOLDOUT: [&str; 2] = ["pa.dep_im", "ok.dom"];

/// How long a staged grant lasts after the capture. The terms are read again before it ends.
const GRANT_DAYS: i128 = 90;
const DAY_NANOS: i128 = 86_400_000_000_000;

#[derive(Deserialize)]
struct Catalogue {
    sources: Vec<CatalogueSource>,
}

#[derive(Deserialize)]
struct CatalogueSource {
    source_id: String,
    display_group: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Staged {
    pub corpus_inputs: PathBuf,
    pub corpus_inputs_sha256: WireDigest,
    /// True if any staged file is not a real public capture.
    pub synthetic: bool,
    /// Source and receipt of every staged table.
    pub staged: BTreeMap<String, WireDigest>,
    /// Sources of MVC-0 for which nothing was adopted.
    pub missing: Vec<String>,
    /// Adopted sources that MVC-0 does not contain.
    pub not_in_corpus: Vec<String>,
}

/// Stages the latest adopted capture of every MVC-0 source. All files are checked before the first
/// write, and `corpus_inputs.json` is replaced last.
pub fn stage(store: &Path, out: &Path) -> Result<Staged, IngestError> {
    let store = fs::canonicalize(store)
        .map_err(|e| store_refusal("store_unreadable", format!("{}: {e}", store.display())))?;
    let catalogue: Catalogue = toml::from_str(SOURCES_TOML)
        .map_err(|e| store_refusal("catalogue_unreadable", e.to_string()))?;
    let members: BTreeSet<String> = catalogue
        .sources
        .into_iter()
        .filter(|source| {
            MVC0_GROUPS.contains(&source.display_group.as_str())
                || MVC0_SINGLE_SOURCES.contains(&source.source_id.as_str())
        })
        .map(|source| source.source_id)
        .collect();
    let (adopted, not_in_corpus): (BTreeMap<_, _>, BTreeMap<_, _>) = latest_adoptions(&store)?
        .into_iter()
        .partition(|(source, _)| members.contains(source));
    if adopted.is_empty() {
        return Err(store_refusal(
            "nothing_adopted",
            format!("{} holds no table of MVC-0", store.display()),
        ));
    }
    for record in adopted.values() {
        check_stored_files(&store, record)?;
    }

    let mut files: Vec<(PathBuf, Vec<u8>)> = Vec::new();
    let mut sources = Vec::new();
    let mut grants = Vec::new();
    for (source_id, record) in &adopted {
        let report = encode(&record.summary.report)?;
        let report_file =
            Path::new("reports").join(format!("{}.json", sha256_wire_digest(&report).as_str()));
        sources.push(json!({
            "source_id": source_id,
            "dialect_id": record.request.dialect_id,
            "vintage_tag": record.vintage_tag,
            "origin": record.origin,
            "content_sha256": record.request.content_sha256,
            "terms_sha256": record.terms_sha256,
            "quarantine_report_file": report_file,
            "suppressed_cells_count": record.summary.suppressed_cells_count,
            "zero_coerced_suppressions": 0,
        }));
        files.push((report_file, report));
        let start = record.retrieved_at.as_nanos();
        grants.push(json!({
            "grant_id": format!("grant.mvc0.{source_id}.{}", record.vintage_tag),
            "source_id": source_id,
            "cut_id": "cut.m0.mvc0",
            "artifact_class": "derived_claims_projection",
            "purpose": "public_analysis",
            "recipient": "staged-human-review",
            "valid_start_ns": start.to_string(),
            "valid_end_ns": (start + GRANT_DAYS * DAY_NANOS).to_string(),
            "terms_sha256": record.terms_sha256,
        }));
    }
    let grants = encode(&grants)?;
    let grants_file = PathBuf::from(format!(
        "grants-{}.json",
        sha256_wire_digest(&grants).as_str()
    ));
    let (calibration, holdout) = (nodes(&adopted, &CALIBRATION), nodes(&adopted, &HOLDOUT));
    let lineage = [calibration.as_slice(), &holdout].concat();
    let synthetic = adopted
        .values()
        .any(|record| record.origin.is_non_real_substitute());
    let inputs = encode(&json!({
        "schema": "fquarry.corpus-build-inputs.v1",
        "corpus_id": "mvc-0",
        "synthetic": synthetic,
        "cas_dir": store,
        "sources": sources,
        "grants_file": grants_file,
        "calibration_nodes": fields(&calibration),
        "holdout_nodes": fields(&holdout),
        "lineage_graph": lineage,
        "compiled_geo_digests": [],
    }))?;
    files.push((grants_file, grants));

    let out = std::path::absolute(out)
        .map_err(|e| store_refusal("stage_folder", format!("{}: {e}", out.display())))?;
    for (file, bytes) in &files {
        publish(&out.join(file), bytes)?;
    }
    let corpus_inputs = out.join("corpus_inputs.json");
    write_whole(&corpus_inputs, &inputs)?;
    Ok(Staged {
        corpus_inputs,
        corpus_inputs_sha256: sha256_wire_digest(&inputs),
        synthetic,
        missing: members
            .into_iter()
            .filter(|source| !adopted.contains_key(source))
            .collect(),
        staged: adopted
            .into_iter()
            .map(|(source, record)| (source, record.receipt_sha256))
            .collect(),
        not_in_corpus: not_in_corpus.into_keys().collect(),
    })
}

/// The latest capture of each source, by retrieval time and then by receipt digest.
fn latest_adoptions(store: &Path) -> Result<BTreeMap<String, AdoptionRecord>, IngestError> {
    let folder = store.join("adoptions");
    let unreadable =
        |e: std::io::Error| store_refusal("store_unreadable", format!("{}: {e}", folder.display()));
    let mut latest: BTreeMap<String, AdoptionRecord> = BTreeMap::new();
    let sources = match fs::read_dir(&folder) {
        Ok(sources) => sources,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(latest),
        Err(e) => return Err(unreadable(e)),
    };
    for source in sources {
        for file in fs::read_dir(source.map_err(unreadable)?.path()).map_err(unreadable)? {
            let path = file.map_err(unreadable)?.path();
            // An interrupted write leaves a file that ends in `.tmp`.
            if path.extension().is_none_or(|extension| extension != "json") {
                continue;
            }
            let bytes = fs::read(&path).map_err(unreadable)?;
            let record = AdoptionRecord::decode(&bytes).map_err(|e| {
                store_refusal(
                    "corrupt_adoption_record",
                    format!("{}: {}", path.display(), e.message),
                )
            })?;
            let expected = folder
                .join(&record.request.source_id)
                .join(format!("{}.json", record.receipt_sha256.as_str()));
            if path != expected {
                return Err(store_refusal(
                    "misplaced_adoption_record",
                    format!("{} names another source or receipt", path.display()),
                ));
            }
            let order = |r: &AdoptionRecord| (r.retrieved_at.as_nanos(), r.receipt_sha256.clone());
            let source_id = record.request.source_id.clone();
            if latest
                .get(&source_id)
                .is_none_or(|before| order(before) < order(&record))
            {
                latest.insert(source_id, record);
            }
        }
    }
    Ok(latest)
}

/// Reads every stored file of a record again and checks its digest, and that the rows are the record's.
fn check_stored_files(store: &Path, record: &AdoptionRecord) -> Result<(), IngestError> {
    let read = |kind: &str, digest: &WireDigest| {
        let path = store.join(stored(kind, digest));
        let bytes = fs::read(&path)
            .map_err(|e| store_refusal("missing_cas_blob", format!("{}: {e}", path.display())))?;
        if &sha256_wire_digest(&bytes) != digest {
            return Err(store_refusal(
                "cas_blob_hash_mismatch",
                format!("{} was changed after it was stored", path.display()),
            ));
        }
        Ok(bytes)
    };
    read("objects", &record.request.content_sha256)?;
    read("terms", &record.terms_sha256)?;
    let rows = read("rows", &record.rows_sha256)?;
    let reader = AcceptedRowsReader::open(&rows, &record.rows_sha256)
        .map_err(|e| store_refusal("corrupt_row_object", e.message))?;
    if !record.describes(reader.header()) {
        return Err(store_refusal(
            "row_object_of_another_file",
            format!(
                "the rows of `{}` belong to another parse",
                record.request.source_id
            ),
        ));
    }
    Ok(())
}

/// The lineage nodes of those of `sources` that were adopted.
fn nodes(
    adopted: &BTreeMap<String, AdoptionRecord>,
    sources: &[&str],
) -> Vec<MeasurementLineageWire> {
    let adopted = sources.iter().filter_map(|source| adopted.get(*source));
    adopted
        .map(|record| MeasurementLineageWire {
            field: format!(
                "{}:{}:source_tons",
                record.request.source_id, record.vintage_tag
            ),
            measurement_group: Some(format!("state-return:{}", record.request.source_id)),
            edges: Vec::new(),
            residual_witness: None,
            ancestry_complete: true,
        })
        .collect()
}

fn fields(nodes: &[MeasurementLineageWire]) -> Vec<&str> {
    nodes.iter().map(|node| node.field.as_str()).collect()
}

fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, IngestError> {
    let value: Value =
        serde_json::to_value(value).map_err(|e| store_refusal("stage_encoding", e.to_string()))?;
    to_jcs_bytes(&value, CORPUS_WIRE_BUDGET).map_err(|e| store_refusal("stage_encoding", e.message))
}
