#![forbid(unsafe_code)]
//! Property tests for `fquarry-oracles` (`BD-021.15` / `fq-qe9`, AC property `(c)`).

use fquarry_oracles::int_num_001::{
    CanonicalF64OracleValue, PINNED_FSCI_VERSION, canonical_f64_output_digest, f64_bits_hex,
    f64_to_plain_decimal, round_plain_decimal_half_even,
};
use proptest::prelude::*;

proptest! {
    /// AC property (c): the canonical output digest is invariant under re-serialization of the
    /// same `f64` value and strictly changes under ANY one-ULP change.
    #[test]
    fn prop_c_canonical_output_digest_invariant_and_one_ulp_sensitive(
        bits in any::<u64>(),
    ) {
        let val = f64::from_bits(bits);
        prop_assume!(val.is_finite());

        // Compute a genuine one-ULP neighbor (staying finite).
        let neighbor_bits = if bits & 1 == 0 { bits + 1 } else { bits - 1 };
        let neighbor = f64::from_bits(neighbor_bits);
        prop_assume!(neighbor.is_finite());
        prop_assume!(val.to_bits() != neighbor.to_bits());

        let rec_a = CanonicalF64OracleValue {
            case_id: "INT-PROP-C".to_string(),
            step_id: "int-prop-c".to_string(),
            part: "H".to_string(),
            oracle_crate: "fsci-stats".to_string(),
            oracle_version: PINNED_FSCI_VERSION.to_string(),
            value_decimal: f64_to_plain_decimal(val).unwrap(),
            value_f64_bits_hex: f64_bits_hex(val),
            extra_f64_bits_hex: None,
        };
        let (jcs_1, dig_1) = canonical_f64_output_digest(&rec_a).unwrap();

        // Re-deserialize and re-serialize: canonical JCS bytes and BLAKE3 digest must be identical.
        let roundtripped: CanonicalF64OracleValue =
            serde_json::from_slice(&jcs_1).expect("deserialize JCS");
        let (jcs_2, dig_2) = canonical_f64_output_digest(&roundtripped).unwrap();
        prop_assert_eq!(jcs_1, jcs_2);
        prop_assert_eq!(dig_1.clone(), dig_2);

        // One-ULP perturbation must strictly change the canonical BLAKE3 digest.
        let rec_b = CanonicalF64OracleValue {
            value_decimal: f64_to_plain_decimal(neighbor).unwrap(),
            value_f64_bits_hex: f64_bits_hex(neighbor),
            ..rec_a
        };
        let (_, dig_b) = canonical_f64_output_digest(&rec_b).unwrap();
        prop_assert_ne!(dig_1, dig_b);
    }

    /// Plain decimal formatter never emits scientific notation and preserves finite values cleanly
    /// for direct ingestion into `fquarry-verify::known_answers::int_num::ExactRat::parse`.
    #[test]
    fn prop_plain_decimal_roundtrips_without_scientific_notation(
        scaled in -1_000_000_000_000i64..=1_000_000_000_000i64,
        denom_exp in 0u32..=9u32,
        places in 0usize..=8usize,
    ) {
        let val = (scaled as f64) / 10f64.powi(denom_exp as i32);
        let plain = f64_to_plain_decimal(val).unwrap();
        prop_assert!(!plain.contains('e'));
        prop_assert!(!plain.contains('E'));
        let parsed: f64 = plain.parse().expect("plain decimal parses as f64");
        if val == 0.0 {
            prop_assert_eq!(parsed, 0.0);
        } else {
            prop_assert_eq!(parsed.to_bits(), val.to_bits());
        }
        let rounded = round_plain_decimal_half_even(&plain, places).unwrap();
        if places == 0 {
            prop_assert!(!rounded.contains('.'));
        } else {
            let (_, frac) = rounded.split_once('.').expect("fractional digits");
            prop_assert_eq!(frac.len(), places);
        }
    }
}
