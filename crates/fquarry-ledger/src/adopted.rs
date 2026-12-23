//! Reads one captured file from the store that `fquarry-ingest adopt` writes (BD-019.07).
//!
//! `objects/<sha256>` holds each captured file and `terms/<sha256>` the publisher's terms as captured with
//! it. `rows/<sha256>` holds the file's accepted rows. `adoptions/<source>/<receipt>.json` joins the three
//! and names the mirror receipt that vouches for the file. Nothing is written here, and nothing takes the
//! place of a missing or changed file.

use std::fmt;
use std::fs::File;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

use fquarry_wire::WireDigest;
use fquarry_wire::corpus::quarantine_worker::MAX_WORKER_INPUT_BYTES;
use fquarry_wire::corpus::sha256_wire_digest;
use fquarry_wire::corpus::table_rows::{ADOPTION_BUDGET, AdoptionRecord, MAX_ACCEPTED_ROWS_BYTES};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AdoptedError {
    /// The store does not hold what was asked for, or holds something else in its place.
    Unusable(&'static str),
    /// The file system did not let the store be read.
    Unreadable,
}

impl AdoptedError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Unusable(_) => crate::FQUARRY_REF_267,
            Self::Unreadable => crate::FQUARRY_REF_235,
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::Unusable(_) => 8,
            Self::Unreadable => 5,
        }
    }
}

impl fmt::Display for AdoptedError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Unusable(why) => why,
            Self::Unreadable => "the store could not be read",
        })
    }
}

impl std::error::Error for AdoptedError {}

/// One adopted file. Its parts are read when they are asked for.
#[derive(Clone, Debug)]
pub struct AdoptedFile {
    store: PathBuf,
    record: AdoptionRecord,
}

impl AdoptedFile {
    /// Opens the adoption of `receipt`. The record has to be about that receipt and that source.
    pub fn open(store: &Path, source_id: &str, receipt: &WireDigest) -> Result<Self, AdoptedError> {
        if source_id.starts_with('.') || source_id.contains(['/', '\\']) {
            return Err(AdoptedError::Unusable("the source has no valid name"));
        }
        let path = store
            .join("adoptions")
            .join(source_id)
            .join(format!("{}.json", receipt.as_str()));
        let record = read_bounded(&path, ADOPTION_BUDGET.max_encoded_bytes as u64)?;
        let record = AdoptionRecord::decode(&record)
            .ok()
            .filter(|record| {
                record.receipt_sha256 == *receipt && record.request.source_id == source_id
            })
            .ok_or(AdoptedError::Unusable(
                "the adoption record is damaged or belongs to another receipt",
            ))?;
        Ok(Self {
            store: store.to_owned(),
            record,
        })
    }

    pub fn record(&self) -> &AdoptionRecord {
        &self.record
    }

    /// The file as it was captured.
    pub fn content(&self) -> Result<Vec<u8>, AdoptedError> {
        self.checked("objects", &self.record.request.content_sha256)
    }

    /// The publisher's terms as they were captured with the file.
    pub fn terms(&self) -> Result<Vec<u8>, AdoptedError> {
        self.checked("terms", &self.record.terms_sha256)
    }

    /// The accepted rows. Their digest is checked by `AcceptedRowsReader::open`, which decodes them.
    pub fn rows(&self) -> Result<Vec<u8>, AdoptedError> {
        let path = self
            .store
            .join("rows")
            .join(self.record.rows_sha256.as_str());
        read_bounded(&path, MAX_ACCEPTED_ROWS_BYTES)
    }

    fn checked(&self, kind: &str, digest: &WireDigest) -> Result<Vec<u8>, AdoptedError> {
        let path = self.store.join(kind).join(digest.as_str());
        let bytes = read_bounded(&path, MAX_WORKER_INPUT_BYTES as u64)?;
        if sha256_wire_digest(&bytes) != *digest {
            return Err(AdoptedError::Unusable(
                "a stored file does not have the digest that was recorded",
            ));
        }
        Ok(bytes)
    }
}

fn read_bounded(path: &Path, limit: u64) -> Result<Vec<u8>, AdoptedError> {
    let refusal = |e: std::io::Error| match e.kind() {
        ErrorKind::NotFound => {
            AdoptedError::Unusable("the store does not hold this receipt's file")
        }
        _ => AdoptedError::Unreadable,
    };
    let mut bytes = Vec::new();
    File::open(path)
        .and_then(|file| file.take(limit + 1).read_to_end(&mut bytes))
        .map_err(refusal)?;
    if bytes.len() as u64 > limit {
        return Err(AdoptedError::Unusable(
            "a stored file is larger than any that ingest writes",
        ));
    }
    Ok(bytes)
}
