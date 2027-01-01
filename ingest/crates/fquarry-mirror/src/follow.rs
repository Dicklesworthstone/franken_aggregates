//! The capture list follows the quarterly USGS report by itself (BD-018.05).
//!
//! USGS gives each report an address of its own, and the mirror fetches only what its frozen list names. So a run can
//! look first at the page that links to all reports. If that page links to a newer one, the run uses a revision of the
//! list in which this one address differs. It passes every check of a revision made by hand, and no address is built
//! from a pattern (App. E.1).
//!
//! The run stores the list it used. The next run finds it there and checks that it goes back to the list that the
//! operator froze, by steps of this kind only. The operator's digest stays the anchor, and there is no other state.

use crate::cas::MirrorCas;
use crate::roster::{FrozenRoster, MirrorRoster, NewUrl, RosterRevision};
use crate::types::{Digest, MirrorError, MirrorReceipt, RefusalCode};

/// The source whose address changes every quarter.
pub const REPORT: &str = "usgs.mis_conagg";
/// The page that links to every report.
pub const REPORT_LIST: &str = "usgs.mis_conagg_hub";

/// A list and the exact bytes that its digest covers.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaptureList {
    pub raw: Vec<u8>,
    pub frozen: FrozenRoster,
}

/// Year and quarter of a report.
type Quarter = (u16, u8);

fn not_followed(why: impl Into<String>) -> MirrorError {
    MirrorError::new(RefusalCode::EndpointOrCanaryUnavailable, why)
}

/// The quarter in the address of a report, such as `…/mis-2026q3-conag.pdf`. Some quarters are spelt `-conagg.pdf`.
fn quarter_of(address: &str) -> Option<Quarter> {
    let (folder, name) = address.rsplit_once('/')?;
    let (year, rest) = name.strip_prefix("mis-")?.split_once('q')?;
    let (number, kind) = rest.split_once('-')?;
    let is_report = folder.contains("://") && year.len() == 4 && number.len() == 1;
    if !is_report || !["conag.pdf", "conagg.pdf"].contains(&kind) {
        return None;
    }
    let number = number.parse().ok().filter(|n| (1..=4).contains(n))?;
    Some((year.parse().ok()?, number))
}

/// The address of the first report after the one at `current` that `page` links to, if there is one. Two addresses for
/// it, or a name of it without such a link, are an error, because then a person has to look.
pub fn next_report(current: &str, page: &str) -> Result<Option<String>, MirrorError> {
    let now = quarter_of(current)
        .ok_or_else(|| not_followed(format!("'{current}' is not the address of a report")))?;
    let links = page.split(['"', '\'']);
    let newer = links.filter_map(|link| Some((quarter_of(link)?, link)));
    let mut newer: Vec<_> = newer.filter(|(quarter, _)| *quarter > now).collect();
    newer.sort_unstable();
    newer.dedup();
    if let [(first, address), rest @ ..] = newer.as_slice() {
        if rest.iter().any(|(quarter, _)| quarter == first) {
            return Err(not_followed(
                "the page has two addresses for the next report",
            ));
        }
        return Ok(Some((*address).to_owned()));
    }
    let (year, number) = if now.1 == 4 {
        (now.0 + 1, 1)
    } else {
        (now.0, now.1 + 1)
    };
    let name = format!("mis-{year}q{number}");
    if page.to_ascii_lowercase().contains(&name) {
        return Err(not_followed(format!(
            "the page names {name} without a link that the mirror knows how to follow"
        )));
    }
    Ok(None)
}

/// `2027-03-02T06:00:07Z`.
fn utc_text(seconds: i64) -> String {
    // Howard Hinnant's civil_from_days.
    let (days, second) = (seconds.div_euclid(86_400), seconds.rem_euclid(86_400));
    let shifted = days + 719_468;
    let (era, of_era) = (shifted.div_euclid(146_097), shifted.rem_euclid(146_097));
    let year = (of_era - of_era / 1_460 + of_era / 36_524 - of_era / 146_096) / 365;
    let of_year = of_era - (365 * year + year / 4 - year / 100);
    let month = (5 * of_year + 2) / 153;
    let day = of_year - (153 * month + 2) / 5 + 1;
    let month = if month < 10 { month + 3 } else { month - 9 };
    let year = year + era * 400 + i64::from(month <= 2);
    let (hour, minute) = (second / 3_600, second / 60 % 60);
    format!(
        "{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{:02}Z",
        second % 60
    )
}

/// Whether `later` is a valid revision of `before` that differs in the address of the report and in nothing else.
fn moves_only_the_report(before: &FrozenRoster, later: &FrozenRoster, cas: &MirrorCas) -> bool {
    let mut sources = before.roster.sources.clone();
    let old = sources.iter_mut().find(|entry| entry.source_id == REPORT);
    if let (Some(old), Some(new)) = (old, later.roster.get(REPORT)) {
        old.canonical_url.clone_from(&new.canonical_url);
    }
    sources == later.roster.sources
        && later.check_revises(before).is_ok()
        && later.check_new_urls(cas).is_ok()
}

impl CaptureList {
    pub fn read(raw: Vec<u8>) -> Result<Self, MirrorError> {
        let frozen = MirrorRoster::from_toml_bytes(&raw)?;
        Ok(Self { raw, frozen })
    }

    fn stored(cas: &MirrorCas, digest: &Digest) -> Result<Self, MirrorError> {
        Self::read(cas.read_verified(&MirrorCas::uri_for_digest(digest), digest)?)
    }

    /// The newest list of an earlier run that goes back to this one, if there is one. A run of another list does not
    /// count, and neither does a revision that changes anything else.
    pub fn newest_used(&self, cas: &MirrorCas) -> Result<Option<Self>, MirrorError> {
        for used in cas.run_rosters()? {
            if used == self.frozen.raw_digest {
                continue;
            }
            let list = Self::stored(cas, &used)?;
            if list.goes_back_to(&self.frozen, cas) {
                return Ok(Some(list));
            }
        }
        Ok(None)
    }

    /// Whether every step from `frozen` to this list is one that [`Self::with_next_report`] makes.
    fn goes_back_to(&self, frozen: &FrozenRoster, cas: &MirrorCas) -> bool {
        let mut later = self.frozen.clone();
        while later.raw_digest != frozen.raw_digest {
            let Some(revision) = &later.roster.revision else {
                return false;
            };
            let before = if revision.predecessor_sha256 == frozen.raw_digest {
                frozen.clone()
            } else if let Ok(before) = Self::stored(cas, &revision.predecessor_sha256) {
                before.frozen
            } else {
                return false;
            };
            if !moves_only_the_report(&before, &later, cas) {
                return false;
            }
            later = before;
        }
        true
    }

    /// The revision that takes the next report, if the page that `receipt` admitted links to one.
    pub fn with_next_report(
        &self,
        receipt: &MirrorReceipt,
        cas: &MirrorCas,
        now_utc: i64,
    ) -> Result<Option<Self>, MirrorError> {
        let page = receipt.admitted_snapshot().ok_or_else(|| {
            not_followed("this run did not get the page that links to the reports")
        })?;
        let bytes = cas.read_verified(&page.cas_uri, &Digest(page.content_sha256))?;
        let mut roster = self.frozen.roster.clone();
        let entry = roster
            .sources
            .iter_mut()
            .find(|entry| entry.source_id == REPORT)
            .ok_or_else(|| not_followed(format!("the list has no source '{REPORT}'")))?;
        let text = String::from_utf8_lossy(&bytes);
        let Some(url) = next_report(&entry.canonical_url, &text)? else {
            return Ok(None);
        };
        entry.canonical_url.clone_from(&url);
        roster.frozen_at_utc = utc_text(now_utc);
        roster.revision = Some(RosterRevision {
            predecessor_sha256: self.frozen.raw_digest,
            reason: "USGS has published its next quarterly report, and a run of the mirror followed the link.".into(),
            plan_urls: Vec::new(),
            new_urls: vec![NewUrl {
                url,
                index_url: page.retrieved_url.clone(),
                index_receipt: receipt.receipt_digest()?,
            }],
        });
        let next = Self::read(roster.to_toml_string()?.into_bytes())?;
        next.frozen.check_revises(&self.frozen)?;
        next.frozen.check_new_urls(cas)?;
        Ok(Some(next))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const AT: &str = "https://files.example.org/media/mis-2026q3-conag.pdf";

    fn link(name: &str) -> String {
        format!(r#"<a href="https://files.example.org/media/{name}">Report</a>"#)
    }

    #[test]
    fn the_first_newer_report_is_followed() {
        let old = [link("mis-2026q2-conagg.pdf"), link("mis-2026q3-conag.pdf")].concat();
        let next = |more: &[&str]| {
            let links: String = more.iter().map(|name| link(name)).collect();
            next_report(AT, &format!("{old}{links}"))
        };
        let address = |name: &str| Some(format!("https://files.example.org/media/{name}"));
        let cases: [(&[&str], Option<&str>); 7] = [
            (&[], None),
            (&["mis-2026q4-conag.pdf"], Some("mis-2026q4-conag.pdf")),
            (
                &["mis-2026q4-conagg.pdf", "mis-2026q4-conagg.xlsx"],
                Some("mis-2026q4-conagg.pdf"),
            ),
            // Each report is the first print of its own quarter, so none is skipped.
            (
                &["mis-2027q1-conag.pdf", "mis-2026q4-conag.pdf"],
                Some("mis-2026q4-conag.pdf"),
            ),
            (&["mis-2027q1-conag.pdf"], Some("mis-2027q1-conag.pdf")),
            (
                &["mis-2026q4-conag.pdf", "mis-2026q4-conag.pdf"],
                Some("mis-2026q4-conag.pdf"),
            ),
            // Reports on other minerals and other files.
            (
                &[
                    "mis-2026q5-conag.pdf",
                    "mis-202612-cement.pdf",
                    "mcs-2027.pdf",
                ],
                None,
            ),
        ];
        for (more, expected) in cases {
            assert_eq!(next(more).unwrap(), expected.and_then(address), "{more:?}");
        }
    }

    #[test]
    fn a_page_that_needs_a_person_is_an_error() {
        let both = [link("mis-2026q4-conag.pdf"), link("mis-2026q4-conagg.pdf")].concat();
        let error = next_report(AT, &both).expect_err("two addresses");
        assert!(error.message.contains("two addresses"), "{error}");
        for page in [
            link("mis-2026q4-conag.xlsx"),
            link("MIS-2026Q4-conag-revised.pdf"),
            r#"<a href="/media/mis-2026q4-conag.pdf">"#.to_owned(),
            "mis-2026q4-conag.pdf".to_owned(),
        ] {
            let error = next_report(AT, &page).expect_err(&page);
            assert!(
                error.message.contains("names mis-2026q4 without a link"),
                "{page}: {error}"
            );
        }
        assert!(next_report("https://files.example.org/other.pdf", "").is_err());
        let winter = "https://files.example.org/media/mis-2026q4-conag.pdf";
        let error = next_report(winter, "see mis-2027q1").expect_err("the next year");
        assert!(error.message.contains("names mis-2027q1"), "{error}");
    }

    #[test]
    fn the_time_of_a_revision_is_a_calendar_time() {
        for (seconds, text) in [
            (0, "1970-01-01T00:00:00Z"),
            (951_782_399, "2000-02-28T23:59:59Z"),
            (951_782_400, "2000-02-29T00:00:00Z"),
            (1_798_761_599, "2026-12-31T23:59:59Z"),
            (1_798_761_600, "2027-01-01T00:00:00Z"),
            (1_803_945_607, "2027-03-02T00:00:07Z"),
        ] {
            assert_eq!(utc_text(seconds), text);
        }
    }
}
