#![forbid(unsafe_code)]
//! `FMT-ENV-1` (`fquarry.envelope.v1`) CLI envelope renderer, canonical encoder,
//! bounded stderr diagnostic formatter, and §12.6 signed-byte parity fixture
//! builder (WP-07 / BD-024.01, plan §12.4, §12.6, §34.4).
//!
//! Boundary rules:
//! - Emits exactly one canonical JSON object per noninteractive call on stdout,
//!   including usage errors and refusals.
//! - The process exit code always equals `envelope.exit.as_u8()`; exit code `1`
//!   is unrepresentable and never emitted.
//! - Every envelope carries `NoClaimFlags::FALSE` (zero-sized false-only type);
//!   none of the flag names appear as string literals in this module (Lesson L14).

use fquarry_wire::canonical::{
    CANONICAL_JSON_V1, DEFAULT_PROTOCOL_DOMAIN_TAG, DecodeBudget, SignedJsonPayload,
    from_strict_json, to_jcs_bytes,
};
use fquarry_wire::envelope::{
    ENVELOPE_SCHEMA_V1, Envelope, EvidenceCutView, ExitCode, LicenceTierWire, NextAction,
    RefusalKind, RefusalView, RetryClass, ScopeKind, Status, decode_envelope_strict,
};
use fquarry_wire::exact::{ExactI128, ExactRatio, ExactU128, PosixNanos};
use fquarry_wire::noclaim::NoClaimFlags;
use fquarry_wire::{WireDigest, WireError, WorldRef};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::parser;
use crate::queries::QueryError;

/// Canonical output decode/encode budget for CLI envelopes (§12.4, §34.4).
pub const ENVELOPE_OUTPUT_BUDGET: DecodeBudget =
    DecodeBudget::new(2 * 1024 * 1024, 4 * 1024 * 1024, 48, 32_768);

/// Maximum byte length of any single stderr diagnostic emitted by the CLI (§12.4).
pub const MAX_STDERR_BYTES: usize = 512;

/// Schema identifier for the §12.6 signed-byte parity fixture body.
pub const PARITY_BODY_SCHEMA_V1: &str = "fquarry.surf02.parity-body.v1";

/// Signing purpose bound into the §12.6 signed-byte parity payload.
pub const PARITY_SIGN_PURPOSE: &str = "gate-surf-02-signed-byte-parity";

/// Build digest embedded at compile time by `crates/fquarry-cli/build.rs`.
pub fn build_digest() -> WireDigest {
    WireDigest::parse_hex(env!("FQUARRY_BUILD_DIGEST")).expect("build script emits a digest")
}

/// Construct a base `FMT-ENV-1` envelope with `NoClaimFlags::FALSE` and an
/// explicitly unavailable `as_of` cut.
pub fn base_envelope(verb: &str) -> Envelope<Value> {
    Envelope {
        schema: ENVELOPE_SCHEMA_V1.into(),
        verb: verb.into(),
        world: WorldRef::Replay,
        status: Status::Ok,
        exit: ExitCode::Ok,
        as_of: EvidenceCutView::unavailable(),
        build: build_digest(),
        mandate: None,
        data: None,
        claims: Vec::new(),
        effect: None,
        refusal: None,
        warnings: Vec::new(),
        certificate: None,
        receipts: Vec::new(),
        notices: Vec::new(),
        licence_ceiling: LicenceTierWire::T3IsolatedOrFactsOnly,
        synthetic: false,
        next_actions: Vec::new(),
        flags: NoClaimFlags::FALSE,
    }
}

/// Canonical `Status` paired with a registered `ExitCode` (`G-ENV-1`).
pub const fn status_for_exit(exit: ExitCode) -> Status {
    match exit {
        ExitCode::Ok => Status::Ok,
        ExitCode::Usage => Status::UsageRefused,
        ExitCode::DomainRefusal => Status::DomainRefused,
        ExitCode::Degraded => Status::Degraded,
        ExitCode::FoundationIo => Status::FoundationIoFailed,
        ExitCode::ConflictOrStale => Status::ConflictOrStale,
        ExitCode::SafetyOrAuthDenied => Status::AuthorizationDenied,
        ExitCode::VerificationFailure => Status::VerificationFailed,
        ExitCode::DurableOutcomeUnknown => Status::OutcomeUnknown,
    }
}

/// The exit table of §12.4 for `robot-docs schemas`: what each code means and what the caller does then.
pub fn exit_table() -> Value {
    let row = |exit: ExitCode| {
        let (meaning, response) = match exit {
            ExitCode::Ok => (
                "OK, including a complete Indeterminate claim",
                "Read the claim and its proposed evidence step",
            ),
            ExitCode::Usage => ("Usage (FQUARRY-REF-492)", "Query the verb contract"),
            ExitCode::DomainRefusal => (
                "Domain-law refusal",
                "Supply compatible units, bounds or a valid basis",
            ),
            ExitCode::Degraded => (
                "Degraded with reasons and usable scoped information",
                "Read listed gaps and the allowed fallback",
            ),
            ExitCode::FoundationIo => (
                "Foundation I/O failure without established commit ambiguity",
                "Diagnose the reader/storage path",
            ),
            ExitCode::ConflictOrStale => (
                "Conflict or stale basis",
                "Observe current state, then prepare a fresh proposal if warranted",
            ),
            ExitCode::SafetyOrAuthDenied => (
                "Safety or authorization denial",
                "Use the permitted analysis or named escalation path",
            ),
            ExitCode::VerificationFailure => (
                "Verification failure",
                "Inspect the verifier's evidence or regenerate a qualified artifact",
            ),
            ExitCode::DurableOutcomeUnknown => (
                "Durable outcome unknown",
                "Query the owning route on the original occurrence, request or posting slot",
            ),
        };
        json!({"exit":exit, "meaning":meaning, "response":response})
    };
    ExitCode::ALL.into_iter().map(row).collect()
}

/// Lowest-scope fallback tour action (`fquarry robot-docs tour`).
pub fn tour_action() -> NextAction {
    NextAction {
        argv: vec!["fquarry".into(), "robot-docs".into(), "tour".into()],
        requires: ScopeKind::PublicRead,
    }
}

/// Known-verb usage remedy (`fquarry robot-docs verb <words...>`), per §12.5.
pub fn verb_docs_action(verb_path: &str) -> NextAction {
    let mut argv = vec!["fquarry".into(), "robot-docs".into(), "verb".into()];
    let mut added = false;
    for word in verb_path.split_whitespace() {
        argv.push(word.to_owned());
        added = true;
    }
    if !added {
        return tour_action();
    }
    NextAction {
        argv,
        requires: ScopeKind::PublicRead,
    }
}

/// Render a typed refusal envelope with registered refusal metadata and a
/// valid scoped next action.
pub fn failure_envelope(verb: &str, error: QueryError) -> Envelope<Value> {
    let mut envelope = base_envelope(verb);
    let (code, exit, message) = if error.exit == 9 && !matches!(verb, "intake" | "action status") {
        // Ordinary reads own no effect identity. Runtime routes retain exit 9
        // and recovery on the exact original cell and occurrence.
        (
            "FQUARRY-REF-238",
            ExitCode::Degraded,
            "the requested read cut is unavailable".to_owned(),
        )
    } else {
        (
            error.code,
            ExitCode::from_u8(error.exit).unwrap_or(ExitCode::VerificationFailure),
            error.message,
        )
    };
    envelope.exit = exit;
    envelope.status = status_for_exit(exit);
    let registered = fquarry_core::refusal::RefusalCode::from_code_str(code);
    let kind = registered.map_or(RefusalKind::WireValidation, |r| r.kind());
    let retry = registered.map_or(RetryClass::NeverBlindRetry, |r| r.retry());
    let docs = registered.map_or_else(
        || format!("fquarry robot-docs refusal {code}"),
        |r| r.docs().to_string(),
    );
    envelope.refusal = Some(RefusalView {
        code: code.into(),
        kind,
        why: message.chars().take(512).collect(),
        evidence: Vec::new(),
        scope: "local-read".into(),
        reason: code.into(),
        retry,
        hint: None,
        docs,
    });
    if code == parser::CLI_USAGE.code {
        envelope.next_actions.push(tour_action());
    } else if let Some(refusal_code) = registered {
        envelope
            .next_actions
            .push(fquarry_core::refusal::robot_docs_next_action(refusal_code));
    } else {
        envelope.next_actions.push(tour_action());
    }
    envelope
}

/// Wire encoding failure envelope (`FQUARRY-REF-491`, exit 8).
pub fn encoding_failure() -> Envelope<Value> {
    failure_envelope(
        "render",
        QueryError {
            code: "FQUARRY-REF-491",
            exit: 8,
            message: "response exceeds the wire contract or output budget".into(),
        },
    )
}

/// A lost response after a durable intake disposition retains its recovery identity.
pub fn response_failure_exit(envelope: &Envelope<Value>) -> ExitCode {
    if envelope.exit == ExitCode::DurableOutcomeUnknown
        || (envelope.verb == "intake"
            && envelope.data.as_ref().is_some_and(|data| {
                matches!(
                    envelope.status,
                    Status::CommittedSim | Status::ConflictOrStale
                ) || data.get("recovery").is_some()
            }))
    {
        ExitCode::DurableOutcomeUnknown
    } else {
        ExitCode::FoundationIo
    }
}

/// Fallback envelope when encoding a primary envelope fails. Preserves exit 9
/// (`FQUARRY-REF-310`) and original recovery actions for ambiguous durable commits.
pub fn encoding_failure_for(envelope: &Envelope<Value>) -> Envelope<Value> {
    if response_failure_exit(envelope) != ExitCode::DurableOutcomeUnknown {
        return encoding_failure();
    }
    let mut failure = failure_envelope(
        &envelope.verb,
        QueryError {
            code: "FQUARRY-REF-310",
            exit: 9,
            message:
                "the durable disposition could not be delivered; query the original occurrence"
                    .into(),
        },
    );
    failure.world = envelope.world;
    failure.synthetic = envelope.synthetic;
    failure.next_actions = envelope.next_actions.clone();
    failure
}

/// Usage refusal envelope (`FQUARRY-REF-492`, exit 2) for an unknown/unavailable
/// verb or invalid top-level invocation; offers `fquarry robot-docs tour` (§12.5).
pub fn usage_envelope(message: &str) -> Envelope<Value> {
    failure_envelope(
        "usage",
        QueryError {
            code: parser::CLI_USAGE.code,
            exit: parser::CLI_USAGE.exit,
            message: message.into(),
        },
    )
}

/// Usage refusal envelope (`FQUARRY-REF-492`, exit 2) for a usage error on a known
/// active verb (unknown flag, missing option, duplicate ref); offers
/// `fquarry robot-docs verb <words...>` (§12.5, BD-024.02, BD-024.03).
pub fn known_verb_usage_envelope(verb_path: &str, message: &str) -> Envelope<Value> {
    let mut envelope = failure_envelope(
        verb_path,
        QueryError {
            code: parser::CLI_USAGE.code,
            exit: parser::CLI_USAGE.exit,
            message: message.into(),
        },
    );
    envelope.next_actions = vec![verb_docs_action(verb_path)];
    envelope
}

/// Encode an envelope as compact RFC 8785 JCS UTF-8 bytes under the canonical
/// output budget, verifying `G-ENV-1` before returning.
pub fn encode_canonical(envelope: &Envelope<Value>) -> Result<Vec<u8>, WireError> {
    envelope.validate()?;
    envelope.to_canonical_jcs_bytes(ENVELOPE_OUTPUT_BUDGET)
}

/// Render an envelope to a single newline-terminated canonical JSON line and
/// return `(exit_code, bytes)`. Falls back safely to `encoding_failure_for` if
/// canonical encoding fails, never panicking and never emitting exit 1.
pub fn render_to_line(envelope: &Envelope<Value>) -> (ExitCode, Vec<u8>) {
    match encode_canonical(envelope) {
        Ok(mut bytes) => {
            bytes.push(b'\n');
            (envelope.exit, bytes)
        }
        Err(_) => {
            let fallback = encoding_failure_for(envelope);
            match encode_canonical(&fallback) {
                Ok(mut bytes) => {
                    bytes.push(b'\n');
                    (fallback.exit, bytes)
                }
                Err(_) => (fallback.exit, Vec::new()),
            }
        }
    }
}

fn normalize_stderr_controls(text: &str) -> String {
    text.chars()
        .map(|ch| {
            if ch == '\n' || ch == '\r' || ch == '\t' {
                ' '
            } else if ch.is_control() {
                '?'
            } else {
                ch
            }
        })
        .collect()
}

/// Format a bounded, policy-filtered diagnostic for stderr (§12.4).
///
/// Strips control characters (replacing newlines/tabs with spaces), redacts any
/// caller-supplied withheld substrings so stderr never leaks fields withheld by
/// envelope visibility, and truncates cleanly on a UTF-8 char boundary at
/// `MAX_STDERR_BYTES`.
pub fn format_bounded_stderr(raw: &str, withheld_tokens: &[&str]) -> String {
    // Redact raw tokens BEFORE normalizing control characters so withheld
    // tokens containing newlines/tabs/controls cannot bypass redaction, then
    // also redact the normalized form of each token.
    let mut pre_redacted = raw.to_owned();
    for &token in withheld_tokens {
        if !token.is_empty() {
            pre_redacted = pre_redacted.replace(token, "[REDACTED]");
        }
    }
    let mut sanitized = normalize_stderr_controls(&pre_redacted);
    for &token in withheld_tokens {
        if !token.is_empty() {
            let norm_token = normalize_stderr_controls(token);
            if !norm_token.is_empty() {
                sanitized = sanitized.replace(&norm_token, "[REDACTED]");
            }
        }
    }
    if sanitized.len() <= MAX_STDERR_BYTES {
        return sanitized;
    }
    let mut end = MAX_STDERR_BYTES.saturating_sub(3);
    while end > 0 && !sanitized.is_char_boundary(end) {
        end -= 1;
    }
    let mut truncated = sanitized[..end].to_owned();
    truncated.push_str("...");
    truncated
}

/// Decode a single rendered CLI stdout line using the strict `FMT-ENV-1` decoder,
/// verifying there is exactly one trailing newline and the payload obeys `G-ENV-1`.
pub fn decode_rendered_line(stdout: &[u8]) -> Result<(Envelope<Value>, Vec<u8>), WireError> {
    let newline_count = stdout.iter().filter(|&&b| b == b'\n').count();
    if newline_count != 1 || stdout.last() != Some(&b'\n') {
        return Err(WireError::new(
            fquarry_wire::WireErrorKind::InvalidJsonSyntax,
            format!(
                "CLI stdout must be exactly one newline-terminated JSON object (saw {newline_count} newlines)"
            ),
        ));
    }
    decode_envelope_strict::<Value>(stdout, ENVELOPE_OUTPUT_BUDGET)
}

/// Exact §12.6 signed-byte parity body carrying all six required extreme values
/// plus a canonical exact ratio (`1 / u128::MAX`) and distinct Unicode scalar
/// sequences (NFC vs NFD) to verify zero normalization drift across Rust, JS,
/// and `fquarry-verify`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ParityValuesBody {
    pub schema: String,
    pub max_safe_int: ExactU128,
    pub unsafe_js_int: ExactU128,
    pub i128_min: ExactI128,
    pub i128_max: ExactI128,
    pub u128_max: ExactU128,
    pub synthetic_timestamp_ns: PosixNanos,
    pub unit_ratio_u128_max: ExactRatio,
    pub unicode_nfc: String,
    pub unicode_nfd: String,
}

impl ParityValuesBody {
    /// Canonical §12.6 fixture body with the six exact values:
    /// - `2^53 - 1` (`9007199254740991`)
    /// - `2^53 + 1` (`9007199254740993`)
    /// - `i128::MIN` (`-170141183460469231731687303715884105728`)
    /// - `i128::MAX` (`170141183460469231731687303715884105727`)
    /// - `u128::MAX` (`340282366920938463463374607431768211455`)
    /// - `PosixNanos(9007199254740993)`
    ///
    /// Also includes `1 / u128::MAX` and NFC (`\u{00e9}`) vs NFD (`e\u{0301}`).
    pub fn canonical_m0() -> Self {
        Self {
            schema: PARITY_BODY_SCHEMA_V1.into(),
            max_safe_int: ExactU128(9_007_199_254_740_991),
            unsafe_js_int: ExactU128(9_007_199_254_740_993),
            i128_min: ExactI128(i128::MIN),
            i128_max: ExactI128(i128::MAX),
            u128_max: ExactU128(u128::MAX),
            synthetic_timestamp_ns: PosixNanos(9_007_199_254_740_993),
            unit_ratio_u128_max: ExactRatio::new_canonical(1, u128::MAX)
                .expect("non-zero u128::MAX"),
            unicode_nfc: "caf\u{00e9}".into(),
            unicode_nfd: "cafe\u{0301}".into(),
        }
    }

    /// Wrap this body into a `SignedJsonPayload<Self>` bound to schema and purpose.
    pub fn into_signed_payload(self) -> SignedJsonPayload<Self> {
        SignedJsonPayload::new(PARITY_BODY_SCHEMA_V1, PARITY_SIGN_PURPOSE, self)
            .expect("valid parity payload header")
    }

    /// Build the canonical JCS bytes and domain-tagged signing preimage for this body.
    pub fn canonical_preimage(&self) -> Result<(Vec<u8>, Vec<u8>, WireDigest), WireError> {
        let payload = self.clone().into_signed_payload();
        debug_assert_eq!(payload.codec, CANONICAL_JSON_V1);
        let jcs = to_jcs_bytes(&payload, ENVELOPE_OUTPUT_BUDGET)?;
        let preimage =
            payload.signing_preimage(DEFAULT_PROTOCOL_DOMAIN_TAG, ENVELOPE_OUTPUT_BUDGET)?;
        let digest = WireDigest::parse_hex(blake3::hash(&preimage).to_hex().as_str())?;
        Ok((jcs, preimage, digest))
    }

    /// Strictly decode a `SignedJsonPayload<ParityValuesBody>` from wire JSON.
    pub fn decode_signed_strict(
        bytes: &[u8],
    ) -> Result<(SignedJsonPayload<Self>, Vec<u8>), WireError> {
        let (payload, jcs): (SignedJsonPayload<Self>, Vec<u8>) =
            from_strict_json(bytes, ENVELOPE_OUTPUT_BUDGET)?;
        if payload.codec != CANONICAL_JSON_V1
            || payload.schema != PARITY_BODY_SCHEMA_V1
            || payload.purpose != PARITY_SIGN_PURPOSE
            || payload.body.schema != PARITY_BODY_SCHEMA_V1
        {
            return Err(WireError::new(
                fquarry_wire::WireErrorKind::InvalidPayloadHeader,
                "signed parity payload codec, schema, or purpose mismatch",
            ));
        }
        Ok((payload, jcs))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renderer_produces_one_canonical_line_matching_exit_and_never_exit_one() {
        let env = base_envelope("triage");
        let (exit, line) = render_to_line(&env);
        assert_eq!(exit, ExitCode::Ok);
        assert_ne!(exit.as_u8(), 1);
        let (decoded, _) = decode_rendered_line(&line).expect("strict decode");
        assert_eq!(decoded.exit, exit);
        assert_eq!(decoded.flags, NoClaimFlags::FALSE);
    }

    #[test]
    fn known_verb_usage_offers_verb_docs_while_unknown_offers_tour() {
        let unknown = usage_envelope("unknown verb");
        assert_eq!(unknown.exit, ExitCode::Usage);
        assert_eq!(
            unknown.next_actions[0].argv,
            vec!["fquarry", "robot-docs", "tour"]
        );

        let known = known_verb_usage_envelope("claim explain", "reference supplied twice");
        assert_eq!(known.exit, ExitCode::Usage);
        assert_eq!(known.refusal.as_ref().unwrap().code, "FQUARRY-REF-492");
        assert_eq!(
            known.next_actions[0].argv,
            vec!["fquarry", "robot-docs", "verb", "claim", "explain"]
        );
    }

    #[test]
    fn bounded_stderr_strips_controls_redacts_withheld_and_caps_length() {
        let secret = "tenant-secret-42";
        let noisy = format!("line1\n{secret}\t{}", "a".repeat(800));
        let formatted = format_bounded_stderr(&noisy, &[secret]);
        assert!(formatted.len() <= MAX_STDERR_BYTES);
        assert!(!formatted.contains(secret));
        assert!(formatted.contains("[REDACTED]"));
        assert!(!formatted.chars().any(char::is_control));

        // Regression: withheld tokens containing control chars (e.g., newline/tab)
        // must be redacted before AND after control normalization.
        let multiline_secret = "hidden\nkey\tvalue";
        let noisy_multiline = format!("prefix {multiline_secret} suffix");
        let redacted = format_bounded_stderr(&noisy_multiline, &[multiline_secret]);
        assert!(!redacted.contains("hidden"));
        assert!(!redacted.contains("key"));
        assert!(!redacted.contains("value"));
        assert!(redacted.contains("[REDACTED]"));
        assert!(!redacted.chars().any(char::is_control));
    }

    #[test]
    fn parity_body_keeps_unicode_scalars_distinct_and_exact_limits() {
        let body = ParityValuesBody::canonical_m0();
        assert_ne!(body.unicode_nfc, body.unicode_nfd);
        let (jcs, preimage, digest) = body.canonical_preimage().expect("preimage");
        assert!(!jcs.is_empty());
        assert!(preimage.len() > jcs.len());
        let (decoded, jcs2) = ParityValuesBody::decode_signed_strict(&jcs).expect("decode");
        assert_eq!(jcs, jcs2);
        assert_eq!(decoded.body, body);
        let (_, _, digest2) = decoded.body.canonical_preimage().expect("recompute");
        assert_eq!(digest, digest2);
    }
}
