//! The roster rule of `xtask registry-check` (BD-019.07): every entry of a mirror roster is read by a
//! registered dialect or is listed, with its reason, as holding no table. The rule itself is
//! [`RosterAgreement::disagreements`]; this module reads the files and checks the rosters' digests.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use fquarry_core::data_contract::rights::EndpointStatus;
use fquarry_core::data_contract::sources::{MirrorRosterFile, decode_mirror_roster_strict};
use fquarry_wire::corpus::roster::{RosterAgreement, RosterEntryRef};
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

const DIALECTS_REL: &str = "registries/dialects.toml";

/// The parts of `registries/dialects.toml` that the rule needs. `fquarry-ingest` decodes all of it.
#[derive(Deserialize)]
struct Dialects {
    dialects: Vec<Dialect>,
    roster_agreement: RosterAgreement,
}

#[derive(Deserialize)]
struct Dialect {
    dialect_id: String,
    source_ids: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct RosterAgreementReport {
    /// Each roster with its SHA-256.
    pub rosters: BTreeMap<String, String>,
    pub entries: usize,
    pub with_dialect: usize,
    /// Entries without a table, by reason.
    pub not_tabular: BTreeMap<&'static str, usize>,
}

/// Checks the registries below `root`. Every disagreement is reported, not only the first.
pub fn check(root: &Path) -> Result<RosterAgreementReport, Vec<String>> {
    let read = |path: &str| {
        fs::read_to_string(root.join(path))
            .map_err(|err| vec![format!("cannot read `{path}`: {err}")])
    };
    let parsed: Dialects = toml::from_str(&read(DIALECTS_REL)?)
        .map_err(|err| vec![format!("cannot decode `{DIALECTS_REL}`: {err}")])?;
    let agreement = &parsed.roster_agreement;

    let mut found = Vec::new();
    let mut pins = BTreeMap::new();
    let mut rosters: Vec<MirrorRosterFile> = Vec::new();
    for pin in &agreement.rosters {
        let text = read(&pin.path)?;
        let sha256: String = Sha256::digest(text.as_bytes())
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        if sha256 != pin.sha256.as_str() {
            let path = &pin.path;
            found.push(format!(
                "`{path}` has SHA-256 {sha256}, not the recorded one"
            ));
        }
        pins.insert(pin.path.clone(), sha256);
        let (roster, _) = decode_mirror_roster_strict(&text)
            .map_err(|err| vec![format!("cannot decode `{}`: {}", pin.path, err.message)])?;
        rosters.push(roster);
    }
    if rosters.is_empty() {
        found.push("the agreement names no roster".to_owned());
    }

    let entries: Vec<RosterEntryRef<'_>> = rosters
        .iter()
        .flat_map(|roster| &roster.sources)
        .map(|entry| RosterEntryRef {
            source_id: &entry.source_id,
            dialect_id: &entry.dialect_id,
            unavailable: entry.expected_status == EndpointStatus::Unavailable,
        })
        .collect();
    let dialects = parsed
        .dialects
        .iter()
        .map(|row| {
            let sources = row.source_ids.iter().map(String::as_str).collect();
            (row.dialect_id.as_str(), sources)
        })
        .collect();
    found.extend(agreement.disagreements(&entries, &dialects));
    if !found.is_empty() {
        return Err(found);
    }

    let mut not_tabular: BTreeMap<&'static str, usize> = BTreeMap::new();
    for entry in &entries {
        if let Some(group) = agreement.not_tabular(entry.source_id) {
            *not_tabular.entry(group.reason.as_str()).or_default() += 1;
        }
    }
    Ok(RosterAgreementReport {
        rosters: pins,
        entries: entries.len(),
        with_dialect: entries.len() - not_tabular.values().sum::<usize>(),
        not_tabular,
    })
}
