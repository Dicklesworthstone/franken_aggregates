//! What each entry of a mirror roster holds (BD-019.07): `[roster_agreement]` in
//! `registries/dialects.toml`. A roster names a dialect for every entry, also for pages without a table,
//! and a frozen roster is never edited. This table says which registered dialect reads an entry whose
//! dialect has another name there, and which entries hold no table at all.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::WireDigest;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RosterAgreement {
    /// The rosters whose entries are described here, each with the digest it had then.
    pub rosters: Vec<RosterPin>,
    /// From `source_id` to the dialect that reads it, where the roster uses another name.
    #[serde(default)]
    pub read_as: BTreeMap<String, String>,
    #[serde(default)]
    pub not_tabular: Vec<NotTabular>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RosterPin {
    /// From the root of the repository.
    pub path: String,
    pub sha256: WireDigest,
}

/// Entries that hold no table, for one reason.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotTabular {
    pub reason: NotTabularReason,
    pub why: String,
    pub source_ids: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum NotTabularReason {
    /// A web page that leads to data or describes a program.
    IndexPage,
    /// Text for people: a case document, a regulation, a notice, a guide, a report on one pit.
    Document,
    /// The description of a data service. Its rows are at other addresses.
    ServiceDescription,
    /// The roster has the entry as `Unavailable`, so there is nothing to read.
    NoFile,
}

impl NotTabularReason {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::IndexPage => "IndexPage",
            Self::Document => "Document",
            Self::ServiceDescription => "ServiceDescription",
            Self::NoFile => "NoFile",
        }
    }
}

/// The parts of a roster entry that the agreement is about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RosterEntryRef<'a> {
    pub source_id: &'a str,
    pub dialect_id: &'a str,
    pub unavailable: bool,
}

impl RosterAgreement {
    /// The group that says `source_id` holds no table, if one does.
    pub fn not_tabular(&self, source_id: &str) -> Option<&NotTabular> {
        self.not_tabular
            .iter()
            .find(|group| group.source_ids.iter().any(|id| id == source_id))
    }

    /// Every way in which the agreement, the entries of its rosters and the dialects (each with its
    /// sources) contradict each other. An entry resolves in exactly one way: its own dialect is registered
    /// for it, `read_as` names one that is, or it is listed once as holding no table.
    pub fn disagreements(
        &self,
        entries: &[RosterEntryRef<'_>],
        dialects: &BTreeMap<&str, Vec<&str>>,
    ) -> Vec<String> {
        let mut found = Vec::new();
        let reads = |dialect: &str, source: &str| {
            dialects
                .get(dialect)
                .is_some_and(|sources| sources.contains(&source))
        };
        let mut listed: BTreeMap<&str, usize> = BTreeMap::new();
        for group in &self.not_tabular {
            if group.why.trim().is_empty() || group.source_ids.is_empty() {
                let reason = group.reason.as_str();
                found.push(format!("a `{reason}` group has no `why` or no entries"));
            }
            for id in &group.source_ids {
                *listed.entry(id).or_default() += 1;
            }
        }
        for entry in entries {
            let id = entry.source_id;
            let renamed = self.read_as.get(id);
            if let Some(dialect) = renamed
                && !reads(dialect, id)
            {
                found.push(if dialects.contains_key(dialect.as_str()) {
                    format!("`{id}` is read as `{dialect}`, which is not registered for it")
                } else {
                    format!("`{id}` is read as `{dialect}`, which is not a registered dialect")
                });
            }
            let ways = usize::from(reads(entry.dialect_id, id))
                + usize::from(renamed.is_some())
                + listed.get(id).copied().unwrap_or(0);
            if ways == 0 {
                let dialect = entry.dialect_id;
                found.push(format!(
                    "`{id}` names `{dialect}`, which is not registered for it, and no reason says why"
                ));
            } else if ways > 1 {
                found.push(format!("`{id}` resolves in {ways} ways"));
            }
            if !entry.unavailable
                && let Some(group) = self.not_tabular(id)
                && group.reason == NotTabularReason::NoFile
            {
                found.push(format!(
                    "`{id}` is listed as having no file, but a roster can fetch it"
                ));
            }
        }
        let known: BTreeSet<&str> = entries.iter().map(|entry| entry.source_id).collect();
        for id in self
            .read_as
            .keys()
            .map(String::as_str)
            .chain(listed.into_keys())
        {
            if !known.contains(id) {
                found.push(format!("`{id}` is described here but is in no roster"));
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn agreement() -> RosterAgreement {
        let group = |reason, id: &str| NotTabular {
            reason,
            why: "Invented.".into(),
            source_ids: vec![id.into()],
        };
        RosterAgreement {
            rosters: Vec::new(),
            read_as: BTreeMap::from([("renamed".to_owned(), "table_v1".to_owned())]),
            not_tabular: vec![
                group(NotTabularReason::IndexPage, "page"),
                group(NotTabularReason::NoFile, "gone"),
            ],
        }
    }

    fn found(agreement: &RosterAgreement, entries: &[RosterEntryRef<'_>]) -> Vec<String> {
        let dialects =
            BTreeMap::from([("table_v1", vec!["plain", "renamed"]), ("other_v1", vec![])]);
        agreement.disagreements(entries, &dialects)
    }

    const fn entry(
        source_id: &'static str,
        dialect_id: &'static str,
        unavailable: bool,
    ) -> RosterEntryRef<'static> {
        RosterEntryRef {
            source_id,
            dialect_id,
            unavailable,
        }
    }

    const ENTRIES: [RosterEntryRef<'static>; 4] = [
        entry("plain", "table_v1", false),
        entry("renamed", "name_in_the_roster", false),
        entry("page", "page_html_v1", false),
        entry("gone", "table_v1", true),
    ];

    #[test]
    fn every_entry_resolves_in_exactly_one_way() {
        assert_eq!(found(&agreement(), &ENTRIES), Vec::<String>::new());
        assert_eq!(
            agreement().not_tabular("page").unwrap().reason,
            NotTabularReason::IndexPage
        );
        assert_eq!(agreement().not_tabular("plain"), None);
    }

    #[test]
    fn each_contradiction_is_named() {
        type Change = fn(&mut RosterAgreement);
        let cases: [(Change, &str); 8] = [
            (
                |a| a.read_as.clear(),
                "`renamed` names `name_in_the_roster`",
            ),
            (
                |a| *a.read_as.get_mut("renamed").unwrap() = "missing_v1".into(),
                "`missing_v1`, which is not a registered dialect",
            ),
            (
                |a| *a.read_as.get_mut("renamed").unwrap() = "other_v1".into(),
                "`other_v1`, which is not registered for it",
            ),
            (
                |a| a.not_tabular[0].source_ids[0] = "elsewhere".into(),
                "`elsewhere` is described here but is in no roster",
            ),
            (
                |a| a.not_tabular[0].source_ids.push("plain".into()),
                "`plain` resolves in 2 ways",
            ),
            (
                |a| a.not_tabular[1].source_ids.push("page".into()),
                "`page` resolves in 2 ways",
            ),
            (
                |a| a.not_tabular[0].reason = NotTabularReason::NoFile,
                "`page` is listed as having no file",
            ),
            (
                |a| a.not_tabular[0].why = " ".into(),
                "a `IndexPage` group has no `why`",
            ),
        ];
        for (change, expected) in cases {
            let mut changed = agreement();
            change(&mut changed);
            let found = found(&changed, &ENTRIES);
            assert!(
                found.iter().any(|line| line.contains(expected)),
                "{expected}: {found:?}"
            );
        }
    }
}
