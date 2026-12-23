//! Deterministic known-answer comparison, the BD-013 registered toy gate, and the
//! BD-021.01 `GATE-ACCT-01` M0 battery (`known_answers`, §25.8, §40.5, §41.2).
//!
//! Expected digests for the toy gate and `GATE-ACCT-01` are derived independently outside
//! producer code (ADR-VERIFY-04).

pub mod acct;
pub mod blast;
pub mod cap;
pub mod dep;
pub mod disp;
pub mod fa_pin;
pub mod geo_m0;
pub mod haul;
pub mod int_num;
pub mod logi;
pub mod logi_int;
pub mod matdb;
pub mod mkt;
pub mod plant;
pub mod qual;
pub mod tally;
pub mod twin;
pub mod wall;
pub use logi_int as logi02;

use std::collections::BTreeMap;

use fquarry_wire::WireDigest;

use crate::gates::bundle::{OutputDigest, PinnedInput};
use crate::gates::verdict::VerifyFailure;

/// Refuses a rerun whose bundle lacks one of the battery's pinned inputs or lists it with another digest. The bundle
/// may list more, such as the output of the battery's oracle.
pub(crate) fn require_pinned_inputs(
    inputs: &[PinnedInput],
    pinned: Vec<PinnedInput>,
) -> Result<(), VerifyFailure> {
    for pin in pinned {
        if !inputs
            .iter()
            .any(|input| input.name == pin.name && input.digest == pin.digest)
        {
            return Err(VerifyFailure::RerunOutputMismatch {
                detail: format!(
                    "the bundle does not pin `{}` with digest {}",
                    pin.name, pin.digest
                ),
                output_name: pin.name,
            });
        }
    }
    Ok(())
}

/// Canonical stage identifier for the BD-013 registered toy gate (`GATE-VERIFY-01` M0 qualification).
pub const TOY_GATE_ID: &str = "GATE-VERIFY-01";
/// Canonical toy-gate roster identifier.
pub const TOY_GATE_ROSTER_ID: &str = "gate-verify-01-toy-v1";
/// Canonical toy-gate build/evidence cut bound in the trust root.
pub const TOY_GATE_CUT: &str = "m0-toy-cut-001";
/// Canonical toy-gate registered entry point name.
pub const TOY_GATE_ENTRYPOINT: &str = "toy-gate-v1";
/// Ordered step names for the BD-013 registered 3-step toy gate.
pub const TOY_GATE_STEPS: [&str; 3] = [
    "toy_step_01_prepare_inputs",
    "toy_step_02_exact_balance",
    "toy_step_03_seal_summary",
];

/// Exact canonical bytes for the toy gate's pinned input fixture.
/// Independently verifiable via `b3sum` (see `tests/fixtures/README.md`).
pub const TOY_GATE_INPUT_BYTES: &[u8] =
    br#"{"cut":"m0-toy-cut-001","opening_dry_st":"100","shipped_dry_st":"60","synthetic":true}"#;

/// Exact canonical output payload bytes produced by the deterministic toy-gate rerun.
pub const TOY_STEP_01_OUTPUT_BYTES: &[u8] =
    br#"{"cut":"m0-toy-cut-001","input_count":"1","stage":"toy_step_01_prepare_inputs","synthetic":true}"#;
pub const TOY_STEP_02_OUTPUT_BYTES: &[u8] =
    br#"{"closing_dry_st":"40","cut":"m0-toy-cut-001","opening_dry_st":"100","shipped_dry_st":"60","stage":"toy_step_02_exact_balance","synthetic":true}"#;
pub const TOY_STEP_03_OUTPUT_BYTES: &[u8] =
    br#"{"closing_dry_st":"40","cut":"m0-toy-cut-001","stage":"toy_step_03_seal_summary","steps_verified":"3","synthetic":true}"#;

/// Read-only deterministic rerun of the registered BD-013 toy gate (`toy-gate-v1`).
///
/// Consumes only the bundle's `pinned_inputs` and the trust-root-validated typed `argv`
/// (zero filesystem writes, zero network, zero ambient environment, zero producer code).
/// Recomputes each output payload's BLAKE3-256 digest from scratch.
pub fn rerun_toy_gate_v1(
    inputs: &[PinnedInput],
    argv: &[String],
) -> Result<Vec<OutputDigest>, VerifyFailure> {
    // Parse validated typed arguments: `--mode deterministic --cut <cut>`.
    let mut mode: Option<&str> = None;
    let mut cut: Option<&str> = None;
    let mut i = 0usize;
    while i < argv.len() {
        match argv[i].as_str() {
            "--mode" => {
                mode = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            "--cut" => {
                cut = argv.get(i + 1).map(String::as_str);
                i += 2;
            }
            other => {
                return Err(VerifyFailure::DisallowedArgument {
                    arg: other.to_string(),
                });
            }
        }
    }
    if mode != Some("deterministic") {
        return Err(VerifyFailure::DisallowedArgument {
            arg: format!("--mode {}", mode.unwrap_or("<missing>")),
        });
    }
    let cut_val = cut.ok_or_else(|| VerifyFailure::DisallowedArgument {
        arg: "--cut <missing>".to_string(),
    })?;

    // Verify that the pinned input matches the expected canonical toy-gate input digest.
    let expected_input_digest = blake3_wire_digest(TOY_GATE_INPUT_BYTES);
    let has_matching_input = inputs
        .iter()
        .any(|inp| inp.name == "toy_fixture_input" && inp.digest == expected_input_digest);
    if !has_matching_input {
        return Err(VerifyFailure::RerunOutputMismatch {
            output_name: "toy_fixture_input".to_string(),
            detail: "bundle pinned inputs do not contain the expected toy_fixture_input digest"
                .to_string(),
        });
    }

    // Recompute exact canonical step outputs from the declared cut and pinned input values.
    let step1 = format!(
        r#"{{"cut":"{cut_val}","input_count":"1","stage":"toy_step_01_prepare_inputs","synthetic":true}}"#
    );
    let step2 = format!(
        r#"{{"closing_dry_st":"40","cut":"{cut_val}","opening_dry_st":"100","shipped_dry_st":"60","stage":"toy_step_02_exact_balance","synthetic":true}}"#
    );
    let step3 = format!(
        r#"{{"closing_dry_st":"40","cut":"{cut_val}","stage":"toy_step_03_seal_summary","steps_verified":"3","synthetic":true}}"#
    );

    Ok(vec![
        OutputDigest {
            name: "toy_step_01_prepare_inputs".to_string(),
            digest: blake3_wire_digest(step1.as_bytes()),
        },
        OutputDigest {
            name: "toy_step_02_exact_balance".to_string(),
            digest: blake3_wire_digest(step2.as_bytes()),
        },
        OutputDigest {
            name: "toy_step_03_seal_summary".to_string(),
            digest: blake3_wire_digest(step3.as_bytes()),
        },
    ])
}

/// Compare rerun outputs against both the trust root's independently derived expected digests
/// and the bundle's claimed output digests, refusing any duplicate or empty output names.
pub fn compare_known_answer_outputs(
    trust_expected: &[OutputDigest],
    bundle_claimed: &[OutputDigest],
    rerun_actual: &[OutputDigest],
) -> Result<(), VerifyFailure> {
    let expected_map = index_unique_outputs(trust_expected, "trust_root.expected_outputs")?;
    let claimed_map = index_unique_outputs(bundle_claimed, "bundle.outputs")?;
    let actual_map = index_unique_outputs(rerun_actual, "rerun_outputs")?;

    if claimed_map.len() != expected_map.len() || actual_map.len() != expected_map.len() {
        return Err(VerifyFailure::RerunOutputMismatch {
            output_name: "<output_set>".to_string(),
            detail: format!(
                "output count mismatch: expected {}, bundle claimed {}, rerun produced {}",
                expected_map.len(),
                claimed_map.len(),
                actual_map.len()
            ),
        });
    }

    for (name, expected_digest) in &expected_map {
        let Some(actual_digest) = actual_map.get(name) else {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: (*name).to_string(),
                detail: "missing output in independent rerun".to_string(),
            });
        };
        if actual_digest != expected_digest {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: (*name).to_string(),
                detail: format!(
                    "rerun digest {} differs from trust root expected digest {}",
                    actual_digest, expected_digest
                ),
            });
        }
        let Some(claimed_digest) = claimed_map.get(name) else {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: (*name).to_string(),
                detail: "missing output in submitted bundle".to_string(),
            });
        };
        if claimed_digest != actual_digest {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: (*name).to_string(),
                detail: format!(
                    "bundle claimed digest {} differs from independent rerun digest {}",
                    claimed_digest, actual_digest
                ),
            });
        }
    }
    Ok(())
}

fn index_unique_outputs<'a>(
    outputs: &'a [OutputDigest],
    label: &str,
) -> Result<BTreeMap<&'a str, &'a WireDigest>, VerifyFailure> {
    let mut map = BTreeMap::new();
    for out in outputs {
        if out.name.trim().is_empty() {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: "<empty>".to_string(),
                detail: format!("{label} contains an empty output name"),
            });
        }
        if map.insert(out.name.as_str(), &out.digest).is_some() {
            return Err(VerifyFailure::RerunOutputMismatch {
                output_name: out.name.clone(),
                detail: format!("duplicate output name `{}` in {label}", out.name),
            });
        }
    }
    Ok(map)
}

/// Compute a canonical 64-lowercase-hex BLAKE3-256 `WireDigest`.
pub fn blake3_wire_digest(bytes: &[u8]) -> WireDigest {
    let hex = blake3::hash(bytes).to_hex().to_string();
    WireDigest::parse_hex(&hex).expect("blake3 hex is always 64 lowercase hex chars")
}
