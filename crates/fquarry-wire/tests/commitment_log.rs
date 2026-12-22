//! BD-048.01: commitment entries, daily manifests, their public log and time evidence.
//!
//! The hexadecimal known answers were computed with Python's `hashlib` and `json` from the documented
//! layout, not with this crate.

use fquarry_wire::WireErrorKind;
use fquarry_wire::canonical::{DecodeBudget, from_strict_json};
use fquarry_wire::commitment_log::{
    COMMITMENT_MANIFEST_SCHEMA, CommitmentKind, CommitmentLog, CommitmentManifest, LogRecord,
    MAX_MANIFEST_ENTRIES, TIME_EVIDENCE_SCHEMA, TimeEvidence, commitment_entry,
};
use fquarry_wire::hex::{HexBytes, decode_hex, encode_hex};
use fquarry_wire::time_anchor::{
    ANCHOR_POLICY, AnchorPolicy, AnchorStep, BlockHeader, CompactBits, TIME_ANCHOR_SCHEMA,
    TimeAnchorProof,
};
use proptest::prelude::*;
use sha2::{Digest, Sha256};

const EASY_POLICY: AnchorPolicy = AnchorPolicy {
    easiest_target: CompactBits(0x207f_ffff),
    ..ANCHOR_POLICY
};
const COMMITMENT: HexBytes<32> = HexBytes([3; 32]);

fn known(text: &str) -> HexBytes<32> {
    HexBytes::parse(text).unwrap()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// Stands in for a signature: this crate carries signatures and leaves checking them to its callers.
fn seal(message: &[u8]) -> HexBytes<64> {
    let mut out = [0u8; 64];
    out[..32].copy_from_slice(&sha256(message));
    HexBytes(out)
}

fn seal_holds(message: &[u8], signature: &HexBytes<64>) -> bool {
    *signature == seal(message)
}

/// A log of `days` manifests, each with one entry, and a proof line for every second one.
fn sample_log(days: usize) -> String {
    let mut log = CommitmentLog::default();
    let mut text = String::new();
    for day in 0..days {
        let entry = HexBytes(sha256(&day.to_be_bytes()));
        let manifest = CommitmentManifest::after(log.manifests().last(), vec![entry]).unwrap();
        let sequence = manifest.sequence;
        let signature = seal(&manifest.signing_preimage().unwrap());
        text += &log
            .append(LogRecord::Manifest {
                manifest,
                signature,
            })
            .unwrap();
        if day % 2 == 0 {
            text += &log
                .append(LogRecord::Proof {
                    sequence,
                    proof_digest: entry,
                })
                .unwrap();
        }
    }
    text
}

fn refusal(text: &str) -> WireErrorKind {
    CommitmentLog::read(text, seal_holds).unwrap_err().kind
}

#[test]
fn hex_is_lowercase_pairs_only() {
    assert_eq!(decode_hex("00ff1a").unwrap(), [0x00, 0xff, 0x1a]);
    assert_eq!(encode_hex(&[0x00, 0xff, 0x1a]), "00ff1a");
    for bad in ["0", "0G", "FF", " 0", "+1", "é"] {
        assert!(decode_hex(bad).is_err(), "{bad}");
    }
    assert!(HexBytes::<2>::parse("00").is_err());
    assert!(HexBytes::<2>::parse("000000").is_err());
}

#[test]
fn entries_manifests_and_preimage_match_the_second_implementation() {
    let first = commitment_entry(CommitmentKind::Forecast, &HexBytes([1; 32]), &COMMITMENT);
    let second = commitment_entry(CommitmentKind::Forecast, &HexBytes([2; 32]), &COMMITMENT);
    assert_ne!(first, second, "other random bits give another entry");
    let other = commitment_entry(
        CommitmentKind::PolicyFreeze,
        &HexBytes([1; 32]),
        &COMMITMENT,
    );
    assert_eq!(
        other,
        known("46178d2da0fe11dcb87e41b10920ea400f5c6ac87c04d7566386e7fadae64a11")
    );

    let day_one = CommitmentManifest::after(None, vec![second, first, second]).unwrap();
    assert_eq!(
        day_one.entries,
        [
            known("0e55fdc66a1e6a644b998d688f6b8c0f931ec9a49d098fddba15dec73103bea1"),
            known("344d036b47c7d8775bfd2c149b2c9999d4ee0db7cf7e670873dad54dd7b27764"),
        ]
    );
    assert_eq!(
        day_one.subject().unwrap(),
        known("7a14951e967c5f5b16265e3d0edf26a527138658b20185ac6752829f92be11f4")
    );
    let day_two = CommitmentManifest::after(Some(&day_one), Vec::new()).unwrap();
    assert_eq!(
        day_two.subject().unwrap(),
        known("13fe9a69833417acfd2fe35d21e9e2c35ac1cf8cd8b6132de00cdda8416dd056")
    );
    assert_eq!(
        HexBytes(sha256(&day_two.signing_preimage().unwrap())),
        known("d1ea6889b0d6257ff191bc150dc9edf81123ea0c4ba0bfe75e829261230be624")
    );
}

#[test]
fn guessing_a_forecast_needs_the_salt() {
    // An attacker who knows all ten possible forecasts cannot find the one behind an entry, because the
    // salt is unknown. With the salt, the same search finds it at once.
    let forecasts: Vec<HexBytes<32>> = (0u8..10).map(|n| HexBytes(sha256(&[n]))).collect();
    let salt = HexBytes(sha256(b"only the author holds this"));
    let public = commitment_entry(CommitmentKind::Forecast, &salt, &forecasts[7]);
    let search = |salt: HexBytes<32>| {
        forecasts
            .iter()
            .position(|f| commitment_entry(CommitmentKind::Forecast, &salt, f) == public)
    };
    assert_eq!(search(HexBytes([0; 32])), None);
    assert_eq!(search(salt), Some(7));
}

#[test]
fn every_manifest_rule_refuses() {
    let good = CommitmentManifest::after(None, vec![HexBytes([1; 32]), HexBytes([2; 32])]).unwrap();
    assert!(good.check().is_ok());
    type Change = fn(&mut CommitmentManifest);
    let changes: [(&str, Change); 7] = [
        ("schema", |m| m.schema.push('x')),
        ("sequence zero", |m| m.sequence = 0),
        ("later without previous", |m| m.sequence = 2),
        ("first with previous", |m| {
            m.previous = Some(HexBytes([0; 32]));
        }),
        ("count", |m| m.entry_count = 3),
        ("order", |m| m.entries.reverse()),
        ("repeat", |m| m.entries[1] = m.entries[0]),
    ];
    for (name, change) in changes {
        let mut bad = good.clone();
        change(&mut bad);
        assert_eq!(
            bad.check().unwrap_err().kind,
            WireErrorKind::ManifestInvalid,
            "{name}"
        );
    }
    let entries = (0..=MAX_MANIFEST_ENTRIES)
        .map(|i| HexBytes(sha256(&i.to_be_bytes())))
        .collect();
    assert_eq!(
        CommitmentManifest::after(None, entries).unwrap_err().kind,
        WireErrorKind::ManifestInvalid
    );
}

#[test]
fn log_reports_a_duplicate_and_a_missing_sequence_number() {
    // Each second manifest is well formed and rightly linked line by line; only its number is wrong.
    for (sequence, name) in [(1, "duplicate"), (3, "gap")] {
        let mut log = CommitmentLog::default();
        let first = CommitmentManifest::after(None, Vec::new()).unwrap();
        let signature = seal(&first.signing_preimage().unwrap());
        log.append(LogRecord::Manifest {
            manifest: first.clone(),
            signature,
        })
        .unwrap();
        let wrong = CommitmentManifest {
            schema: COMMITMENT_MANIFEST_SCHEMA.to_string(),
            sequence,
            previous: (sequence > 1).then(|| first.subject().unwrap()),
            entry_count: 0,
            entries: Vec::new(),
        };
        let signature = seal(&wrong.signing_preimage().unwrap());
        let refused = log
            .append(LogRecord::Manifest {
                manifest: wrong,
                signature,
            })
            .unwrap_err();
        assert_eq!(refused.kind, WireErrorKind::LogSequence, "{name}");
        assert!(refused.message.contains("expects manifest 2"), "{name}");
    }
}

#[test]
fn log_refuses_a_fork_a_bad_signature_and_misplaced_proofs() {
    let text = sample_log(3);
    let log = CommitmentLog::read(&text, seal_holds).unwrap();
    assert_eq!(log.manifests().count(), 3);
    assert!(log.proof_digest(1).is_some() && log.proof_digest(2).is_none());
    let last_line = text.lines().last().unwrap();
    assert_eq!(log.head(), Some(HexBytes(sha256(last_line.as_bytes()))));

    assert_eq!(
        CommitmentLog::read(&text, |_, _| false).unwrap_err().kind,
        WireErrorKind::LogChainBroken
    );

    let mut fork = log.clone();
    let mut manifest = CommitmentManifest::after(fork.manifests().last(), Vec::new()).unwrap();
    manifest.previous = Some(HexBytes([5; 32]));
    let signature = seal(&manifest.signing_preimage().unwrap());
    let refused = fork.append(LogRecord::Manifest {
        manifest,
        signature,
    });
    assert_eq!(refused.unwrap_err().kind, WireErrorKind::LogChainBroken);

    for sequence in [0, 1, 4] {
        let refused = log.clone().append(LogRecord::Proof {
            sequence,
            proof_digest: HexBytes([1; 32]),
        });
        assert_eq!(
            refused.unwrap_err().kind,
            WireErrorKind::LogChainBroken,
            "{sequence}"
        );
    }
    assert_eq!(
        refusal(text.trim_end()),
        WireErrorKind::LogChainBroken,
        "a cut-off last line"
    );
}

/// Evidence for `COMMITMENT` whose proof is a chain mined at the easiest target.
fn sample_evidence() -> TimeEvidence {
    let salt = HexBytes([4; 32]);
    let entry = commitment_entry(CommitmentKind::Forecast, &salt, &COMMITMENT);
    let manifest = CommitmentManifest::after(None, vec![entry, HexBytes([0xee; 32])]).unwrap();
    let subject = manifest.subject().unwrap();
    let mut previous = [0u8; 32];
    let mut headers = Vec::new();
    for index in 0u32..13 {
        let mut raw = [0u8; 80];
        raw[4..36].copy_from_slice(&previous);
        raw[36..68].copy_from_slice(&sha256(&subject.0));
        raw[68..72].copy_from_slice(&(1_800_000_000 + index).to_le_bytes());
        raw[72..76].copy_from_slice(&0x207f_ffffu32.to_le_bytes());
        previous = (0u32..)
            .find_map(|nonce| {
                raw[76..80].copy_from_slice(&nonce.to_le_bytes());
                let hash = sha256(&sha256(&raw));
                (hash[31] < 0x7f).then_some(hash)
            })
            .unwrap();
        headers.push(BlockHeader(HexBytes(raw)));
    }
    TimeEvidence {
        schema: TIME_EVIDENCE_SCHEMA.to_string(),
        manifest_signature: seal(&manifest.signing_preimage().unwrap()),
        manifest,
        salt,
        proof: TimeAnchorProof {
            schema: TIME_ANCHOR_SCHEMA.to_string(),
            subject,
            steps: vec![AnchorStep::Sha256],
            headers,
        },
    }
}

#[test]
fn evidence_binds_kind_commitment_manifest_and_proof() {
    let evidence = sample_evidence();
    let bytes = evidence.to_bytes().unwrap();
    assert_eq!(TimeEvidence::decode(&bytes).unwrap(), evidence);
    let verdict = evidence
        .verify(CommitmentKind::Forecast, &COMMITMENT, &EASY_POLICY)
        .unwrap();
    assert_eq!(verdict.upper_time_bound.0, 1_800_000_006_000_000_000);

    let kind = |evidence: &TimeEvidence, kind, commitment: &HexBytes<32>, policy: &AnchorPolicy| {
        evidence.verify(kind, commitment, policy).unwrap_err().kind
    };
    assert_eq!(
        kind(
            &evidence,
            CommitmentKind::PolicyFreeze,
            &COMMITMENT,
            &EASY_POLICY
        ),
        WireErrorKind::EntryNotInManifest
    );
    assert_eq!(
        kind(
            &evidence,
            CommitmentKind::Forecast,
            &HexBytes([8; 32]),
            &EASY_POLICY
        ),
        WireErrorKind::EntryNotInManifest
    );
    assert_eq!(
        kind(
            &evidence,
            CommitmentKind::Forecast,
            &COMMITMENT,
            &ANCHOR_POLICY
        ),
        WireErrorKind::AnchorTargetTooEasy
    );

    let forecast = |change: fn(&mut TimeEvidence)| {
        let mut changed = evidence.clone();
        change(&mut changed);
        kind(
            &changed,
            CommitmentKind::Forecast,
            &COMMITMENT,
            &EASY_POLICY,
        )
    };
    assert_eq!(
        forecast(|e| e.salt.0[0] ^= 1),
        WireErrorKind::EntryNotInManifest
    );
    // A second manifest that also holds the entry is still not the one that was time-stamped.
    assert_eq!(
        forecast(|e| {
            let own = e.manifest.entries.iter().find(|x| x.0 != [0xee; 32]);
            e.manifest = CommitmentManifest::after(None, vec![*own.unwrap()]).unwrap();
        }),
        WireErrorKind::AnchorSubjectMismatch
    );
    assert_eq!(
        forecast(|e| e.manifest.entry_count = 9),
        WireErrorKind::ManifestInvalid
    );
    assert_eq!(
        forecast(|e| e.schema.clear()),
        WireErrorKind::UnsupportedSchemaVersion
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// The order in which entries arrive leaves no trace, and every entry can be found again.
    #[test]
    fn manifests_of_any_size_are_canonical(
        seeds in prop::collection::vec(any::<u64>(), 0..=500),
        rotate in any::<prop::sample::Index>(),
    ) {
        let entries: Vec<HexBytes<32>> =
            seeds.iter().map(|s| HexBytes(sha256(&s.to_be_bytes()))).collect();
        let manifest = CommitmentManifest::after(None, entries.clone()).unwrap();
        let mut shuffled = entries.clone();
        if !shuffled.is_empty() {
            let middle = rotate.index(shuffled.len());
            shuffled.rotate_left(middle);
        }
        prop_assert_eq!(&manifest, &CommitmentManifest::after(None, shuffled).unwrap());
        prop_assert!(manifest.check().is_ok());
        for entry in &entries {
            prop_assert!(manifest.entries.binary_search(entry).is_ok());
        }
        let bytes = manifest.to_bytes().unwrap();
        let budget = DecodeBudget::new(1 << 20, 1 << 20, 4, 16);
        let (decoded, _): (CommitmentManifest, _) = from_strict_json(&bytes, budget).unwrap();
        prop_assert_eq!(decoded.to_bytes().unwrap(), bytes);
    }

    /// Any log of 1 to 60 manifests reads back, and one changed, dropped, repeated or swapped line
    /// before the last one is refused.
    #[test]
    fn a_damaged_log_is_refused(days in 1usize..=60, at in any::<prop::sample::Index>(), how in 0u8..4) {
        let text = sample_log(days);
        let log = CommitmentLog::read(&text, seal_holds).unwrap();
        prop_assert_eq!(log.manifests().count(), days);

        // `sample_log` always ends its first day with a proof line, so there are at least two lines.
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        let index = at.index(lines.len() - 1);
        match how {
            0 => {
                let digit = lines[index].rfind(|c: char| c.is_ascii_digit()).unwrap();
                let old = lines[index].as_bytes()[digit];
                let new = if old == b'1' { "2" } else { "1" };
                lines[index].replace_range(digit..=digit, new);
            }
            1 => {
                lines.remove(index);
            }
            2 => {
                let again = lines[index].clone();
                lines.insert(index, again);
            }
            _ => lines.swap(index, index + 1),
        }
        let damaged = lines.join("\n") + "\n";
        prop_assert!(CommitmentLog::read(&damaged, seal_holds).is_err());
    }
}
