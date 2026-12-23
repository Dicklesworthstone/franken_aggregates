//! BD-048.01: the outside time proof against a real Bitcoin capture and against mined test chains.
//!
//! `fixtures/time_anchor_981103.json` holds 13 public headers and one public Merkle branch. Its expected
//! values come from Python's `hashlib` and the official `opentimestamps` library, not from this crate.

use fquarry_wire::exact::PosixNanos;
use fquarry_wire::hex::HexBytes;
use fquarry_wire::time_anchor::{
    ANCHOR_POLICY, AnchorPolicy, AnchorStep, BlockHeader, CompactBits, TIME_ANCHOR_SCHEMA,
    TimeAnchorProof, verify_time_anchor,
};
use fquarry_wire::{WireError, WireErrorKind};
use proptest::prelude::*;
use serde_json::Value;
use sha2::{Digest, Sha256};

/// Bitcoin's regression-test target: half of all hashes meet it.
const EASY_BITS: u32 = 0x207f_ffff;
const EASY_POLICY: AnchorPolicy = AnchorPolicy {
    easiest_target: CompactBits(EASY_BITS),
    ..ANCHOR_POLICY
};

fn fixture() -> Value {
    serde_json::from_str(include_str!("fixtures/time_anchor_981103.json")).unwrap()
}

fn real_proof() -> TimeAnchorProof {
    serde_json::from_value(fixture()["proof"].clone()).unwrap()
}

fn sha256(bytes: &[u8]) -> [u8; 32] {
    Sha256::digest(bytes).into()
}

/// Mine one header per entry of `times` on top of `root`.
fn mine(root: [u8; 32], times: &[u32], bits: u32) -> Vec<BlockHeader> {
    let mut previous = [0u8; 32];
    let mut headers = Vec::new();
    for (index, time) in times.iter().enumerate() {
        let mut raw = [0u8; 80];
        raw[4..36].copy_from_slice(&previous);
        raw[36..68].copy_from_slice(if index == 0 { &root } else { &[7; 32] });
        raw[68..72].copy_from_slice(&time.to_le_bytes());
        raw[72..76].copy_from_slice(&bits.to_le_bytes());
        previous = (0u32..)
            .find_map(|nonce| {
                raw[76..80].copy_from_slice(&nonce.to_le_bytes());
                let hash = sha256(&sha256(&raw));
                (hash[31] < 0x7f).then_some(hash)
            })
            .unwrap();
        headers.push(BlockHeader(HexBytes(raw)));
    }
    headers
}

fn mined_proof(times: &[u32]) -> TimeAnchorProof {
    let subject = [9u8; 32];
    TimeAnchorProof {
        schema: TIME_ANCHOR_SCHEMA.to_string(),
        subject: HexBytes(subject),
        steps: vec![AnchorStep::Append(vec![1, 2, 3]), AnchorStep::Sha256],
        headers: mine(
            sha256(&[subject.as_slice(), &[1, 2, 3]].concat()),
            times,
            EASY_BITS,
        ),
    }
}

fn thirteen_times() -> Vec<u32> {
    (0..13).map(|i| 1_800_000_000 + 600 * i).collect()
}

fn refusal(proof: &TimeAnchorProof, policy: &AnchorPolicy) -> WireErrorKind {
    verify_time_anchor(proof, policy).unwrap_err().kind
}

#[test]
fn real_capture_matches_the_second_implementation() {
    let expected = fixture();
    let verdict = verify_time_anchor(&real_proof(), &ANCHOR_POLICY).unwrap();
    let text = |name: &str| expected[name].as_str().unwrap().to_string();
    assert_eq!(
        verdict.upper_time_bound.0.to_string(),
        text("expected_upper_time_bound_ns")
    );
    assert_eq!(
        verdict.anchor_block.to_string(),
        text("expected_anchor_block")
    );
    assert_eq!(
        verdict.later_block.to_string(),
        text("expected_later_block")
    );
    assert_eq!(
        format!("{:08x}", ANCHOR_POLICY.easiest_target.0),
        text("expected_easiest_target")
    );
}

#[test]
fn proof_bytes_round_trip_and_only_the_canonical_form_decodes() {
    let proof = real_proof();
    let bytes = proof.to_bytes().unwrap();
    assert_eq!(TimeAnchorProof::decode(&bytes).unwrap(), proof);
    assert_eq!(
        proof.digest().unwrap(),
        HexBytes(*blake3::hash(&bytes).as_bytes())
    );

    let spaced = serde_json::to_vec_pretty(&proof).unwrap();
    let refused: Result<_, WireError> = TimeAnchorProof::decode(&spaced);
    assert_eq!(refused.unwrap_err().kind, WireErrorKind::PreimageMismatch);
    let extra = String::from_utf8(bytes)
        .unwrap()
        .replacen('{', "{\"a\":1,", 1);
    assert!(TimeAnchorProof::decode(extra.as_bytes()).is_err());
}

#[test]
fn a_changed_step_or_subject_misses_the_merkle_root() {
    let mut proof = real_proof();
    proof.subject.0[0] ^= 1;
    assert_eq!(
        refusal(&proof, &ANCHOR_POLICY),
        WireErrorKind::AnchorRootMismatch
    );
    let mut proof = real_proof();
    proof.steps.pop();
    assert_eq!(
        refusal(&proof, &ANCHOR_POLICY),
        WireErrorKind::AnchorRootMismatch
    );
}

#[test]
fn a_header_from_another_chain_breaks_the_link() {
    let mut proof = mined_proof(&thirteen_times());
    let stranger = mine([3; 32], &[1_800_000_600], EASY_BITS);
    proof.headers[1] = stranger[0];
    assert_eq!(
        refusal(&proof, &EASY_POLICY),
        WireErrorKind::AnchorLinkBroken
    );
}

#[test]
fn a_header_that_misses_its_own_target_is_refused() {
    // The last header has no successor, so only its work can be wrong.
    let mut proof = real_proof();
    proof.headers[12].0.0[76] ^= 1;
    assert_eq!(
        refusal(&proof, &ANCHOR_POLICY),
        WireErrorKind::AnchorWorkMissing
    );
}

#[test]
fn a_cheap_chain_is_refused_by_the_live_policy() {
    let proof = mined_proof(&thirteen_times());
    assert!(verify_time_anchor(&proof, &EASY_POLICY).is_ok());
    assert_eq!(
        refusal(&proof, &ANCHOR_POLICY),
        WireErrorKind::AnchorTargetTooEasy
    );
}

#[test]
fn the_easiest_allowed_target_is_inclusive() {
    let bits = u32::from_str_radix(fixture()["anchor_bits"].as_str().unwrap(), 16).unwrap();
    let with_floor = |bits| AnchorPolicy {
        easiest_target: CompactBits(bits),
        ..ANCHOR_POLICY
    };
    assert!(verify_time_anchor(&real_proof(), &with_floor(bits)).is_ok());
    assert_eq!(
        refusal(&real_proof(), &with_floor(bits - 1)),
        WireErrorKind::AnchorTargetTooEasy
    );
}

#[test]
fn targets_without_a_value_are_refused_in_headers_and_admit_nothing_in_a_policy() {
    // Zero, negative, below three bytes and above 32 bytes.
    for bits in [0x1700_0000, 0x1780_0000, 0x0201_0000, 0x2100_ffff] {
        let mut proof = mined_proof(&thirteen_times());
        proof.headers[12].0.0[72..76].copy_from_slice(&u32::to_le_bytes(bits));
        assert_eq!(
            refusal(&proof, &EASY_POLICY),
            WireErrorKind::AnchorTargetTooEasy,
            "{bits:08x}"
        );
        let unreadable = AnchorPolicy {
            easiest_target: CompactBits(bits),
            ..ANCHOR_POLICY
        };
        assert_eq!(
            refusal(&real_proof(), &unreadable),
            WireErrorKind::AnchorTargetTooEasy,
            "{bits:08x}"
        );
    }
}

#[test]
fn header_count_is_exact_and_a_policy_cannot_ask_for_fewer_than_twelve() {
    let mut short = real_proof();
    short.headers.pop();
    let mut long = real_proof();
    long.headers.push(long.headers[12]);
    for proof in [short, long] {
        assert_eq!(
            refusal(&proof, &ANCHOR_POLICY),
            WireErrorKind::AnchorHeaderCount
        );
    }
    let mut eleven_later = real_proof();
    eleven_later.headers.pop();
    let weak = AnchorPolicy {
        later_headers: 11,
        ..ANCHOR_POLICY
    };
    assert_eq!(
        refusal(&eleven_later, &weak),
        WireErrorKind::AnchorHeaderCount
    );
}

#[test]
fn oversized_and_empty_proofs_are_refused_before_hashing() {
    // Each of these would otherwise be refused for its Merkle root, which is only known after hashing.
    let mut many = real_proof();
    many.steps = vec![AnchorStep::Sha256; 257];
    assert_eq!(
        refusal(&many, &ANCHOR_POLICY),
        WireErrorKind::AnchorTooManySteps
    );
    for length in [0, 4_097] {
        let mut step = real_proof();
        step.steps[0] = AnchorStep::Prepend(vec![0; length]);
        assert_eq!(
            refusal(&step, &ANCHOR_POLICY),
            WireErrorKind::AnchorStepLength
        );
    }
    let mut stepless = real_proof();
    stepless.steps.clear();
    let mut headless = real_proof();
    headless.headers.clear();
    for proof in [stepless, headless] {
        assert_eq!(refusal(&proof, &ANCHOR_POLICY), WireErrorKind::AnchorEmpty);
    }
}

#[test]
fn an_unknown_schema_is_refused() {
    let mut proof = real_proof();
    proof.schema = "fquarry.time_anchor.v2".to_string();
    assert_eq!(
        refusal(&proof, &ANCHOR_POLICY),
        WireErrorKind::UnsupportedSchemaVersion
    );
}

#[test]
fn the_bound_is_the_median_of_headers_one_to_eleven() {
    // Block times may run backwards. The sixth smallest of headers 1 to 11 is 1_800_000_050; the anchor
    // (header 0) and header 12 are far outside and must not count.
    let mut times = vec![1_700_000_000];
    times.extend([90, 10, 50, 100, 20, 80, 30, 110, 40, 60, 0].map(|s| 1_800_000_000 + s));
    times.push(1_900_000_000);
    let verdict = verify_time_anchor(&mined_proof(&times), &EASY_POLICY).unwrap();
    assert_eq!(
        verdict.upper_time_bound,
        PosixNanos(1_800_000_050_000_000_000)
    );
}

#[test]
fn five_early_clocks_do_not_move_the_bound_below_an_honest_one() {
    let mut times = thirteen_times();
    for time in &mut times[1..=5] {
        *time = 1_000_000_000;
    }
    let honest = times[6];
    let bound = verify_time_anchor(&mined_proof(&times), &EASY_POLICY)
        .unwrap()
        .upper_time_bound;
    assert_eq!(bound, PosixNanos(i128::from(honest) * 1_000_000_000));
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Every bit of the subject, of the step bytes and of every header is covered: no bit is free.
    #[test]
    fn any_single_changed_bit_is_refused(position in any::<prop::sample::Index>(), bit in 0u8..8) {
        let mut proof = real_proof();
        {
            let mut bytes: Vec<&mut u8> = proof.subject.0.iter_mut().collect();
            for step in &mut proof.steps {
                if let AnchorStep::Append(raw) | AnchorStep::Prepend(raw) = step {
                    bytes.extend(raw.iter_mut());
                }
            }
            for header in &mut proof.headers {
                bytes.extend(header.0.0.iter_mut());
            }
            let index = position.index(bytes.len());
            *bytes[index] ^= 1 << bit;
        }
        prop_assert!(verify_time_anchor(&proof, &ANCHOR_POLICY).is_err());
    }

    #[test]
    fn the_bound_matches_a_sorted_reference(offsets in prop::collection::vec(0u32..1_000_000, 13)) {
        let times: Vec<u32> = offsets.iter().map(|o| 1_800_000_000 + o).collect();
        let mut reference = times[1..12].to_vec();
        reference.sort_unstable();
        let verdict = verify_time_anchor(&mined_proof(&times), &EASY_POLICY).unwrap();
        prop_assert_eq!(verdict.upper_time_bound.0, i128::from(reference[5]) * 1_000_000_000);
    }

    #[test]
    fn arbitrary_bytes_never_panic_the_decoder(raw in prop::collection::vec(any::<u8>(), 0..512)) {
        let _ = TimeAnchorProof::decode(&raw);
    }
}
