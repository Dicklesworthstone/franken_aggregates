//! BD-003 property tests for `fquarry-wire` (plan §12.4, §12.6).
//!
//! Covers:
//! 1. Full `i128` weighted encode/decode identity and canonical ASCII grammar.
//! 2. Full `u128` weighted encode/decode identity and canonical ASCII grammar.
//! 3. `ExactRatio` canonical reduced emission & refusal of every non-reduced spelling.
//! 4. RFC 8785 JCS invariance under arbitrary key permutation and escape variation.
//! 5. Duplicate key (plain or `\uXXXX`-escaped) at any nesting depth fails with `FQUARRY-REF-491`.
//! 6. Every constructed `Envelope` carries false-only `NoClaimFlags` and status/exit agreement.

use std::collections::BTreeSet;

use fquarry_wire::canonical::{
    DecodeBudget, canonicalize_jcs, from_strict_json, parse_strict_json, to_jcs_bytes,
};
use fquarry_wire::envelope::{
    ENVELOPE_SCHEMA_V1, Envelope, EvidenceCutView, ExitCode, LicenceTierWire, NextAction,
    RefusalKind, RefusalView, RetryClass, ScopeKind, Status, decode_envelope_strict,
};
use fquarry_wire::exact::{
    BoundedCounter, ExactI128, ExactRatio, ExactU128, MAX_SAFE_JSON_INT, MIN_SAFE_JSON_INT,
    PosixNanos, gcd_u128,
};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{FQUARRY_REF_491, WireDigest, WireErrorKind, WorldRef};
use proptest::prelude::*;
use serde_json::Value;

fn budget() -> DecodeBudget {
    DecodeBudget::standard()
}

fn arb_weighted_i128() -> impl Strategy<Value = i128> {
    prop_oneof![
        3 => Just(0i128),
        2 => Just(1i128),
        2 => Just(-1i128),
        2 => Just((1i128 << 53) - 1),
        2 => Just(-((1i128 << 53) - 1)),
        2 => Just((1i128 << 53) + 1),
        2 => Just(-((1i128 << 53) + 1)),
        2 => Just(i128::MIN),
        2 => Just(i128::MAX),
        10 => any::<i128>(),
    ]
}

fn arb_weighted_u128() -> impl Strategy<Value = u128> {
    prop_oneof![
        3 => Just(0u128),
        2 => Just(1u128),
        2 => Just((1u128 << 53) - 1),
        2 => Just((1u128 << 53) + 1),
        2 => Just(u128::MAX),
        10 => any::<u128>(),
    ]
}

fn arb_weighted_pos_u128() -> impl Strategy<Value = u128> {
    prop_oneof![
        2 => Just(1u128),
        2 => Just(2u128),
        2 => Just((1u128 << 53) - 1),
        2 => Just((1u128 << 53) + 1),
        2 => Just(u128::MAX),
        10 => 1u128..=u128::MAX,
    ]
}

fn matches_canonical_i128_grammar(s: &str) -> bool {
    if s == "0" {
        return true;
    }
    let bytes = s.as_bytes();
    let digits = if bytes.first() == Some(&b'-') {
        &bytes[1..]
    } else {
        bytes
    };
    !digits.is_empty()
        && matches!(digits[0], b'1'..=b'9')
        && digits.iter().all(|b| b.is_ascii_digit())
}

fn matches_canonical_u128_grammar(s: &str) -> bool {
    if s == "0" {
        return true;
    }
    let bytes = s.as_bytes();
    !bytes.is_empty() && matches!(bytes[0], b'1'..=b'9') && bytes.iter().all(|b| b.is_ascii_digit())
}

fn escape_ascii_key_with_unicode(key: &str) -> String {
    let mut out = String::new();
    for (idx, ch) in key.chars().enumerate() {
        if idx == 0 && ch.is_ascii() {
            out.push_str(&format!("\\u{:04x}", ch as u32));
        } else {
            out.push(ch);
        }
    }
    out
}

fn arb_json_leaf() -> impl Strategy<Value = String> {
    prop_oneof![
        Just("null".to_string()),
        Just("true".to_string()),
        Just("false".to_string()),
        (MIN_SAFE_JSON_INT..=MAX_SAFE_JSON_INT).prop_map(|n| n.to_string()),
        "[a-zA-Z0-9 _/-]{0,16}".prop_map(|s| serde_json::to_string(&s).unwrap()),
    ]
}

fn arb_unique_key() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_]{0,10}"
}

#[derive(Clone, Debug)]
enum ArbJson {
    Leaf(String),
    Array(Vec<ArbJson>),
    Object(Vec<(String, ArbJson)>),
}

impl ArbJson {
    /// Levels of arrays and objects, as `DecodeBudget::max_nesting` counts them.
    fn depth(&self) -> usize {
        match self {
            ArbJson::Leaf(_) => 0,
            ArbJson::Array(items) => 1 + items.iter().map(ArbJson::depth).max().unwrap_or(0),
            ArbJson::Object(entries) => {
                1 + entries.iter().map(|(_, v)| v.depth()).max().unwrap_or(0)
            }
        }
    }

    fn render(&self, reverse_keys: bool, alt_escapes: bool, extra_ws: bool) -> String {
        match self {
            ArbJson::Leaf(s) => s.clone(),
            ArbJson::Array(items) => {
                let sep = if extra_ws { " , " } else { "," };
                let inner = items
                    .iter()
                    .map(|it| it.render(reverse_keys, alt_escapes, extra_ws))
                    .collect::<Vec<_>>()
                    .join(sep);
                if extra_ws {
                    format!("[ {inner} ]")
                } else {
                    format!("[{inner}]")
                }
            }
            ArbJson::Object(entries) => {
                let mut seen = BTreeSet::new();
                let mut unique: Vec<&(String, ArbJson)> = entries
                    .iter()
                    .filter(|(k, _)| seen.insert(k.clone()))
                    .collect();
                if reverse_keys {
                    unique.reverse();
                }
                let sep = if extra_ws { " , " } else { "," };
                let colon = if extra_ws { " : " } else { ":" };
                let inner = unique
                    .iter()
                    .map(|(k, v)| {
                        let enc_k = if alt_escapes {
                            escape_ascii_key_with_unicode(k)
                        } else {
                            k.clone()
                        };
                        let enc_v = v.render(reverse_keys, alt_escapes, extra_ws);
                        format!("\"{enc_k}\"{colon}{enc_v}")
                    })
                    .collect::<Vec<_>>()
                    .join(sep);
                if extra_ws {
                    format!("{{ {inner} }}")
                } else {
                    format!("{{{inner}}}")
                }
            }
        }
    }
}

fn arb_nested_json_object(max_depth: u32) -> impl Strategy<Value = ArbJson> {
    let leaf = arb_json_leaf().prop_map(ArbJson::Leaf);
    let value = leaf.prop_recursive(max_depth, 32, 4, |inner| {
        prop_oneof![
            prop::collection::vec(inner.clone(), 0..=3).prop_map(ArbJson::Array),
            prop::collection::vec((arb_unique_key(), inner), 0..=4).prop_map(ArbJson::Object),
        ]
    });
    prop::collection::vec((arb_unique_key(), value), 1..=6).prop_map(ArbJson::Object)
}

/// `json` inside `levels` further objects.
fn nested(json: &str, levels: usize) -> String {
    let (open, close) = ("{\"level\":".repeat(levels), "}".repeat(levels));
    format!("{open}{json}{close}")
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

proptest! {
    #[test]
    fn prop_i128_encode_decode_identity_and_grammar(v in arb_weighted_i128()) {
        let wrapped = ExactI128(v);
        let text = wrapped.to_canonical_string();
        prop_assert!(matches_canonical_i128_grammar(&text));

        let jcs = to_jcs_bytes(&wrapped, budget()).unwrap();
        let (decoded, _): (ExactI128, _) = from_strict_json(&jcs, budget()).unwrap();
        prop_assert_eq!(decoded, wrapped);
        prop_assert_eq!(ExactI128::parse_canonical(&text).unwrap(), wrapped);
    }

    #[test]
    fn prop_u128_encode_decode_identity_and_grammar(v in arb_weighted_u128()) {
        let wrapped = ExactU128(v);
        let text = wrapped.to_canonical_string();
        prop_assert!(matches_canonical_u128_grammar(&text));

        let jcs = to_jcs_bytes(&wrapped, budget()).unwrap();
        let (decoded, _): (ExactU128, _) = from_strict_json(&jcs, budget()).unwrap();
        prop_assert_eq!(decoded, wrapped);
        prop_assert_eq!(ExactU128::parse_canonical(&text).unwrap(), wrapped);
    }

    #[test]
    fn prop_ratio_emits_only_canonical_reduced_form_and_refuses_non_reduced(
        num in arb_weighted_i128(),
        den in arb_weighted_pos_u128(),
        factor in 2u128..=100u128,
    ) {
        let reduced = ExactRatio::reduced(num, den).unwrap();
        prop_assert!(reduced.den() > 0);
        if reduced.num() == 0 {
            prop_assert_eq!(reduced.den(), 1);
        } else {
            prop_assert_eq!(gcd_u128(reduced.num().unsigned_abs(), reduced.den()), 1);
        }

        // Canonical form round-trips cleanly
        let jcs = to_jcs_bytes(&reduced, budget()).unwrap();
        let (decoded, _): (ExactRatio, _) = from_strict_json(&jcs, budget()).unwrap();
        prop_assert_eq!(decoded, reduced);

        // Non-reduced scaling by factor >= 2 (when it fits without overflow) MUST be refused with 491
        if let (Some(scaled_num), Some(scaled_den)) = (
            i128::try_from(factor).ok().and_then(|f| reduced.num().checked_mul(f)),
            reduced.den().checked_mul(factor),
        ) {
            let unreduced_json = format!(
                "{{\"num\":\"{scaled_num}\",\"den\":\"{scaled_den}\"}}"
            );
            let err = from_strict_json::<ExactRatio>(unreduced_json.as_bytes(), budget())
                .unwrap_err();
            prop_assert_eq!(err.code, FQUARRY_REF_491);
            prop_assert_eq!(err.exit_code, 8);
            prop_assert_eq!(err.kind, WireErrorKind::NonCanonicalRatio);
        }
    }

    #[test]
    fn prop_jcs_invariant_under_key_permutation_and_escape_variation(
        obj in arb_nested_json_object(5),
        reverse_order in any::<bool>(),
        use_alt_escapes in any::<bool>(),
        levels in any::<prop::sample::Index>(),
    ) {
        // Every total depth up to the configured nesting bound, the bound included.
        let levels = levels.index(budget().max_nesting - obj.depth() + 1);
        let base_json = nested(&obj.render(false, false, false), levels);
        let variant_json = nested(&obj.render(reverse_order, use_alt_escapes, true), levels);

        let jcs_base = canonicalize_jcs(base_json.as_bytes(), budget()).unwrap();
        let jcs_variant = canonicalize_jcs(variant_json.as_bytes(), budget()).unwrap();
        prop_assert_eq!(&jcs_base, &jcs_variant);

        // Idempotence of JCS encoding
        let jcs_again = canonicalize_jcs(&jcs_base, budget()).unwrap();
        prop_assert_eq!(jcs_base, jcs_again);
    }

    #[test]
    fn prop_duplicate_key_at_any_depth_or_escaped_fails_491(
        levels in 0..budget().max_nesting,
        key in arb_unique_key(),
        escaped_dup in any::<bool>(),
    ) {
        let second_key = if escaped_dup {
            escape_ascii_key_with_unicode(&key)
        } else {
            key.clone()
        };
        let payload = nested(&format!("{{\"{key}\":1,\"{second_key}\":2}}"), levels);
        let err = parse_strict_json(payload.as_bytes(), budget()).unwrap_err();
        prop_assert_eq!(err.code, FQUARRY_REF_491);
        prop_assert_eq!(err.exit_code, 8);
        prop_assert_eq!(err.kind, WireErrorKind::DuplicateKey);
    }

    #[test]
    fn prop_constructed_envelope_has_false_flags_and_matching_exit(
        world in arb_world(),
        exit in arb_exit_code(),
        synthetic in any::<bool>(),
    ) {
        let (status, refusal, next_actions) = match exit {
            ExitCode::Ok => (Status::Ok, None, vec![]),
            ExitCode::Usage => (
                Status::UsageRefused,
                Some(RefusalView {
                    code: "FQUARRY-REF-492".to_string(),
                    kind: RefusalKind::Usage,
                    why: "Usage failure".to_string(),
                    evidence: vec![],
                    scope: "public".to_string(),
                    reason: "usage".to_string(),
                    retry: RetryClass::FixInputAndRetry,
                    hint: None,
                    docs: "fquarry robot-docs refusal FQUARRY-REF-492".to_string(),
                }),
                vec![NextAction {
                    argv: vec!["fquarry".to_string(), "robot-docs".to_string(), "tour".to_string()],
                    requires: ScopeKind::PublicRead,
                }],
            ),
            ExitCode::DomainRefusal => (
                Status::DomainRefused,
                Some(RefusalView {
                    code: "FQUARRY-REF-102".to_string(),
                    kind: RefusalKind::DomainLaw,
                    why: "Missing unit basis".to_string(),
                    evidence: vec![],
                    scope: "public".to_string(),
                    reason: "missing_basis".to_string(),
                    retry: RetryClass::FixInputAndRetry,
                    hint: None,
                    docs: "fquarry robot-docs refusal FQUARRY-REF-102".to_string(),
                }),
                vec![],
            ),
            ExitCode::Degraded => (
                Status::Degraded,
                Some(RefusalView {
                    code: "FQUARRY-REF-223".to_string(),
                    kind: RefusalKind::Evidence,
                    why: "Degraded coverage".to_string(),
                    evidence: vec![],
                    scope: "public".to_string(),
                    reason: "degraded".to_string(),
                    retry: RetryClass::NeverBlindRetry,
                    hint: None,
                    docs: "fquarry robot-docs refusal FQUARRY-REF-223".to_string(),
                }),
                vec![],
            ),
            ExitCode::FoundationIo => (
                Status::FoundationIoFailed,
                Some(RefusalView {
                    code: "FQUARRY-REF-235".to_string(),
                    kind: RefusalKind::Evidence,
                    why: "I/O error".to_string(),
                    evidence: vec![],
                    scope: "public".to_string(),
                    reason: "io".to_string(),
                    retry: RetryClass::TransientAfterBackoff,
                    hint: None,
                    docs: "fquarry robot-docs refusal FQUARRY-REF-235".to_string(),
                }),
                vec![],
            ),
            ExitCode::ConflictOrStale => (
                Status::ConflictOrStale,
                Some(RefusalView {
                    code: "FQUARRY-REF-203".to_string(),
                    kind: RefusalKind::Evidence,
                    why: "Stale cut".to_string(),
                    evidence: vec![],
                    scope: "public".to_string(),
                    reason: "stale".to_string(),
                    retry: RetryClass::RefreshCutAndRetry,
                    hint: None,
                    docs: "fquarry robot-docs refusal FQUARRY-REF-203".to_string(),
                }),
                vec![],
            ),
            ExitCode::SafetyOrAuthDenied => (
                Status::AuthorizationDenied,
                Some(RefusalView {
                    code: "FQUARRY-REF-301".to_string(),
                    kind: RefusalKind::Authority,
                    why: "World disallows effect".to_string(),
                    evidence: vec![],
                    scope: "public".to_string(),
                    reason: "denied".to_string(),
                    retry: RetryClass::NeverBlindRetry,
                    hint: None,
                    docs: "fquarry robot-docs refusal FQUARRY-REF-301".to_string(),
                }),
                vec![],
            ),
            ExitCode::VerificationFailure => (
                Status::VerificationFailed,
                Some(RefusalView {
                    code: "FQUARRY-REF-491".to_string(),
                    kind: RefusalKind::WireValidation,
                    why: "Wire validation failed".to_string(),
                    evidence: vec![],
                    scope: "public".to_string(),
                    reason: "wire_invalid".to_string(),
                    retry: RetryClass::NeverBlindRetry,
                    hint: None,
                    docs: "fquarry robot-docs refusal FQUARRY-REF-491".to_string(),
                }),
                vec![],
            ),
            ExitCode::DurableOutcomeUnknown => (
                Status::OutcomeUnknown,
                Some(RefusalView {
                    code: "FQUARRY-REF-310".to_string(),
                    kind: RefusalKind::Authority,
                    why: "Outcome unknown".to_string(),
                    evidence: vec![],
                    scope: "sim".to_string(),
                    reason: "unknown".to_string(),
                    retry: RetryClass::ReconcileOriginalIdentity,
                    hint: None,
                    docs: "fquarry robot-docs refusal FQUARRY-REF-310".to_string(),
                }),
                vec![NextAction {
                    argv: vec![
                        "fquarry".to_string(),
                        "action".to_string(),
                        "status".to_string(),
                        "--occurrence".to_string(),
                        "occ-1".to_string(),
                    ],
                    requires: ScopeKind::ScopedRead,
                }],
            ),
        };

        let env: Envelope<Value> = Envelope {
            schema: ENVELOPE_SCHEMA_V1.to_string(),
            verb: "doctor".to_string(),
            world,
            status,
            exit,
            as_of: EvidenceCutView {
                cut_id: Some("cut-prop-1".to_string()),
                committed_head: Some("head-1".to_string()),
                valid_at: Some(PosixNanos(1_796_083_200_000_000_000)),
                known_at: Some(PosixNanos(1_796_083_200_000_000_000)),
                freshness_lag_ms: Some(BoundedCounter::new(0).unwrap()),
                completeness: "complete".to_string(),
            },
            build: WireDigest::parse_hex(
                "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
            )
            .unwrap(),
            mandate: None,
            data: None,
            claims: vec![],
            effect: None,
            refusal,
            warnings: vec![],
            certificate: None,
            receipts: vec![],
            notices: vec![],
            licence_ceiling: LicenceTierWire::T1PublicDomain,
            synthetic,
            next_actions,
            flags: NoClaimFlags::FALSE,
        };

        let jcs = env.to_canonical_jcs_bytes(budget()).unwrap();
        let (decoded, _): (Envelope<Value>, _) = decode_envelope_strict(&jcs, budget()).unwrap();
        prop_assert_eq!(decoded.flags, NoClaimFlags::FALSE);
        prop_assert!(decoded.status.matches_exit(decoded.exit));
        prop_assert_eq!(decoded.exit, exit);

        // Verify raw serialized JSON flags are all strictly false
        let val: Value = serde_json::from_slice(&jcs).unwrap();
        let flags_obj = val["flags"].as_object().unwrap();
        prop_assert_eq!(flags_obj.len(), 6);
        for &name in NoClaimFlags::flag_names() {
            prop_assert_eq!(flags_obj.get(name), Some(&Value::Bool(false)));
        }
    }
}
