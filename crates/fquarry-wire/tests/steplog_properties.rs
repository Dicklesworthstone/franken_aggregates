//! BD-017 property tests for `fquarry-wire::steplog` (plan §40.3, §47).
//!
//! Covers every AC 4 property:
//! 1. Any valid log of `n` records (`n in 1..=64`, random roster & field values) is accepted.
//! 2. Delete record `i` -> defect reported at or before `i` (`Gap` or `Truncated`).
//! 3. Swap records `i` and `j` -> defect reported at or before `min(i, j)` (`Reorder`).
//! 4. Duplicate record `i` -> defect reported at or before `i + 1` (`Duplicate`).
//! 5. Change a semantic byte of record `i` -> defect reported at or before `i + 1` (`BrokenLink` or earlier).
//! 6. Truncate after record `i` -> defect reported at `i + 1` (`Truncated`).
//! 7. Insert a record from another run at position `k` -> defect detected at or before first affected `seq`.
//! 8. Re-serializing a record with permuted keys or alternate `\uXXXX` escapes yields the exact
//!    same `prev` digest of the next record and passes `check_log`.

use std::collections::BTreeMap;

use fquarry_wire::WorldRef;
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::envelope::ExitCode;
use fquarry_wire::exact::ExactU128;
use fquarry_wire::steplog::{
    LogDefectKind, StepLogWriter, StepRecordInput, StepRoster, blake3_digest, check_log,
};
use proptest::prelude::*;
use serde_json::Value;

fn budget() -> DecodeBudget {
    DecodeBudget::standard()
}

fn arb_world() -> impl Strategy<Value = WorldRef> {
    prop::sample::select(vec![
        WorldRef::Sim,
        WorldRef::Replay,
        WorldRef::Shadow,
        WorldRef::Reality,
    ])
}

fn arb_exit_code() -> impl Strategy<Value = ExitCode> {
    prop::sample::select(ExitCode::ALL.to_vec())
}

#[derive(Clone, Debug)]
struct GeneratedStepSpec {
    world: WorldRef,
    exit_code: ExitCode,
    duration_ms: u128,
    note: String,
}

fn arb_step_spec() -> impl Strategy<Value = GeneratedStepSpec> {
    (
        arb_world(),
        arb_exit_code(),
        0u128..=1_000_000u128,
        "[a-zA-Z0-9_-]{3,16}",
    )
        .prop_map(|(world, exit_code, duration_ms, note)| GeneratedStepSpec {
            world,
            exit_code,
            duration_ms,
            note,
        })
}

fn build_valid_log(
    run_id: &str,
    step_prefix: &str,
    specs: &[GeneratedStepSpec],
) -> (StepRoster, Vec<String>) {
    let names: Vec<String> = (0..specs.len())
        .map(|idx| format!("{step_prefix}-{idx}"))
        .collect();
    let roster = StepRoster::from_step_names(format!("roster-{run_id}"), names.clone())
        .expect("valid generated roster");

    let mut writer =
        StepLogWriter::new(Vec::<u8>::new(), run_id, roster.clone(), budget()).unwrap();
    for (idx, spec) in specs.iter().enumerate() {
        let cmd = format!("fquarry prop-step {} --n {idx}", names[idx]);
        let argv_digest = blake3_digest(cmd.as_bytes());
        let mut outputs = BTreeMap::new();
        outputs.insert(
            "stdout".to_string(),
            blake3_digest(format!("out-{run_id}-{idx}").as_bytes()),
        );
        let mut detail = BTreeMap::new();
        detail.insert("note".to_string(), Value::String(spec.note.clone()));
        let refusal_code = if spec.exit_code == ExitCode::Ok {
            None
        } else {
            Some("FQUARRY-REF-491".to_string())
        };
        writer
            .write_step(StepRecordInput {
                step: names[idx].clone(),
                world: spec.world,
                command: cmd,
                argv_digest,
                exit_code: spec.exit_code,
                refusal_code,
                duration_ms: ExactU128(spec.duration_ms),
                output_digests: outputs,
                detail,
            })
            .expect("write generated step");
    }

    let raw = String::from_utf8(writer.into_inner()).unwrap();
    let lines = raw
        .trim_end_matches('\n')
        .split('\n')
        .map(ToString::to_string)
        .collect();
    (roster, lines)
}

/// Re-serialize a top-level JSON object with reversed key order and `\uXXXX` escape on the
/// first character of each key (preserving semantic equality under RFC 8785 JCS).
fn permute_and_escape_record(line: &str) -> String {
    let val: Value = serde_json::from_str(line).expect("valid JSON line");
    let obj = val.as_object().expect("JSON object");
    let mut pairs: Vec<(&String, &Value)> = obj.iter().collect();
    pairs.reverse();
    let rendered = pairs
        .into_iter()
        .map(|(k, v)| {
            let mut enc_k = String::new();
            for (idx, ch) in k.chars().enumerate() {
                if idx == 0 && ch.is_ascii() {
                    enc_k.push_str(&format!("\\u{:04x}", ch as u32));
                } else {
                    enc_k.push(ch);
                }
            }
            let enc_v = serde_json::to_string(v).unwrap();
            format!(" \"{enc_k}\" : {enc_v} ")
        })
        .collect::<Vec<_>>()
        .join(" , ");
    format!("{{ {rendered} }}")
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]

    #[test]
    fn prop_valid_logs_1_to_64_pass_and_permuted_escaped_records_preserve_prev(
        run_suffix in "[a-z0-9]{1,8}",
        specs in prop::collection::vec(arb_step_spec(), 1..=64),
    ) {
        let run_id = format!("prop-run-{run_suffix}");
        let (roster, lines) = build_valid_log(&run_id, "step", &specs);
        let summary = check_log(&lines, &roster, budget()).expect("valid log must pass");
        prop_assert_eq!(summary.record_count, ExactU128(specs.len() as u128));

        // Permuting keys & using alternate escapes on any record preserves the exact next `prev` digest.
        let mut reencoded = lines.clone();
        reencoded[0] = permute_and_escape_record(&reencoded[0]);
        if reencoded.len() > 1 {
            let mid = reencoded.len() / 2;
            reencoded[mid] = permute_and_escape_record(&reencoded[mid]);
        }
        let summary2 = check_log(&reencoded, &roster, budget())
            .expect("permuted/escaped log must remain valid with identical digests");
        prop_assert_eq!(summary2.record_digests, summary.record_digests);
        prop_assert_eq!(summary2.tail_digest, summary.tail_digest);
    }

    #[test]
    fn prop_delete_duplicate_truncate_and_alter_byte_always_detected_at_or_before_affected_seq(
        specs in prop::collection::vec(arb_step_spec(), 1..=64),
        idx_raw in 0usize..64usize,
    ) {
        let n = specs.len();
        let i = idx_raw % n;
        let (roster, lines) = build_valid_log("run-mut", "st", &specs);

        // 1. Delete record i -> defect at i (Gap if i < n-1, Truncated if i == n-1)
        let mut deleted = lines.clone();
        deleted.remove(i);
        let err_del = check_log(&deleted, &roster, budget()).expect_err("delete must fail");
        prop_assert!(err_del.first_failing_seq.0 <= i as u128);
        if i < n - 1 {
            prop_assert_eq!(err_del.kind, LogDefectKind::Gap);
        } else {
            prop_assert_eq!(err_del.kind, LogDefectKind::Truncated);
        }

        // 2. Duplicate record i -> Duplicate at i + 1
        let mut duplicated = lines.clone();
        let dup_line = duplicated[i].clone();
        duplicated.insert(i + 1, dup_line);
        let err_dup = check_log(&duplicated, &roster, budget()).expect_err("duplicate must fail");
        prop_assert_eq!(err_dup.kind, LogDefectKind::Duplicate);
        prop_assert!(err_dup.first_failing_seq.0 <= (i + 1) as u128);

        // Parts 3 and 4 need a record after the changed one.
        if n > 1 {
            // 3. Truncate after record k (k in 0..n-1) -> Truncated at k + 1
            let k = idx_raw % (n - 1);
            let truncated = lines[..=k].to_vec();
            let err_trunc = check_log(&truncated, &roster, budget()).expect_err("truncate must fail");
            prop_assert_eq!(err_trunc.kind, LogDefectKind::Truncated);
            prop_assert_eq!(err_trunc.first_failing_seq.0, (k + 1) as u128);

            // 4. Change a semantic byte in record k (k < n-1) -> BrokenLink at k + 1
            let mut altered = lines.clone();
            let needle = format!("\"note\":\"{}\"", specs[k].note);
            let flipped_first = if specs[k].note.starts_with('Z') { 'A' } else { 'Z' };
            let mutated_note = format!("{flipped_first}{}", &specs[k].note[1..]);
            let replacement = format!("\"note\":\"{mutated_note}\"");
            altered[k] = altered[k].replacen(&needle, &replacement, 1);
            prop_assert_ne!(&altered[k], &lines[k]);
            let err_alt = check_log(&altered, &roster, budget()).expect_err("altered byte must fail");
            prop_assert_eq!(err_alt.kind, LogDefectKind::BrokenLink);
            prop_assert!(err_alt.first_failing_seq.0 <= (k + 1) as u128);
        }

        // 5. Corrupt a header byte on the final record n-1 (`prev` first hex char) -> BrokenLink at n-1
        let mut altered_last = lines.clone();
        let mut last_val: Value = serde_json::from_str(&altered_last[n - 1]).unwrap();
        let orig_prev = last_val["prev"].as_str().unwrap().to_string();
        let flipped_hex = if orig_prev.starts_with('0') { '1' } else { '0' };
        let bad_prev = format!("{flipped_hex}{}", &orig_prev[1..]);
        last_val["prev"] = Value::String(bad_prev);
        altered_last[n - 1] = serde_json::to_string(&last_val).unwrap();
        let err_last = check_log(&altered_last, &roster, budget()).expect_err("corrupted tail prev must fail");
        prop_assert_eq!(err_last.kind, LogDefectKind::BrokenLink);
        prop_assert_eq!(err_last.first_failing_seq.0, (n - 1) as u128);
    }

    #[test]
    fn prop_swap_and_foreign_run_insert_always_detected_at_or_before_affected_seq(
        specs in prop::collection::vec(arb_step_spec(), 2..=64),
        a_raw in 0usize..64usize,
        b_raw in 0usize..64usize,
    ) {
        let n = specs.len();
        let mut i = a_raw % n;
        let mut j = b_raw % n;
        if i == j {
            j = (i + 1) % n;
        }
        if i > j {
            std::mem::swap(&mut i, &mut j);
        }

        let (roster, lines) = build_valid_log("run-alpha", "op", &specs);

        // 1. Swap records i and j -> Reorder at i
        let mut swapped = lines.clone();
        swapped.swap(i, j);
        let err_swap = check_log(&swapped, &roster, budget()).expect_err("swap must fail");
        prop_assert_eq!(err_swap.kind, LogDefectKind::Reorder);
        prop_assert!(err_swap.first_failing_seq.0 <= i as u128);

        // 2. Insert a record from another run at position k (using a foreign run with different roster/run_id)
        let (_foreign_roster, foreign_lines) = build_valid_log("run-beta", "other", &specs);
        let insert_pos = a_raw % (n + 1);
        let mut inserted_foreign_step = lines.clone();
        inserted_foreign_step.insert(insert_pos, foreign_lines[0].clone());
        let err_ins1 = check_log(&inserted_foreign_step, &roster, budget())
            .expect_err("foreign step insert must fail");
        prop_assert!(err_ins1.first_failing_seq.0 <= insert_pos as u128);

        // 3. Insert a record from another run sharing the SAME step names at position k >= 1
        let (_same_step_roster, same_step_foreign) = build_valid_log("run-gamma", "op", &specs);
        let pos_nonzero = 1 + (b_raw % n);
        let mut inserted_same_step = lines.clone();
        inserted_same_step.insert(pos_nonzero, same_step_foreign[0].clone());
        let err_ins2 = check_log(&inserted_same_step, &roster, budget())
            .expect_err("same-step foreign run insert must fail");
        prop_assert!(err_ins2.first_failing_seq.0 <= pos_nonzero as u128);

        // 4. Replace record i (i >= 1) with record i from another run sharing the same roster -> BrokenLink at i
        let mut replaced_foreign = lines.clone();
        replaced_foreign[j] = same_step_foreign[j].clone();
        let err_rep = check_log(&replaced_foreign, &roster, budget())
            .expect_err("foreign run record substitution must fail");
        prop_assert_eq!(err_rep.kind, LogDefectKind::BrokenLink);
        prop_assert_eq!(err_rep.first_failing_seq.0, j as u128);
    }
}

proptest! {
    /// Any byte of any record, changed to any other ASCII byte. No later record links to the last one, so a
    /// change there can leave a sound chain: it shows in the tail digest, which a reader compares with the
    /// recorded one (`xtask e2e-log check --expect-tail`).
    #[test]
    fn prop_any_changed_byte_is_a_defect_or_moves_the_tail_digest(
        specs in prop::collection::vec(arb_step_spec(), 1..=64),
        record in any::<prop::sample::Index>(),
        position in any::<prop::sample::Index>(),
        byte in 0u8..128,
    ) {
        let (roster, lines) = build_valid_log("run-byte", "st", &specs);
        let last = lines.len() - 1;
        let i = record.index(lines.len());
        let mut bytes = lines[i].clone().into_bytes();
        let position = position.index(bytes.len());
        prop_assume!(bytes[position] != byte);
        bytes[position] = byte;
        let mut changed = lines.clone();
        changed[i] = String::from_utf8(bytes).unwrap();
        match check_log(&changed, &roster, budget()) {
            Err(defect) => prop_assert!(defect.first_failing_seq.0 <= (i + 1).min(last) as u128),
            Ok(summary) => {
                prop_assert_eq!(i, last, "a changed record before the last one passed");
                let original = check_log(&lines, &roster, budget()).unwrap();
                prop_assert_ne!(summary.tail_digest, original.tail_digest);
            }
        }
    }
}
