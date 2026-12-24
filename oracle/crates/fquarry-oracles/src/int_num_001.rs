#![forbid(unsafe_code)]
//! `INT-NUM-001` M0 dev-only oracle runner (`BD-021.15` / `fq-qe9`, plan §35.7, App. D.8).
//!
//! Executes all three oracle-side deliverables strictly inside the isolated `oracle/` closure
//! (ADR-SUB-02, ADR-SUB-03) and emits canonical JSON / TOML exchange artifacts designed to feed
//! directly into `fquarry-verify::known_answers::int_num` without duplicating verifier math:
//! - **Part H (`H-RAYON`):** 50 frozen cases drawn from the 63-case oracle-executable pool
//!   (`L 11, Z 8, T 7, S 10, R 3, C 15, Q 9`) evaluated through pinned `fsci-* =0.5.1`
//!   (`3056a0dbf7649af593e1787547837eae1bd00edd`) at `RAYON_NUM_THREADS` = 1, 4, and 16 in
//!   isolated child processes (150 canonical JCS outputs + BLAKE3 digests), generating
//!   `h-rayon-roster.toml`.
//! - **Part L (HiGHS):** all 11 BD-021.05 campaign LP cases (`L-A..L-E`, overflow mutations
//!   `L-D0`/`L-D500`/`L-E0`/`L-E500`, and degenerate-dual one-sided perturbations `L-E+`/`L-E-`)
//!   solved with real HiGHS (`highs =2.4.0` / `highs-sys =1.16.0`, bundled HiGHS `1.16.0`),
//!   verifying primal/dual residuals and complementarity gap `<= 1e-7` (G-PLANT-2).
//! - **Parts Z–Q (SciPy):** all 52 SciPy-checked cases (`Z 8, T 7, S 10, R 3 [int-r-01..03], C 15,
//!   Q 9`; `int-r-00` stays owned-only) executed via live `python3` + `scipy` where installed, or
//!   refused pre-dispatch with `FQUARRY-REF-531` (exit 4) when unavailable (never substituting a
//!   value).

use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fsci_opt::{LinprogMethod, LinprogOptions, linprog};
use fsci_stats::{
    BetaDist, Binomial, ChiSquared, ContinuousDistribution, DiscreteDistribution, Normal,
};
use highs::{HighsModelStatus, RowProblem, Sense};
use serde::{Deserialize, Serialize};

// ============================================================================
// Constants, Pinned Build Metadata, and Registered Refusals
// ============================================================================

/// Canonical gate id (`BD-021.15`, §35.7).
pub const INT_NUM_001_GATE_ID: &str = "INT-NUM-001";
/// Canonical schema for `h-rayon-roster.toml`.
pub const H_RAYON_ROSTER_SCHEMA_V1: &str = "fquarry.int_num_001.h_rayon_roster.v1";
/// Canonical schema for Part H exchange JSON.
pub const PART_H_REPORT_SCHEMA_V1: &str = "fquarry.int_num_001.part_h_report.v1";
/// Canonical schema for Part L HiGHS exchange JSON.
pub const PART_L_REPORT_SCHEMA_V1: &str = "fquarry.int_num_001.part_l_highs_report.v1";
/// Canonical schema for Parts Z–Q SciPy exchange JSON.
pub const SCIPY_DIFF_REPORT_SCHEMA_V1: &str = "fquarry.int_num_001.scipy_diff_report.v1";

/// Pinned FrankenSciPy version and commit (`franken-stack.lock`, App. F.1).
pub const PINNED_FSCI_VERSION: &str = "0.5.1";
pub const PINNED_FSCI_COMMIT: &str = "3056a0dbf7649af593e1787547837eae1bd00edd";
/// Pinned HiGHS crate and bundled solver version.
pub const PINNED_HIGHS_CRATE_VERSION: &str = "2.4.0";
pub const PINNED_HIGHS_SYS_VERSION: &str = "1.16.0";
pub const PINNED_HIGHS_SOLVER_VERSION: &str = "1.16.0";

/// Plan §16 / G-PLANT-2 / B1 tolerance for Part L LP residuals, complementarity gap, and diff.
pub const PART_L_LP_TOLERANCE: f64 = 1e-7;

/// Registered refusal codes (`registries/refusals.toml`).
pub const FQUARRY_REF_233: &str = "FQUARRY-REF-233";
pub const FQUARRY_REF_233_EXIT: u8 = 8;
pub const FQUARRY_REF_439: &str = "FQUARRY-REF-439";
pub const FQUARRY_REF_439_EXIT: u8 = 8;
pub const FQUARRY_REF_530: &str = "FQUARRY-REF-530";
pub const FQUARRY_REF_530_EXIT: u8 = 8;
pub const FQUARRY_REF_531: &str = "FQUARRY-REF-531";
pub const FQUARRY_REF_531_EXIT: u8 = 4;

/// Canonical JCS encoding budget matching `fquarry-verify`.
pub const ORACLE_JCS_BUDGET: DecodeBudget = DecodeBudget {
    max_encoded_bytes: 16 * 1024 * 1024,
    max_decoded_bytes: 16 * 1024 * 1024,
    max_nesting: 64,
    max_keys: 100_000,
};

/// Ordered 11 Part L step ids (`BD-021.05` Cases A–E, overflow mutations, degenerate perturbations).
pub const PART_L_STEP_IDS: [&str; 11] = [
    "int-l-a",
    "int-l-b",
    "int-l-c",
    "int-l-d",
    "int-l-e",
    "int-l-d0",
    "int-l-d500",
    "int-l-e0",
    "int-l-e500",
    "int-l-e-plus",
    "int-l-e-minus",
];

/// Ordered 52 SciPy-checked step ids across Parts Z (8), T (7), S (10), R (3), C (15), Q (9).
/// Note: `int-r-00` (`alpha_i` schedule and `5/101` partial sum) is owned-only per `BD-021.15`.
pub const SCIPY_STEP_IDS: [&str; 52] = [
    "int-z-01", "int-z-02", "int-z-03", "int-z-04", "int-z-05", "int-z-06", "int-z-07", "int-z-08",
    "int-t-01", "int-t-02", "int-t-03", "int-t-04", "int-t-05", "int-t-06", "int-t-07", "int-s-01",
    "int-s-02", "int-s-03", "int-s-04", "int-s-05", "int-s-06", "int-s-07", "int-s-08", "int-s-09",
    "int-s-10", "int-r-01", "int-r-02", "int-r-03", "int-c-01", "int-c-02", "int-c-03", "int-c-04",
    "int-c-05", "int-c-06", "int-c-07", "int-c-08", "int-c-09", "int-c-10", "int-c-11", "int-c-12",
    "int-c-13", "int-c-14", "int-c-15", "int-q-01", "int-q-02", "int-q-03", "int-q-04", "int-q-05",
    "int-q-06", "int-q-07", "int-q-08", "int-q-09",
];

/// Frozen 50-case `H-RAYON` roster drawn from the 63-case pool (`L 11 + Z 8 + T 7 + S 6 + R 3 +
/// C 6 + Q 9 = 50`; plan §35.7 DESIGN, B1:374). Every part and every `fsci-*` kernel family is
/// represented; the remaining 13 pool cases (`int-s-06..08, 10`, `int-c-04..08, 11..14`) still run
/// in the SciPy parity lane.
pub const H_RAYON_ROSTER_STEP_IDS: [&str; 50] = [
    // Part L (11/11) — fsci-opt::linprog
    "int-l-a",
    "int-l-b",
    "int-l-c",
    "int-l-d",
    "int-l-e",
    "int-l-d0",
    "int-l-d500",
    "int-l-e0",
    "int-l-e500",
    "int-l-e-plus",
    "int-l-e-minus",
    // Part Z (8/8) — fsci-stats::BetaDist::ppf
    "int-z-01",
    "int-z-02",
    "int-z-03",
    "int-z-04",
    "int-z-05",
    "int-z-06",
    "int-z-07",
    "int-z-08",
    // Part T (7/7) — fsci-stats::Binomial::{sf, pmf}
    "int-t-01",
    "int-t-02",
    "int-t-03",
    "int-t-04",
    "int-t-05",
    "int-t-06",
    "int-t-07",
    // Part S (6/10) — fsci-stats::Binomial::cdf (single-panel x4, two-panel square, 0/72x2)
    "int-s-01",
    "int-s-02",
    "int-s-03",
    "int-s-04",
    "int-s-05",
    "int-s-09",
    // Part R (3/3) — fsci-stats::Binomial::{sf, pmf}
    "int-r-01",
    "int-r-02",
    "int-r-03",
    // Part C (6/15) — fsci-stats::Binomial::cdf (cutoffs 80/76/117/112, pass prob, KA-AGG-34)
    "int-c-01",
    "int-c-02",
    "int-c-03",
    "int-c-09",
    "int-c-10",
    "int-c-15",
    // Part Q (9/9) — fsci-stats::{ChiSquared::sf, Normal::{ppf, cdf, sf}}
    "int-q-01",
    "int-q-02",
    "int-q-03",
    "int-q-04",
    "int-q-05",
    "int-q-06",
    "int-q-07",
    "int-q-08",
    "int-q-09",
];

/// Thread counts required by the `H-RAYON` protocol (§35.7, B1:374).
pub const H_RAYON_THREAD_COUNTS: [usize; 3] = [1, 4, 16];

// ============================================================================
// Typed Refusals
// ============================================================================

/// Typed refusal emitted by `fquarry-oracles` (`registries/refusals.toml`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OracleRefusal {
    pub code: String,
    pub exit_code: u8,
    pub detail: String,
}

impl OracleRefusal {
    pub fn oracle_unavailable(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_531.to_string(),
            exit_code: FQUARRY_REF_531_EXIT,
            detail: detail.into(),
        }
    }

    pub fn pin_or_feature_mismatch(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_530.to_string(),
            exit_code: FQUARRY_REF_530_EXIT,
            detail: detail.into(),
        }
    }

    pub fn oracle_mismatch(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_439.to_string(),
            exit_code: FQUARRY_REF_439_EXIT,
            detail: detail.into(),
        }
    }

    pub fn roster_violation(detail: impl Into<String>) -> Self {
        Self {
            code: FQUARRY_REF_233.to_string(),
            exit_code: FQUARRY_REF_233_EXIT,
            detail: detail.into(),
        }
    }
}

impl fmt::Display for OracleRefusal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} (exit {}): {}",
            self.code, self.exit_code, self.detail
        )
    }
}

impl std::error::Error for OracleRefusal {}

// ============================================================================
// Real Host Detection, Target Triple, Lock Pin Verification, and Exact f64 Codec
// ============================================================================

/// BLAKE3-256 digest returned as `fquarry_wire::WireDigest`.
pub fn blake3_wire_digest(bytes: &[u8]) -> WireDigest {
    let hex = blake3::hash(bytes).to_hex().to_string();
    WireDigest::parse_hex(&hex).expect("blake3 hex is always 64 lowercase hex digits")
}

/// Canonical target triple string for the compiled binary (`aarch64-apple-darwin` or
/// `x86_64-unknown-linux-gnu`).
pub fn current_target_triple() -> String {
    match (std::env::consts::ARCH, std::env::consts::OS) {
        ("x86_64", "linux") => "x86_64-unknown-linux-gnu".to_string(),
        ("aarch64", "macos") => "aarch64-apple-darwin".to_string(),
        ("aarch64", "linux") => "aarch64-unknown-linux-gnu".to_string(),
        (arch, os) => format!("{arch}-unknown-{os}"),
    }
}

/// Detect the real runtime OS hostname (never fabricated).
pub fn detect_runner_host() -> Result<String, OracleRefusal> {
    if let Ok(env_host) = std::env::var("FQUARRY_RUNNER_HOST") {
        let trimmed = env_host.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    if let Ok(text) = fs::read_to_string("/etc/hostname") {
        let trimmed = text.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    for (cmd, args) in [("hostname", &[][..]), ("uname", &["-n"][..])] {
        if let Ok(out) = Command::new(cmd).args(args).output()
            && out.status.success()
        {
            let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
            if !s.is_empty() {
                return Ok(s);
            }
        }
    }
    if let Ok(env_host) = std::env::var("HOSTNAME") {
        let trimmed = env_host.trim();
        if !trimmed.is_empty() {
            return Ok(trimmed.to_string());
        }
    }
    Err(OracleRefusal::oracle_unavailable(
        "could not resolve real runtime runner hostname",
    ))
}

/// Resolved package pins checked against `oracle/Cargo.lock`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OracleLockPinSummary {
    pub lock_digest: WireDigest,
    pub fsci_versions: BTreeMap<String, String>,
    pub highs_version: String,
    pub highs_sys_version: String,
    pub blake3_version: String,
}

/// Pre-dispatch lockfile pin verification (`FQUARRY-REF-530`, exit 8 on any pin mismatch).
pub fn verify_oracle_lock_pins(lock_path: &Path) -> Result<OracleLockPinSummary, OracleRefusal> {
    let raw = fs::read_to_string(lock_path).map_err(|e| {
        OracleRefusal::oracle_unavailable(format!(
            "oracle lockfile `{}` unavailable before dispatch: {e}",
            lock_path.display()
        ))
    })?;
    let lock_digest = blake3_wire_digest(raw.as_bytes());
    let doc: toml::Value = toml::from_str(&raw).map_err(|e| {
        OracleRefusal::pin_or_feature_mismatch(format!(
            "malformed oracle lockfile `{}`: {e}",
            lock_path.display()
        ))
    })?;
    let packages = doc
        .get("package")
        .and_then(toml::Value::as_array)
        .ok_or_else(|| {
            OracleRefusal::pin_or_feature_mismatch("oracle Cargo.lock missing [[package]] array")
        })?;

    let mut fsci_versions = BTreeMap::new();
    let mut highs_ver = None;
    let mut highs_sys_ver = None;
    let mut blake3_ver = None;

    for pkg in packages {
        let Some(name) = pkg.get("name").and_then(toml::Value::as_str) else {
            continue;
        };
        let Some(ver) = pkg.get("version").and_then(toml::Value::as_str) else {
            continue;
        };
        if name.starts_with("fsci-") {
            if ver != PINNED_FSCI_VERSION {
                return Err(OracleRefusal::pin_or_feature_mismatch(format!(
                    "oracle lockfile pin mismatch for `{name}`: expected `{PINNED_FSCI_VERSION}`, observed `{ver}`"
                )));
            }
            fsci_versions.insert(name.to_string(), ver.to_string());
        } else if name == "highs" {
            if ver != PINNED_HIGHS_CRATE_VERSION {
                return Err(OracleRefusal::pin_or_feature_mismatch(format!(
                    "oracle lockfile pin mismatch for `highs`: expected `{PINNED_HIGHS_CRATE_VERSION}`, observed `{ver}`"
                )));
            }
            highs_ver = Some(ver.to_string());
        } else if name == "highs-sys" {
            if ver != PINNED_HIGHS_SYS_VERSION {
                return Err(OracleRefusal::pin_or_feature_mismatch(format!(
                    "oracle lockfile pin mismatch for `highs-sys`: expected `{PINNED_HIGHS_SYS_VERSION}`, observed `{ver}`"
                )));
            }
            highs_sys_ver = Some(ver.to_string());
        } else if name == "blake3" {
            blake3_ver = Some(ver.to_string());
        }
    }

    for req in ["fsci-stats", "fsci-opt", "fsci-linalg", "fsci-special"] {
        if !fsci_versions.contains_key(req) {
            return Err(OracleRefusal::pin_or_feature_mismatch(format!(
                "oracle Cargo.lock missing required pinned crate `{req}` = `{PINNED_FSCI_VERSION}`"
            )));
        }
    }
    let highs_version = highs_ver.ok_or_else(|| {
        OracleRefusal::pin_or_feature_mismatch("oracle Cargo.lock missing pinned `highs` crate")
    })?;
    let highs_sys_version = highs_sys_ver.ok_or_else(|| {
        OracleRefusal::pin_or_feature_mismatch("oracle Cargo.lock missing pinned `highs-sys` crate")
    })?;
    let blake3_version = blake3_ver.ok_or_else(|| {
        OracleRefusal::pin_or_feature_mismatch("oracle Cargo.lock missing pinned `blake3` crate")
    })?;

    Ok(OracleLockPinSummary {
        lock_digest,
        fsci_versions,
        highs_version,
        highs_sys_version,
        blake3_version,
    })
}

/// Convert a finite `f64` to its exact shortest lossless **plain (non-scientific)** decimal string
/// (directly parseable by `fquarry_verify::known_answers::int_num::ExactRat::parse`!).
pub fn f64_to_plain_decimal(value: f64) -> Result<String, OracleRefusal> {
    if !value.is_finite() {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "non-finite oracle f64 value `{value}`"
        )));
    }
    if value == 0.0 {
        return Ok("0".to_string());
    }
    let raw = value.to_string();
    let (neg, unsigned) = match raw.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, raw.as_str()),
    };
    let (mantissa, exp) = if let Some((m, e)) = unsigned.split_once(['e', 'E']) {
        let e_val: i32 = e.parse().map_err(|err| {
            OracleRefusal::oracle_mismatch(format!("invalid exponent in `{raw}`: {err}"))
        })?;
        (m, e_val)
    } else {
        (unsigned, 0)
    };
    let (int_part, frac_part) = match mantissa.split_once('.') {
        Some((i, f)) => (i, f),
        None => (mantissa, ""),
    };
    let mut digits = String::with_capacity(int_part.len() + frac_part.len());
    digits.push_str(int_part);
    digits.push_str(frac_part);
    let point_pos = int_part.len() as i32 + exp;

    let plain = if point_pos <= 0 {
        let zeros = "0".repeat((-point_pos) as usize);
        format!("0.{zeros}{digits}")
    } else if (point_pos as usize) >= digits.len() {
        let zeros = "0".repeat(point_pos as usize - digits.len());
        format!("{digits}{zeros}")
    } else {
        let idx = point_pos as usize;
        format!("{}.{}", &digits[..idx], &digits[idx..])
    };
    // Strip trailing fractional zeros cleanly while preserving integer value.
    let normalized = if let Some((ip, fp)) = plain.split_once('.') {
        let fp_trimmed = fp.trim_end_matches('0');
        let ip_trimmed = ip.trim_start_matches('0');
        let ip_final = if ip_trimmed.is_empty() {
            "0"
        } else {
            ip_trimmed
        };
        if fp_trimmed.is_empty() {
            ip_final.to_string()
        } else {
            format!("{ip_final}.{fp_trimmed}")
        }
    } else {
        let trimmed = plain.trim_start_matches('0');
        if trimmed.is_empty() {
            "0".to_string()
        } else {
            trimmed.to_string()
        }
    };
    if normalized == "0" {
        Ok("0".to_string())
    } else if neg {
        Ok(format!("-{normalized}"))
    } else {
        Ok(normalized)
    }
}

/// Round a finite `f64` half-to-even to `places` decimal places via exact decimal rounding of its
/// shortest lossless representation (matching `ExactRat::round_half_even_decimal`).
pub fn round_f64_half_even_decimal(value: f64, places: u32) -> Result<String, OracleRefusal> {
    let plain = f64_to_plain_decimal(value)?;
    round_plain_decimal_half_even(&plain, places as usize)
}

/// Exact decimal half-to-even rounding of a plain decimal string (no scientific notation).
pub fn round_plain_decimal_half_even(plain: &str, places: usize) -> Result<String, OracleRefusal> {
    let trimmed = plain.trim();
    let (neg, unsigned) = match trimmed.strip_prefix('-') {
        Some(rest) => (true, rest),
        None => (false, trimmed),
    };
    let (int_part, frac_part) = match unsigned.split_once('.') {
        Some((i, f)) => (i, f),
        None => (unsigned, ""),
    };
    if int_part.is_empty()
        || !int_part.bytes().all(|b| b.is_ascii_digit())
        || !frac_part.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "invalid plain decimal `{plain}`"
        )));
    }
    let mut digits: Vec<u8> = Vec::with_capacity(int_part.len() + places.max(frac_part.len()));
    for b in int_part.bytes() {
        digits.push(b - b'0');
    }
    let keep_len = int_part.len() + places;
    let mut frac_bytes = frac_part.as_bytes().to_vec();
    while frac_bytes.len() < places {
        frac_bytes.push(b'0');
    }
    for &b in &frac_bytes[..places] {
        digits.push(b - b'0');
    }
    let remainder = &frac_bytes[places..];
    let round_up = if remainder.is_empty() {
        false
    } else {
        let first = remainder[0] - b'0';
        if first > 5 {
            true
        } else if first < 5 {
            false
        } else {
            let any_nonzero_tail = remainder[1..].iter().any(|&b| b != b'0');
            if any_nonzero_tail {
                true
            } else {
                // Exact half: round to even last kept digit.
                digits.last().copied().unwrap_or(0) % 2 == 1
            }
        }
    };

    if round_up {
        let mut carry = 1u8;
        for d in digits.iter_mut().rev() {
            let sum = *d + carry;
            if sum >= 10 {
                *d = sum - 10;
                carry = 1;
            } else {
                *d = sum;
                carry = 0;
                break;
            }
        }
        if carry > 0 {
            digits.insert(0, carry);
        }
    }

    let split = digits.len() - places;
    debug_assert!(digits.len() >= keep_len);
    let all_zero = digits.iter().all(|&d| d == 0);
    let mut out = String::with_capacity(digits.len() + 2);
    if neg && !all_zero {
        out.push('-');
    }
    let mut int_start = 0usize;
    while int_start + 1 < split && digits[int_start] == 0 {
        int_start += 1;
    }
    for &d in &digits[int_start..split] {
        out.push((b'0' + d) as char);
    }
    if places > 0 {
        out.push('.');
        for &d in &digits[split..] {
            out.push((b'0' + d) as char);
        }
    }
    Ok(out)
}

/// Canonical JCS record hashed for a single `f64` oracle output (satisfies AC property `(c)`:
/// invariant under re-serialization and sensitive to any 1-ULP change via `value_f64_bits_hex`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CanonicalF64OracleValue {
    pub case_id: String,
    pub step_id: String,
    pub part: String,
    pub oracle_crate: String,
    pub oracle_version: String,
    pub value_decimal: String,
    pub value_f64_bits_hex: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub extra_f64_bits_hex: Option<BTreeMap<String, String>>,
}

/// Compute the canonical JCS bytes and BLAKE3 digest for a `CanonicalF64OracleValue`.
pub fn canonical_f64_output_digest(
    record: &CanonicalF64OracleValue,
) -> Result<(Vec<u8>, WireDigest), OracleRefusal> {
    let jcs = to_jcs_bytes(record, ORACLE_JCS_BUDGET)
        .map_err(|e| OracleRefusal::oracle_mismatch(format!("jcs encode oracle value: {e}")))?;
    let digest = blake3_wire_digest(&jcs);
    Ok((jcs, digest))
}

/// Format an `f64`'s IEEE-754 bit pattern as 16 lowercase hex digits.
pub fn f64_bits_hex(value: f64) -> String {
    format!("{:016x}", value.to_bits())
}

// ============================================================================
// Exact Rational Fixture Input Parsing (to f64 for Oracle Execution)
// ============================================================================

/// Parse `"num/den"`, plain decimal `"a.b"`, or integer `"k"` into `f64` for oracle inputs.
pub fn parse_rational_str_to_f64(s: &str) -> Result<f64, OracleRefusal> {
    let t = s.trim();
    if let Some((n_s, d_s)) = t.split_once('/') {
        let n: f64 = n_s.trim().parse().map_err(|e| {
            OracleRefusal::oracle_mismatch(format!("invalid rational num `{s}`: {e}"))
        })?;
        let d: f64 = d_s.trim().parse().map_err(|e| {
            OracleRefusal::oracle_mismatch(format!("invalid rational den `{s}`: {e}"))
        })?;
        if d == 0.0 || !n.is_finite() || !d.is_finite() {
            return Err(OracleRefusal::oracle_mismatch(format!(
                "invalid rational `{s}`"
            )));
        }
        Ok(n / d)
    } else {
        let v: f64 = t
            .parse()
            .map_err(|e| OracleRefusal::oracle_mismatch(format!("invalid number `{s}`: {e}")))?;
        if !v.is_finite() {
            return Err(OracleRefusal::oracle_mismatch(format!(
                "non-finite number `{s}`"
            )));
        }
        Ok(v)
    }
}

/// Parse BD-021.05 canonical wire ratio JSON `'{"num":"123","den":"45"}'` into `(f64, "123/45")`.
fn parse_wire_ratio_json(raw: &str) -> Result<(f64, String), OracleRefusal> {
    #[derive(Deserialize)]
    struct WireRat {
        num: String,
        den: String,
    }
    let wr: WireRat = serde_json::from_str(raw.trim()).map_err(|e| {
        OracleRefusal::oracle_mismatch(format!("invalid BD-021.05 wire ratio `{raw}`: {e}"))
    })?;
    let rat_str = format!("{}/{}", wr.num.trim(), wr.den.trim());
    let val = parse_rational_str_to_f64(&rat_str)?;
    Ok((val, rat_str))
}

fn parse_wire_ratio_array4(
    arr: &[toml::Value],
    label: &str,
) -> Result<([f64; 4], [String; 4]), OracleRefusal> {
    if arr.len() != 4 {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "expected 4 entries in `{label}`, found {}",
            arr.len()
        )));
    }
    let mut vals = [0.0f64; 4];
    let mut strs: [String; 4] = Default::default();
    for (i, item) in arr.iter().enumerate() {
        let s = item.as_str().ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!("expected string in `{label}[{i}]`"))
        })?;
        let (v, rs) = parse_wire_ratio_json(s)?;
        vals[i] = v;
        strs[i] = rs;
    }
    Ok((vals, strs))
}

// ============================================================================
// Part L — Owned Small LP (BD-021.05 Cases) vs Real HiGHS (`highs =2.4.0`)
// ============================================================================

/// Campaign LP problem inputs loaded directly from frozen `GATE-PLANT-01` fixtures.
#[derive(Clone, Debug)]
pub struct CampaignLpSpec {
    pub case_id: String,
    pub step_id: String,
    pub source_fixture: String,
    pub hours_limit: f64,
    pub feed_cost: f64,
    pub s1_feed_tph: f64,
    pub s2_feed_tph: f64,
    pub s1_prod_tph: [f64; 4],
    pub s2_prod_tph: [f64; 4],
    pub contributions: [f64; 4],
    pub overflow_costs: [f64; 4],
    pub caps: [f64; 4],
    pub expected_objective: f64,
    pub expected_objective_rat: String,
    pub expected_t1: f64,
    pub expected_t1_rat: String,
    pub expected_t2: f64,
    pub expected_t2_rat: String,
    pub expected_pi_h_unique: Option<(f64, String)>,
    pub expected_pi_h_degenerate_interval: Option<(f64, f64)>,
}

/// Load all 11 Part L LP specs directly from `crates/fquarry-verify/fixtures/known_answers/gate-plant-01/`.
pub fn load_part_l_lp_specs(
    plant_fixtures_dir: &Path,
) -> Result<Vec<CampaignLpSpec>, OracleRefusal> {
    let base_files = [
        ("L-A", "int-l-a", "lp-case-a.toml"),
        ("L-B", "int-l-b", "lp-case-b.toml"),
        ("L-C", "int-l-c", "lp-case-c.toml"),
        ("L-D", "int-l-d", "lp-case-d.toml"),
        ("L-E", "int-l-e", "lp-case-e.toml"),
    ];

    let mut specs = Vec::with_capacity(11);
    let mut case_d_doc: Option<toml::Value> = None;
    let mut case_e_doc: Option<toml::Value> = None;

    for (case_id, step_id, filename) in base_files {
        let path = plant_fixtures_dir.join(filename);
        let raw = fs::read_to_string(&path).map_err(|e| {
            OracleRefusal::oracle_unavailable(format!(
                "missing BD-021.05 LP fixture `{}`: {e}",
                path.display()
            ))
        })?;
        let doc: toml::Value = toml::from_str(&raw).map_err(|e| {
            OracleRefusal::oracle_mismatch(format!("invalid TOML `{}`: {e}", path.display()))
        })?;
        let spec = parse_base_lp_spec(case_id, step_id, filename, &doc)?;
        if case_id == "L-D" {
            case_d_doc = Some(doc);
        } else if case_id == "L-E" {
            case_e_doc = Some(doc);
        }
        specs.push(spec);
    }

    // Overflow mutations from Case D (`L-D0`, `L-D500`) and Case E (`L-E0`, `L-E500`).
    let d_doc = case_d_doc.as_ref().expect("L-D loaded");
    let e_doc = case_e_doc.as_ref().expect("L-E loaded");
    specs.push(parse_overflow_mutation_spec(
        "L-D0",
        "int-l-d0",
        "lp-case-d.toml",
        d_doc,
        "d_zero",
    )?);
    specs.push(parse_overflow_mutation_spec(
        "L-D500",
        "int-l-d500",
        "lp-case-d.toml",
        d_doc,
        "d_500",
    )?);
    specs.push(parse_overflow_mutation_spec(
        "L-E0",
        "int-l-e0",
        "lp-case-e.toml",
        e_doc,
        "d_zero",
    )?);
    specs.push(parse_overflow_mutation_spec(
        "L-E500",
        "int-l-e500",
        "lp-case-e.toml",
        e_doc,
        "d_500",
    )?);

    // Degenerate-dual one-sided perturbations from Case E (`L-E+` at H = 2001, `L-E-` at H = 1999).
    let base_e = parse_base_lp_spec("L-E", "int-l-e", "lp-case-e.toml", e_doc)?;
    let (pi_plus, _) = parse_wire_ratio_json(
        e_doc["expected"]["pi_h_plus_usd_per_h"]
            .as_str()
            .ok_or_else(|| OracleRefusal::oracle_mismatch("missing pi_h_plus_usd_per_h"))?,
    )?;
    let (pi_minus, _) = parse_wire_ratio_json(
        e_doc["expected"]["pi_h_minus_usd_per_h"]
            .as_str()
            .ok_or_else(|| OracleRefusal::oracle_mismatch("missing pi_h_minus_usd_per_h"))?,
    )?;

    let mut e_plus = base_e.clone();
    e_plus.case_id = "L-E+".to_string();
    e_plus.step_id = "int-l-e-plus".to_string();
    e_plus.hours_limit = base_e.hours_limit + 1.0;
    e_plus.expected_objective = base_e.expected_objective + pi_plus;
    e_plus.expected_objective_rat = format!("{}/1", (base_e.expected_objective + pi_plus) as i64);
    e_plus.expected_t1 = 2000.0;
    e_plus.expected_t1_rat = "2000/1".to_string();
    e_plus.expected_t2 = 0.0;
    e_plus.expected_t2_rat = "0/1".to_string();
    e_plus.expected_pi_h_unique = Some((0.0, "0/1".to_string()));
    e_plus.expected_pi_h_degenerate_interval = None;
    specs.push(e_plus);

    let mut e_minus = base_e.clone();
    e_minus.case_id = "L-E-".to_string();
    e_minus.step_id = "int-l-e-minus".to_string();
    e_minus.hours_limit = base_e.hours_limit - 1.0;
    e_minus.expected_objective = base_e.expected_objective - pi_minus;
    e_minus.expected_objective_rat = format!("{}/1", (base_e.expected_objective - pi_minus) as i64);
    e_minus.expected_t1 = 1999.0;
    e_minus.expected_t1_rat = "1999/1".to_string();
    e_minus.expected_t2 = 0.0;
    e_minus.expected_t2_rat = "0/1".to_string();
    e_minus.expected_pi_h_unique = Some((1950.0, "1950/1".to_string()));
    e_minus.expected_pi_h_degenerate_interval = None;
    specs.push(e_minus);

    Ok(specs)
}

fn req_toml_str<'a>(
    tbl: &'a toml::Value,
    section: &str,
    key: &str,
) -> Result<&'a str, OracleRefusal> {
    tbl.get(section)
        .and_then(|s| s.get(key))
        .and_then(toml::Value::as_str)
        .ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!("missing string `{section}.{key}` in fixture"))
        })
}

fn req_toml_array<'a>(
    tbl: &'a toml::Value,
    section: &str,
    key: &str,
) -> Result<&'a [toml::Value], OracleRefusal> {
    tbl.get(section)
        .and_then(|s| s.get(key))
        .and_then(toml::Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!("missing array `{section}.{key}` in fixture"))
        })
}

fn parse_base_lp_spec(
    case_id: &str,
    step_id: &str,
    source_fixture: &str,
    doc: &toml::Value,
) -> Result<CampaignLpSpec, OracleRefusal> {
    let (hours_limit, _) = parse_wire_ratio_json(req_toml_str(doc, "inputs", "hours_limit")?)?;
    let (feed_cost, _) =
        parse_wire_ratio_json(req_toml_str(doc, "inputs", "feed_cost_usd_per_st")?)?;
    let (s1_feed_tph, _) = parse_wire_ratio_json(req_toml_str(doc, "inputs", "s1_feed_tph")?)?;
    let (s2_feed_tph, _) = parse_wire_ratio_json(req_toml_str(doc, "inputs", "s2_feed_tph")?)?;
    let (s1_prod_tph, _) = parse_wire_ratio_array4(
        req_toml_array(doc, "inputs", "s1_product_tph")?,
        "s1_product_tph",
    )?;
    let (s2_prod_tph, _) = parse_wire_ratio_array4(
        req_toml_array(doc, "inputs", "s2_product_tph")?,
        "s2_product_tph",
    )?;
    let (contributions, _) = parse_wire_ratio_array4(
        req_toml_array(doc, "inputs", "contributions_usd_per_st")?,
        "contributions_usd_per_st",
    )?;
    let (overflow_costs, _) = parse_wire_ratio_array4(
        req_toml_array(doc, "inputs", "overflow_costs_usd_per_st")?,
        "overflow_costs_usd_per_st",
    )?;
    let (caps, _) =
        parse_wire_ratio_array4(req_toml_array(doc, "inputs", "caps_dry_st")?, "caps_dry_st")?;

    let (expected_objective, expected_objective_rat) =
        parse_wire_ratio_json(req_toml_str(doc, "expected", "objective_usd")?)?;
    let (expected_t1, expected_t1_rat) =
        parse_wire_ratio_json(req_toml_str(doc, "expected", "t1_hours")?)?;
    let (expected_t2, expected_t2_rat) =
        parse_wire_ratio_json(req_toml_str(doc, "expected", "t2_hours")?)?;
    let (pi_plus, pi_plus_rat) =
        parse_wire_ratio_json(req_toml_str(doc, "expected", "pi_h_plus_usd_per_h")?)?;
    let (pi_minus, _) =
        parse_wire_ratio_json(req_toml_str(doc, "expected", "pi_h_minus_usd_per_h")?)?;
    let is_deg = doc
        .get("expected")
        .and_then(|e| e.get("pi_h_is_degenerate"))
        .and_then(toml::Value::as_bool)
        .unwrap_or(false);

    let (expected_pi_h_unique, expected_pi_h_degenerate_interval) = if is_deg {
        (None, Some((pi_plus.min(pi_minus), pi_plus.max(pi_minus))))
    } else {
        (Some((pi_plus, pi_plus_rat)), None)
    };

    Ok(CampaignLpSpec {
        case_id: case_id.to_string(),
        step_id: step_id.to_string(),
        source_fixture: source_fixture.to_string(),
        hours_limit,
        feed_cost,
        s1_feed_tph,
        s2_feed_tph,
        s1_prod_tph,
        s2_prod_tph,
        contributions,
        overflow_costs,
        caps,
        expected_objective,
        expected_objective_rat,
        expected_t1,
        expected_t1_rat,
        expected_t2,
        expected_t2_rat,
        expected_pi_h_unique,
        expected_pi_h_degenerate_interval,
    })
}

fn parse_overflow_mutation_spec(
    case_id: &str,
    step_id: &str,
    source_fixture: &str,
    doc: &toml::Value,
    mutation_id: &str,
) -> Result<CampaignLpSpec, OracleRefusal> {
    let mut spec = parse_base_lp_spec(case_id, step_id, source_fixture, doc)?;
    let muts = doc
        .get("expected")
        .and_then(|e| e.get("overflow_mutations"))
        .and_then(toml::Value::as_array)
        .ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!(
                "missing expected.overflow_mutations in `{source_fixture}`"
            ))
        })?;
    let entry = muts
        .iter()
        .find(|m| m.get("mutation_id").and_then(toml::Value::as_str) == Some(mutation_id))
        .ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!(
                "missing overflow mutation `{mutation_id}` in `{source_fixture}`"
            ))
        })?;
    let d_str = entry
        .get("overflow_cost_usd_per_st")
        .and_then(toml::Value::as_str)
        .ok_or_else(|| OracleRefusal::oracle_mismatch("missing overflow_cost_usd_per_st"))?;
    let (d_val, _) = parse_wire_ratio_json(d_str)?;
    spec.overflow_costs = [d_val; 4];

    let (obj, obj_rat) = parse_wire_ratio_json(
        entry
            .get("objective_usd")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| OracleRefusal::oracle_mismatch("missing mutation objective_usd"))?,
    )?;
    let (t1, t1_rat) = parse_wire_ratio_json(
        entry
            .get("t1_hours")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| OracleRefusal::oracle_mismatch("missing mutation t1_hours"))?,
    )?;
    let (t2, t2_rat) = parse_wire_ratio_json(
        entry
            .get("t2_hours")
            .and_then(toml::Value::as_str)
            .ok_or_else(|| OracleRefusal::oracle_mismatch("missing mutation t2_hours"))?,
    )?;
    spec.expected_objective = obj;
    spec.expected_objective_rat = obj_rat;
    spec.expected_t1 = t1;
    spec.expected_t1_rat = t1_rat;
    spec.expected_t2 = t2;
    spec.expected_t2_rat = t2_rat;
    // Per BD-021.15 Part L comparison rule: unique duals compared on L-A..L-D; overflow mutations
    // check objective, primal hours, KKT primal/dual residuals, and complementarity gap <= 1e-7.
    spec.expected_pi_h_unique = None;
    spec.expected_pi_h_degenerate_interval = None;
    Ok(spec)
}

/// Raw HiGHS LP solve result and KKT residuals for one Part L case (all wire numbers encoded as
/// canonical plain decimal strings so `fquarry-wire` strict JCS accepts the report verbatim).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HighsLpCaseRecord {
    pub case_id: String,
    pub step_id: String,
    pub source_fixture: String,
    pub oracle_build: String,
    pub status: String,
    pub highs_objective_decimal: String,
    pub highs_objective_f64_bits_hex: String,
    pub owned_objective_rational: String,
    pub highs_t1_decimal: String,
    pub owned_t1_rational: String,
    pub highs_t2_decimal: String,
    pub owned_t2_rational: String,
    pub highs_pi_h_decimal: String,
    pub owned_pi_h_unique_rational: Option<String>,
    pub degenerate_dual_interval: Option<[String; 2]>,
    pub dual_check_passed: bool,
    pub primal_residual_decimal: String,
    pub dual_residual_decimal: String,
    pub complementarity_gap_decimal: String,
    pub objective_rel_err_decimal: String,
    pub primal_hours_abs_err_decimal: String,
    pub max_error_decimal: String,
    pub tolerance_decimal: String,
    pub passed: bool,
}

/// Complete Part L HiGHS differential report (`11` cases + degenerate one-sided check).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartLHighsReport {
    pub schema_version: String,
    pub gate_id: String,
    pub oracle_build: String,
    pub target_triple: String,
    pub runner_host: String,
    pub tolerance_decimal: String,
    pub case_count: usize,
    pub all_passed: bool,
    pub max_error_decimal: String,
    pub degenerate_le_one_sided_plus_diff_decimal: String,
    pub degenerate_le_one_sided_minus_diff_decimal: String,
    pub degenerate_le_one_sided_passed: bool,
    pub cases: Vec<HighsLpCaseRecord>,
    pub report_digest: WireDigest,
}

/// Solve a single `CampaignLpSpec` with real HiGHS (`highs =2.4.0`), compute exact KKT residuals
/// and complementarity gap, and check against BD-021.05's exact expected solution.
pub fn solve_campaign_lp_with_highs(
    spec: &CampaignLpSpec,
    objective_relative_perturbation: f64,
) -> Result<HighsLpCaseRecord, OracleRefusal> {
    // 10 nonnegative columns:
    //   0: t1 (-m * s1_feed), 1: t2 (-m * s2_feed),
    //   2..6: x0..x3 (+c_j), 6..10: w0..w3 (-d_j)
    let mut pb = RowProblem::default();
    let c = [
        -spec.feed_cost * spec.s1_feed_tph,
        -spec.feed_cost * spec.s2_feed_tph,
        spec.contributions[0],
        spec.contributions[1],
        spec.contributions[2],
        spec.contributions[3],
        -spec.overflow_costs[0],
        -spec.overflow_costs[1],
        -spec.overflow_costs[2],
        -spec.overflow_costs[3],
    ];
    let mut cols = Vec::with_capacity(10);
    for &cj in &c {
        cols.push(pb.add_column(cj, 0.0..));
    }

    // Row 0: t1 + t2 <= H
    pb.add_row(..=spec.hours_limit, [(cols[0], 1.0), (cols[1], 1.0)]);
    // Rows 1..5: x_j <= K_j
    for j in 0..4 {
        pb.add_row(..=spec.caps[j], [(cols[2 + j], 1.0)]);
    }
    // Rows 5..9: s1_j * t1 + s2_j * t2 - x_j - w_j = 0
    for j in 0..4 {
        pb.add_row(
            0.0..=0.0,
            [
                (cols[0], spec.s1_prod_tph[j]),
                (cols[1], spec.s2_prod_tph[j]),
                (cols[2 + j], -1.0),
                (cols[6 + j], -1.0),
            ],
        );
    }

    let mut model = pb.optimise(Sense::Maximise);
    model.make_quiet();
    model.set_option("threads", 1);
    model.set_option("primal_feasibility_tolerance", 1e-10);
    model.set_option("dual_feasibility_tolerance", 1e-10);
    let solved = model.solve();
    let status = solved.status();
    if status != HighsModelStatus::Optimal {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "HiGHS did not reach Optimal on `{}`: status={status:?}",
            spec.case_id
        )));
    }

    let sol = solved.get_solution();
    let x = sol.columns();
    let y = sol.dual_rows();
    if x.len() != 10 || y.len() != 9 {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "HiGHS unexpected solution dimensions on `{}`: cols={}, rows={}",
            spec.case_id,
            x.len(),
            y.len()
        )));
    }

    let raw_obj = solved.objective_value();
    let reported_obj = raw_obj * (1.0 + objective_relative_perturbation);
    let t1 = x[0];
    let t2 = x[1];

    // Check primal residuals independently from `x`:
    let mut primal_res = 0.0f64;
    for &xk in x {
        if xk < 0.0 {
            primal_res = primal_res.max(-xk);
        }
    }
    let h_viol = (t1 + t2) - spec.hours_limit;
    if h_viol > 0.0 {
        primal_res = primal_res.max(h_viol);
    }
    for j in 0..4 {
        let cap_viol = x[2 + j] - spec.caps[j];
        if cap_viol > 0.0 {
            primal_res = primal_res.max(cap_viol);
        }
        let bal_viol =
            (spec.s1_prod_tph[j] * t1 + spec.s2_prod_tph[j] * t2 - x[2 + j] - x[6 + j]).abs();
        primal_res = primal_res.max(bal_viol);
    }

    // Check dual feasibility and strong duality / complementarity gap independently from `y`.
    // For max c^T x s.t. A_le x <= b_le, A_eq x = 0, x >= 0:
    // Dual is min b_le^T y_le s.t. A^T y >= c, y_le >= 0.
    // HiGHS returns row duals `y` with `d(obj)/d(b_i) = y_i >= 0` for binding `<=` rows.
    let mut dual_res = 0.0f64;
    for &yi in &y[0..5] {
        if yi < 0.0 {
            dual_res = dual_res.max(-yi);
        }
    }
    // Compute A^T y for each of the 10 columns:
    let mut aty = [0.0f64; 10];
    aty[0] = y[0]
        + spec.s1_prod_tph[0] * y[5]
        + spec.s1_prod_tph[1] * y[6]
        + spec.s1_prod_tph[2] * y[7]
        + spec.s1_prod_tph[3] * y[8];
    aty[1] = y[0]
        + spec.s2_prod_tph[0] * y[5]
        + spec.s2_prod_tph[1] * y[6]
        + spec.s2_prod_tph[2] * y[7]
        + spec.s2_prod_tph[3] * y[8];
    for j in 0..4 {
        aty[2 + j] = y[1 + j] - y[5 + j];
        aty[6 + j] = -y[5 + j];
    }
    for k in 0..10 {
        let rc_viol = c[k] - aty[k];
        if rc_viol > 0.0 {
            dual_res = dual_res.max(rc_viol);
        }
    }

    // Complementarity / relative duality gap:
    let primal_obj_check: f64 = c.iter().zip(x.iter()).map(|(ck, xk)| ck * xk).sum();
    let dual_obj: f64 = spec.hours_limit * y[0]
        + spec.caps[0] * y[1]
        + spec.caps[1] * y[2]
        + spec.caps[2] * y[3]
        + spec.caps[3] * y[4];
    let scale = reported_obj.abs().max(primal_obj_check.abs()).max(1.0);
    let duality_gap = (reported_obj - dual_obj).abs() / scale;
    let mut slack_comp = ((spec.hours_limit - (t1 + t2)) * y[0]).abs() / scale;
    for j in 0..4 {
        let sc = ((spec.caps[j] - x[2 + j]) * y[1 + j]).abs() / scale;
        slack_comp = slack_comp.max(sc);
    }
    for k in 0..10 {
        let vc = (x[k] * (aty[k] - c[k])).abs() / scale;
        slack_comp = slack_comp.max(vc);
    }
    let complementarity_gap = duality_gap.max(slack_comp);

    let obj_scale = spec.expected_objective.abs().max(1.0);
    let objective_rel_err = (reported_obj - spec.expected_objective).abs() / obj_scale;
    let primal_hours_abs_err = (t1 - spec.expected_t1)
        .abs()
        .max((t2 - spec.expected_t2).abs());

    let pi_h = y[0];
    let (dual_check_passed, dual_err) = if let Some((exp_pi, _)) = &spec.expected_pi_h_unique {
        let err = (pi_h - *exp_pi).abs();
        (err <= PART_L_LP_TOLERANCE, err)
    } else if let Some((lo, hi)) = spec.expected_pi_h_degenerate_interval {
        // Degenerate L-E: HiGHS may report any dual in [0, 1950]; never assert a single value.
        let dist = if pi_h < lo {
            lo - pi_h
        } else if pi_h > hi {
            pi_h - hi
        } else {
            0.0
        };
        (dist <= PART_L_LP_TOLERANCE, dist)
    } else {
        (true, 0.0)
    };

    let max_error = primal_res
        .max(dual_res)
        .max(complementarity_gap)
        .max(objective_rel_err)
        .max(primal_hours_abs_err)
        .max(dual_err);
    let passed = primal_res <= PART_L_LP_TOLERANCE
        && dual_res <= PART_L_LP_TOLERANCE
        && complementarity_gap <= PART_L_LP_TOLERANCE
        && objective_rel_err <= PART_L_LP_TOLERANCE
        && primal_hours_abs_err <= PART_L_LP_TOLERANCE
        && dual_check_passed;

    let oracle_build = format!(
        "highs-crate={PINNED_HIGHS_CRATE_VERSION}+highs-sys={PINNED_HIGHS_SYS_VERSION}+HiGHS={PINNED_HIGHS_SOLVER_VERSION}"
    );
    Ok(HighsLpCaseRecord {
        case_id: spec.case_id.clone(),
        step_id: spec.step_id.clone(),
        source_fixture: spec.source_fixture.clone(),
        oracle_build,
        status: format!("{status:?}"),
        highs_objective_decimal: f64_to_plain_decimal(reported_obj)?,
        highs_objective_f64_bits_hex: f64_bits_hex(reported_obj),
        owned_objective_rational: spec.expected_objective_rat.clone(),
        highs_t1_decimal: f64_to_plain_decimal(t1)?,
        owned_t1_rational: spec.expected_t1_rat.clone(),
        highs_t2_decimal: f64_to_plain_decimal(t2)?,
        owned_t2_rational: spec.expected_t2_rat.clone(),
        highs_pi_h_decimal: f64_to_plain_decimal(pi_h)?,
        owned_pi_h_unique_rational: spec.expected_pi_h_unique.as_ref().map(|(_, r)| r.clone()),
        degenerate_dual_interval: spec
            .expected_pi_h_degenerate_interval
            .map(|(lo, hi)| [format!("{lo}"), format!("{hi}")]),
        dual_check_passed,
        primal_residual_decimal: f64_to_plain_decimal(primal_res)?,
        dual_residual_decimal: f64_to_plain_decimal(dual_res)?,
        complementarity_gap_decimal: f64_to_plain_decimal(complementarity_gap)?,
        objective_rel_err_decimal: f64_to_plain_decimal(objective_rel_err)?,
        primal_hours_abs_err_decimal: f64_to_plain_decimal(primal_hours_abs_err)?,
        max_error_decimal: f64_to_plain_decimal(max_error)?,
        tolerance_decimal: f64_to_plain_decimal(PART_L_LP_TOLERANCE)?,
        passed,
    })
}

/// Execute all 11 Part L LP cases against real HiGHS (`highs =2.4.0`) and fail closed on any
/// mismatch beyond `1e-7` (G-PLANT-2).
pub fn run_part_l_highs(
    plant_fixtures_dir: &Path,
    lock_path: Option<&Path>,
) -> Result<PartLHighsReport, OracleRefusal> {
    if let Some(lp) = lock_path {
        let _ = verify_oracle_lock_pins(lp)?;
    }
    let specs = load_part_l_lp_specs(plant_fixtures_dir)?;
    let runner_host = detect_runner_host()?;
    let target_triple = current_target_triple();
    let oracle_build = format!(
        "highs-crate={PINNED_HIGHS_CRATE_VERSION}+highs-sys={PINNED_HIGHS_SYS_VERSION}+HiGHS={PINNED_HIGHS_SOLVER_VERSION}"
    );

    let mut cases = Vec::with_capacity(specs.len());
    let mut max_err = 0.0f64;
    let mut all_passed = true;
    for spec in &specs {
        let rec = solve_campaign_lp_with_highs(spec, 0.0)?;
        let rec_max = parse_rational_str_to_f64(&rec.max_error_decimal)?;
        max_err = max_err.max(rec_max);
        if !rec.passed {
            all_passed = false;
        }
        cases.push(rec);
    }

    // Verify degenerate L-E one-sided directional duals directly from HiGHS objectives:
    //   V(2001) - V(2000) == 0,  V(2000) - V(1999) == 1950.
    let v_e = parse_rational_str_to_f64(&cases[4].highs_objective_decimal)?;
    let v_e_plus = parse_rational_str_to_f64(&cases[9].highs_objective_decimal)?;
    let v_e_minus = parse_rational_str_to_f64(&cases[10].highs_objective_decimal)?;
    let plus_diff = ((v_e_plus - v_e) - 0.0).abs();
    let minus_diff = ((v_e - v_e_minus) - 1950.0).abs();
    let one_sided_ok = plus_diff <= PART_L_LP_TOLERANCE && minus_diff <= PART_L_LP_TOLERANCE;
    max_err = max_err.max(plus_diff).max(minus_diff);
    if !one_sided_ok {
        all_passed = false;
    }

    let summary_payload = serde_json::json!({
        "schema_version": PART_L_REPORT_SCHEMA_V1,
        "gate_id": INT_NUM_001_GATE_ID,
        "oracle_build": &oracle_build,
        "target_triple": &target_triple,
        "runner_host": &runner_host,
        "case_count": cases.len(),
        "all_passed": all_passed,
        "cases": &cases,
    });
    let jcs = to_jcs_bytes(&summary_payload, ORACLE_JCS_BUDGET)
        .map_err(|e| OracleRefusal::oracle_mismatch(format!("jcs encode Part L: {e}")))?;
    let report_digest = blake3_wire_digest(&jcs);

    if !all_passed {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "Part L HiGHS oracle mismatch (max_error={max_err:.3e} > {PART_L_LP_TOLERANCE:.1e})"
        )));
    }

    Ok(PartLHighsReport {
        schema_version: PART_L_REPORT_SCHEMA_V1.to_string(),
        gate_id: INT_NUM_001_GATE_ID.to_string(),
        oracle_build,
        target_triple,
        runner_host,
        tolerance_decimal: f64_to_plain_decimal(PART_L_LP_TOLERANCE)?,
        case_count: cases.len(),
        all_passed,
        max_error_decimal: f64_to_plain_decimal(max_err)?,
        degenerate_le_one_sided_plus_diff_decimal: f64_to_plain_decimal(plus_diff)?,
        degenerate_le_one_sided_minus_diff_decimal: f64_to_plain_decimal(minus_diff)?,
        degenerate_le_one_sided_passed: one_sided_ok,
        cases,
        report_digest,
    })
}

/// Mutated control (`mut-lp-obj-shift-2e-7`): shifts L-B objective by `2e-7` relative and verifies
/// the Part L comparator catches it and returns `FQUARRY-REF-439` (exit 8).
pub fn run_mutated_lp_shift_control(
    plant_fixtures_dir: &Path,
) -> Result<OracleRefusal, OracleRefusal> {
    let specs = load_part_l_lp_specs(plant_fixtures_dir)?;
    let case_b = specs
        .iter()
        .find(|s| s.step_id == "int-l-b")
        .ok_or_else(|| OracleRefusal::roster_violation("missing int-l-b in Part L specs"))?;
    let mutated = solve_campaign_lp_with_highs(case_b, 2e-7)?;
    if mutated.passed {
        return Err(OracleRefusal::oracle_mismatch(
            "mut-lp-obj-shift-2e-7 unexpectedly passed tolerance check",
        ));
    }
    Ok(OracleRefusal::oracle_mismatch(format!(
        "mut-lp-obj-shift-2e-7 refused as expected: objective_rel_err={} > {}",
        mutated.objective_rel_err_decimal, mutated.tolerance_decimal
    )))
}

// ============================================================================
// Part H — 50 Frozen Cases x {1, 4, 16} Threads through Pinned `fsci-* =0.5.1`
// ============================================================================

/// Parsed `INT-NUM-001` verifier-side fixture (from `fixtures/known_answers/int-num-001/*.toml`)
/// used read-only by both Part H (`fsci-* =0.5.1`) and Parts Z–Q (live SciPy).
#[derive(Clone, Debug)]
pub struct IntNumFixtureSpec {
    pub part: String,
    pub case_id: String,
    pub step_id: String,
    pub comparison_class: String,
    pub kind: String,
    pub plan_printed: String,
    pub plan_places: u32,
    pub tolerance_str: String,
    pub tolerance_f64: f64,
    pub derivation_10dp: Option<String>,
    pub expected_cutoff: Option<u32>,
    pub fixture_digest: WireDigest,
    pub inputs: toml::value::Table,
}

/// Load a single verifier-side fixture TOML read-only.
pub fn load_int_num_fixture(
    int_fixtures_dir: &Path,
    step_id: &str,
) -> Result<IntNumFixtureSpec, OracleRefusal> {
    let path = int_fixtures_dir.join(format!("{step_id}.toml"));
    let raw = fs::read_to_string(&path).map_err(|e| {
        OracleRefusal::oracle_unavailable(format!(
            "missing INT-NUM-001 fixture `{}`: {e}",
            path.display()
        ))
    })?;
    let fixture_digest = blake3_wire_digest(raw.as_bytes());
    let doc: toml::Value = toml::from_str(&raw).map_err(|e| {
        OracleRefusal::oracle_mismatch(format!("invalid TOML `{}`: {e}", path.display()))
    })?;
    let get_top = |k: &str| -> Result<String, OracleRefusal> {
        doc.get(k)
            .and_then(toml::Value::as_str)
            .map(ToString::to_string)
            .ok_or_else(|| OracleRefusal::oracle_mismatch(format!("missing `{k}` in `{step_id}`")))
    };
    let inputs = doc
        .get("inputs")
        .and_then(toml::Value::as_table)
        .cloned()
        .ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!("missing [inputs] in `{step_id}`"))
        })?;
    let kind = inputs
        .get("kind")
        .and_then(toml::Value::as_str)
        .ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!("missing inputs.kind in `{step_id}`"))
        })?
        .to_string();
    let exp = doc
        .get("expected")
        .and_then(toml::Value::as_table)
        .ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!("missing [expected] in `{step_id}`"))
        })?;
    let plan_printed = exp
        .get("plan_printed")
        .and_then(toml::Value::as_str)
        .ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!("missing expected.plan_printed in `{step_id}`"))
        })?
        .to_string();
    let plan_places = exp
        .get("plan_places")
        .and_then(toml::Value::as_integer)
        .and_then(|v| u32::try_from(v).ok())
        .ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!("missing expected.plan_places in `{step_id}`"))
        })?;
    let tolerance_str = exp
        .get("tolerance")
        .and_then(toml::Value::as_str)
        .ok_or_else(|| {
            OracleRefusal::oracle_mismatch(format!("missing expected.tolerance in `{step_id}`"))
        })?
        .to_string();
    let tolerance_f64 = parse_rational_str_to_f64(&tolerance_str)?;
    let derivation_10dp = exp
        .get("derivation_10dp")
        .and_then(toml::Value::as_str)
        .map(ToString::to_string);
    let expected_cutoff = exp
        .get("cutoff")
        .and_then(toml::Value::as_integer)
        .and_then(|v| u32::try_from(v).ok());

    Ok(IntNumFixtureSpec {
        part: get_top("part")?,
        case_id: get_top("case_id")?,
        step_id: get_top("step_id")?,
        comparison_class: get_top("comparison_class")?,
        kind,
        plan_printed,
        plan_places,
        tolerance_str,
        tolerance_f64,
        derivation_10dp,
        expected_cutoff,
        fixture_digest,
        inputs,
    })
}

fn req_in_u64(inputs: &toml::value::Table, key: &str) -> Result<u64, OracleRefusal> {
    inputs
        .get(key)
        .and_then(toml::Value::as_integer)
        .and_then(|v| u64::try_from(v).ok())
        .ok_or_else(|| OracleRefusal::oracle_mismatch(format!("missing integer inputs.{key}")))
}

fn req_in_rat_f64(inputs: &toml::value::Table, key: &str) -> Result<f64, OracleRefusal> {
    let s = inputs
        .get(key)
        .and_then(toml::Value::as_str)
        .ok_or_else(|| OracleRefusal::oracle_mismatch(format!("missing string inputs.{key}")))?;
    parse_rational_str_to_f64(s)
}

fn req_in_bool(inputs: &toml::value::Table, key: &str) -> Result<bool, OracleRefusal> {
    inputs
        .get(key)
        .and_then(toml::Value::as_bool)
        .ok_or_else(|| OracleRefusal::oracle_mismatch(format!("missing bool inputs.{key}")))
}

/// Evaluate one Part L LP case through pinned `fsci-opt =0.5.1::linprog` (Part H).
fn eval_part_h_lp_fsci(
    spec: &CampaignLpSpec,
) -> Result<(CanonicalF64OracleValue, String, String), OracleRefusal> {
    // `fsci_opt::linprog` minimizes c^T x; negate profit objective.
    let c = vec![
        spec.feed_cost * spec.s1_feed_tph,
        spec.feed_cost * spec.s2_feed_tph,
        -spec.contributions[0],
        -spec.contributions[1],
        -spec.contributions[2],
        -spec.contributions[3],
        spec.overflow_costs[0],
        spec.overflow_costs[1],
        spec.overflow_costs[2],
        spec.overflow_costs[3],
    ];
    let mut a_ub = Vec::with_capacity(5);
    let mut b_ub = Vec::with_capacity(5);
    a_ub.push(vec![1.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
    b_ub.push(spec.hours_limit);
    for j in 0..4 {
        let mut row = vec![0.0; 10];
        row[2 + j] = 1.0;
        a_ub.push(row);
        b_ub.push(spec.caps[j]);
    }
    let mut a_eq = Vec::with_capacity(4);
    let mut b_eq = Vec::with_capacity(4);
    for j in 0..4 {
        let mut row = vec![0.0; 10];
        row[0] = spec.s1_prod_tph[j];
        row[1] = spec.s2_prod_tph[j];
        row[2 + j] = -1.0;
        row[6 + j] = -1.0;
        a_eq.push(row);
        b_eq.push(0.0);
    }
    let bounds: Vec<(Option<f64>, Option<f64>)> = vec![(Some(0.0), None); 10];
    let opts = LinprogOptions {
        method: LinprogMethod::HighsDs,
        maxiter: None,
        primal_feasibility_tolerance: 1e-9,
        dual_feasibility_tolerance: 1e-9,
        ipm_optimality_tolerance: 1e-10,
    };
    let res = linprog(&c, &a_ub, &b_ub, &a_eq, &b_eq, &bounds, opts).map_err(|e| {
        OracleRefusal::oracle_mismatch(format!(
            "fsci-opt::linprog error on `{}`: {e:?}",
            spec.case_id
        ))
    })?;
    if !res.success || res.status != 0 || res.x.len() != 10 {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "fsci-opt::linprog non-optimal on `{}`: status={} msg={}",
            spec.case_id, res.status, res.message
        )));
    }
    let max_obj = -res.fun;
    let obj_rel_err =
        (max_obj - spec.expected_objective).abs() / spec.expected_objective.abs().max(1.0);
    if obj_rel_err > PART_L_LP_TOLERANCE {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "fsci-opt::linprog objective drift on `{}`: got {max_obj}, expected {} (rel_err={obj_rel_err:.3e})",
            spec.case_id, spec.expected_objective
        )));
    }
    let mut extra = BTreeMap::new();
    extra.insert("t1_hours_bits".to_string(), f64_bits_hex(res.x[0]));
    extra.insert("t2_hours_bits".to_string(), f64_bits_hex(res.x[1]));
    let value_decimal = f64_to_plain_decimal(max_obj)?;
    let canon = CanonicalF64OracleValue {
        case_id: spec.case_id.clone(),
        step_id: spec.step_id.clone(),
        part: "L".to_string(),
        oracle_crate: "fsci-opt".to_string(),
        oracle_version: PINNED_FSCI_VERSION.to_string(),
        value_decimal,
        value_f64_bits_hex: f64_bits_hex(max_obj),
        extra_f64_bits_hex: Some(extra),
    };
    let plan_printed = round_f64_half_even_decimal(spec.expected_objective, 2)?;
    Ok((canon, plan_printed, "1/10000000".to_string()))
}

/// Evaluate one Parts Z–Q fixture case through pinned `fsci-stats =0.5.1` (Part H).
fn eval_part_h_stats_fsci(
    fix: &IntNumFixtureSpec,
) -> Result<(CanonicalF64OracleValue, String, String), OracleRefusal> {
    let val: f64 = match fix.kind.as_str() {
        "zero_failure_bound" => {
            let n = req_in_u64(&fix.inputs, "n")? as f64;
            let alpha = req_in_rat_f64(&fix.inputs, "alpha")?;
            BetaDist::new(1.0, n).ppf(1.0 - alpha)
        }
        "binomial_upper_tail" => {
            let n = req_in_u64(&fix.inputs, "n")?;
            let c = req_in_u64(&fix.inputs, "c")?;
            let p = req_in_rat_f64(&fix.inputs, "p")?;
            if c == 0 {
                1.0
            } else {
                Binomial::new(n, p).sf((c - 1) as i64)
            }
        }
        "nested_joint_tail" => {
            let n = req_in_u64(&fix.inputs, "n")?;
            let a_min = req_in_u64(&fix.inputs, "a_min")?;
            let w_min = req_in_u64(&fix.inputs, "w_min")?;
            let p_win = req_in_rat_f64(&fix.inputs, "p_win")?;
            let p_draw = req_in_rat_f64(&fix.inputs, "p_draw_active")?;
            let p_active = p_win + p_draw;
            let b_active = Binomial::new(n, p_active);
            let p_win_given_active = p_win / p_active;
            let mut sum = 0.0f64;
            for a in a_min..=n {
                let pa = b_active.pmf(a as i64);
                let pw = if w_min == 0 {
                    1.0
                } else {
                    Binomial::new(a, p_win_given_active).sf((w_min - 1) as i64)
                };
                sum += pa * pw;
            }
            sum
        }
        "binomial_cdf_power" => {
            let n = req_in_u64(&fix.inputs, "n")?;
            let c = req_in_u64(&fix.inputs, "c")?;
            let p = req_in_rat_f64(&fix.inputs, "p")?;
            let pw = req_in_u64(&fix.inputs, "panel_power")? as i32;
            Binomial::new(n, p).cdf(c as i64).powi(pw)
        }
        "complement_or_survival_power" => {
            let n = req_in_u64(&fix.inputs, "n")?;
            let p = req_in_rat_f64(&fix.inputs, "p")?;
            let complement = req_in_bool(&fix.inputs, "complement")?;
            let b = Binomial::new(n, p);
            if complement { b.sf(0) } else { b.pmf(0) }
        }
        "binomial_cutoff_search" => {
            let n = req_in_u64(&fix.inputs, "n")?;
            let p = req_in_rat_f64(&fix.inputs, "p")?;
            let alpha = req_in_rat_f64(&fix.inputs, "alpha")?;
            let b = Binomial::new(n, p);
            let mut best: Option<u64> = None;
            for a in 0..=n {
                if b.cdf(a as i64) <= alpha {
                    best = Some(a);
                } else {
                    break;
                }
            }
            best.ok_or_else(|| {
                OracleRefusal::oracle_mismatch(format!(
                    "fsci-stats cutoff search returned None on `{}`",
                    fix.case_id
                ))
            })? as f64
        }
        "binomial_cdf_exact" => {
            let n = req_in_u64(&fix.inputs, "n")?;
            let c = req_in_u64(&fix.inputs, "c")?;
            let p = req_in_rat_f64(&fix.inputs, "p")?;
            Binomial::new(n, p).cdf(c as i64)
        }
        "binomial_mixture_cdf_exact" => {
            let n = req_in_u64(&fix.inputs, "n")?;
            let c = req_in_u64(&fix.inputs, "c")?;
            let w1 = req_in_rat_f64(&fix.inputs, "w1")?;
            let p1 = req_in_rat_f64(&fix.inputs, "p1")?;
            let w2 = req_in_rat_f64(&fix.inputs, "w2")?;
            let p2 = req_in_rat_f64(&fix.inputs, "p2")?;
            let mix_p = w1 * p1 + w2 * p2;
            Binomial::new(n, mix_p).cdf(c as i64)
        }
        "chi2_df1_sf" => {
            let chi2 = req_in_rat_f64(&fix.inputs, "chi2")?;
            ChiSquared::new(1.0).sf(chi2)
        }
        "chi2_df2_sf" => {
            let chi2 = req_in_rat_f64(&fix.inputs, "chi2")?;
            ChiSquared::new(2.0).sf(chi2)
        }
        "normal_quantile" => {
            let p = req_in_rat_f64(&fix.inputs, "p")?;
            Normal::standard().ppf(p)
        }
        "normal_two_sided_power" => {
            let var_total = req_in_rat_f64(&fix.inputs, "var_total")?;
            let alpha = req_in_rat_f64(&fix.inputs, "alpha")?;
            let probe = req_in_rat_f64(&fix.inputs, "probe_bias")?;
            let norm = Normal::standard();
            let z = norm.ppf(1.0 - alpha / 2.0);
            let delta = probe / var_total.sqrt();
            norm.cdf(-z - delta) + norm.sf(z - delta)
        }
        other => {
            return Err(OracleRefusal::oracle_mismatch(format!(
                "unsupported Part H fixture kind `{other}`"
            )));
        }
    };

    let got_printed = round_f64_half_even_decimal(val, fix.plan_places)?;
    if got_printed != fix.plan_printed {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "fsci-stats value on `{}` rounded to `{got_printed}` != expected `{}`",
            fix.case_id, fix.plan_printed
        )));
    }
    let canon = CanonicalF64OracleValue {
        case_id: fix.case_id.clone(),
        step_id: fix.step_id.clone(),
        part: fix.part.clone(),
        oracle_crate: "fsci-stats".to_string(),
        oracle_version: PINNED_FSCI_VERSION.to_string(),
        value_decimal: f64_to_plain_decimal(val)?,
        value_f64_bits_hex: f64_bits_hex(val),
        extra_f64_bits_hex: None,
    };
    Ok((canon, fix.plan_printed.clone(), fix.tolerance_str.clone()))
}

/// Output of a single `RAYON_NUM_THREADS = T` worker pass over all 50 `H-RAYON` cases.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartHThreadPassOutput {
    pub requested_threads: usize,
    pub observed_rayon_threads: usize,
    pub target_triple: String,
    pub runner_host: String,
    pub fsci_version: String,
    pub fsci_commit: String,
    pub cases: Vec<PartHSingleCaseOutput>,
}

/// Single `(case, threads)` canonical output digest from `fsci-* =0.5.1`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartHSingleCaseOutput {
    pub case_id: String,
    pub step_id: String,
    pub part: String,
    pub fsci_crate: String,
    pub value_decimal: String,
    pub value_f64_bits_hex: String,
    pub plan_printed: String,
    pub tolerance: String,
    pub output_digest: WireDigest,
}

/// Run a single thread-count pass over all 50 frozen `H-RAYON` cases in the current process.
///
/// Callers invoking multiple thread counts (`1, 4, 16`) MUST spawn one fresh child process per
/// thread count with `RAYON_NUM_THREADS=<T>` set before startup so Rayon's global thread pool
/// initializes with the requested thread count.
pub fn run_part_h_worker_pass(
    requested_threads: usize,
    int_fixtures_dir: &Path,
    plant_fixtures_dir: &Path,
) -> Result<PartHThreadPassOutput, OracleRefusal> {
    if !H_RAYON_THREAD_COUNTS.contains(&requested_threads) {
        return Err(OracleRefusal::roster_violation(format!(
            "unsupported H-RAYON thread count `{requested_threads}` (expected 1, 4, or 16)"
        )));
    }
    let observed_rayon_threads = rayon::current_num_threads();
    if observed_rayon_threads != requested_threads {
        return Err(OracleRefusal::pin_or_feature_mismatch(format!(
            "RAYON_NUM_THREADS mismatch: requested {requested_threads}, rayon::current_num_threads() observed {observed_rayon_threads}"
        )));
    }
    let lp_specs = load_part_l_lp_specs(plant_fixtures_dir)?;
    let lp_map: BTreeMap<&str, &CampaignLpSpec> =
        lp_specs.iter().map(|s| (s.step_id.as_str(), s)).collect();

    let mut cases = Vec::with_capacity(H_RAYON_ROSTER_STEP_IDS.len());
    for step_id in H_RAYON_ROSTER_STEP_IDS {
        let (canon, plan_printed, tolerance) = if let Some(lp) = lp_map.get(step_id) {
            eval_part_h_lp_fsci(lp)?
        } else {
            let fix = load_int_num_fixture(int_fixtures_dir, step_id)?;
            eval_part_h_stats_fsci(&fix)?
        };
        let (_, output_digest) = canonical_f64_output_digest(&canon)?;
        cases.push(PartHSingleCaseOutput {
            case_id: canon.case_id,
            step_id: canon.step_id,
            part: canon.part,
            fsci_crate: canon.oracle_crate,
            value_decimal: canon.value_decimal,
            value_f64_bits_hex: canon.value_f64_bits_hex,
            plan_printed,
            tolerance,
            output_digest,
        });
    }
    Ok(PartHThreadPassOutput {
        requested_threads,
        observed_rayon_threads,
        target_triple: current_target_triple(),
        runner_host: detect_runner_host()?,
        fsci_version: PINNED_FSCI_VERSION.to_string(),
        fsci_commit: PINNED_FSCI_COMMIT.to_string(),
        cases,
    })
}

/// Per-case BLAKE3 triple across `RAYON_NUM_THREADS` = `1, 4, 16`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartHTripleRecord {
    pub case_id: String,
    pub step_id: String,
    pub part: String,
    pub fsci_crate: String,
    pub plan_printed: String,
    pub tolerance: String,
    pub value_decimal: String,
    pub value_f64_bits_hex: String,
    pub thread_1_digest: WireDigest,
    pub thread_4_digest: WireDigest,
    pub thread_16_digest: WireDigest,
    pub triples_match: bool,
}

/// Complete Part H report (50 frozen cases x 3 thread counts = 150 canonical outputs).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PartHReport {
    pub schema_version: String,
    pub gate_id: String,
    pub oracle_build: String,
    pub fsci_version: String,
    pub fsci_commit: String,
    pub target_triple: String,
    pub runner_host: String,
    pub case_count: usize,
    pub outputs_per_oracle_build: usize,
    pub observed_threads: [usize; 3],
    pub matching_triples: usize,
    pub bitwise_thread_parity: bool,
    pub disposition: String,
    pub cases: Vec<PartHTripleRecord>,
    pub roster_digest: WireDigest,
}

/// Assemble and verify a `PartHReport` from three isolated thread-count passes (`1, 4, 16`).
pub fn assemble_part_h_report(
    pass_1: &PartHThreadPassOutput,
    pass_4: &PartHThreadPassOutput,
    pass_16: &PartHThreadPassOutput,
) -> Result<PartHReport, OracleRefusal> {
    if pass_1.cases.len() != H_RAYON_ROSTER_STEP_IDS.len()
        || pass_4.cases.len() != H_RAYON_ROSTER_STEP_IDS.len()
        || pass_16.cases.len() != H_RAYON_ROSTER_STEP_IDS.len()
    {
        return Err(OracleRefusal::roster_violation(format!(
            "Part H expected {} cases per pass, got ({}, {}, {})",
            H_RAYON_ROSTER_STEP_IDS.len(),
            pass_1.cases.len(),
            pass_4.cases.len(),
            pass_16.cases.len()
        )));
    }
    let mut cases = Vec::with_capacity(H_RAYON_ROSTER_STEP_IDS.len());
    let mut matching_triples = 0usize;
    let mut seen = BTreeSet::new();

    for ((c1, c4), c16) in pass_1
        .cases
        .iter()
        .zip(pass_4.cases.iter())
        .zip(pass_16.cases.iter())
    {
        if c1.step_id != c4.step_id || c1.step_id != c16.step_id {
            return Err(OracleRefusal::roster_violation(format!(
                "Part H step alignment mismatch: ({}, {}, {})",
                c1.step_id, c4.step_id, c16.step_id
            )));
        }
        if !seen.insert(c1.step_id.clone()) {
            return Err(OracleRefusal::roster_violation(format!(
                "duplicate Part H step `{}`",
                c1.step_id
            )));
        }
        let triples_match =
            c1.output_digest == c4.output_digest && c1.output_digest == c16.output_digest;
        if triples_match {
            matching_triples += 1;
        }
        cases.push(PartHTripleRecord {
            case_id: c1.case_id.clone(),
            step_id: c1.step_id.clone(),
            part: c1.part.clone(),
            fsci_crate: c1.fsci_crate.clone(),
            plan_printed: c1.plan_printed.clone(),
            tolerance: c1.tolerance.clone(),
            value_decimal: c1.value_decimal.clone(),
            value_f64_bits_hex: c1.value_f64_bits_hex.clone(),
            thread_1_digest: c1.output_digest.clone(),
            thread_4_digest: c4.output_digest.clone(),
            thread_16_digest: c16.output_digest.clone(),
            triples_match,
        });
    }

    let bitwise_thread_parity = matching_triples == H_RAYON_ROSTER_STEP_IDS.len();
    let disposition = if bitwise_thread_parity {
        "BitwiseThreadParityConfirmed".to_string()
    } else {
        "NarrowFallbackSerialOrFixedThread(failed_parity_verdict_kept=true,narrowed_to_threads=1,claims_thread_parity=false,claims_parallel_admission=false)".to_string()
    };
    let oracle_build = format!("frankenscipy={PINNED_FSCI_VERSION}@{PINNED_FSCI_COMMIT}");
    let roster_jcs = to_jcs_bytes(&cases, ORACLE_JCS_BUDGET)
        .map_err(|e| OracleRefusal::oracle_mismatch(format!("jcs encode Part H roster: {e}")))?;
    let roster_digest = blake3_wire_digest(&roster_jcs);

    Ok(PartHReport {
        schema_version: PART_H_REPORT_SCHEMA_V1.to_string(),
        gate_id: INT_NUM_001_GATE_ID.to_string(),
        oracle_build,
        fsci_version: PINNED_FSCI_VERSION.to_string(),
        fsci_commit: PINNED_FSCI_COMMIT.to_string(),
        target_triple: pass_1.target_triple.clone(),
        runner_host: pass_1.runner_host.clone(),
        case_count: cases.len(),
        outputs_per_oracle_build: cases.len() * H_RAYON_THREAD_COUNTS.len(),
        observed_threads: [
            pass_1.observed_rayon_threads,
            pass_4.observed_rayon_threads,
            pass_16.observed_rayon_threads,
        ],
        matching_triples,
        bitwise_thread_parity,
        disposition,
        cases,
        roster_digest,
    })
}

/// Run Part H across `RAYON_NUM_THREADS` = `1, 4, 16` by spawning isolated child invocations of
/// `worker_bin` (`fquarry-oracles part-h-worker`).
pub fn run_part_h_subprocess(
    worker_bin: &Path,
    int_fixtures_dir: &Path,
    plant_fixtures_dir: &Path,
    lock_path: Option<&Path>,
) -> Result<PartHReport, OracleRefusal> {
    if let Some(lp) = lock_path {
        let _ = verify_oracle_lock_pins(lp)?;
    }
    let mut passes = Vec::with_capacity(3);
    for threads in H_RAYON_THREAD_COUNTS {
        let out = Command::new(worker_bin)
            .env("RAYON_NUM_THREADS", threads.to_string())
            .arg("part-h-worker")
            .arg("--threads")
            .arg(threads.to_string())
            .arg("--int-fixtures")
            .arg(int_fixtures_dir)
            .arg("--plant-fixtures")
            .arg(plant_fixtures_dir)
            .output()
            .map_err(|e| {
                OracleRefusal::oracle_unavailable(format!(
                    "failed to spawn Part H worker `{}` (threads={threads}): {e}",
                    worker_bin.display()
                ))
            })?;
        if !out.status.success() {
            let stderr = String::from_utf8_lossy(&out.stderr);
            return Err(OracleRefusal::oracle_mismatch(format!(
                "Part H worker failed at RAYON_NUM_THREADS={threads} (exit {:?}): {stderr}",
                out.status.code()
            )));
        }
        let pass: PartHThreadPassOutput = serde_json::from_slice(&out.stdout).map_err(|e| {
            OracleRefusal::oracle_mismatch(format!(
                "invalid Part H worker JSON at RAYON_NUM_THREADS={threads}: {e}"
            ))
        })?;
        passes.push(pass);
    }
    assemble_part_h_report(&passes[0], &passes[1], &passes[2])
}

/// Render `h-rayon-roster.toml` from a `PartHReport` (§35.7 DESIGN).
pub fn render_h_rayon_roster_toml(report: &PartHReport) -> String {
    let mut out = String::new();
    out.push_str(
        "# INT-NUM-001 Part H frozen 50-case H-RAYON roster (BD-021.15 / fq-qe9, §35.7, B1:374).\n",
    );
    out.push_str("# Generated by fquarry-oracles from pinned frankenscipy =0.5.1 (3056a0dbf7649af593e1787547837eae1bd00edd).\n\n");
    out.push_str(&format!(
        "schema_version = \"{}\"\n",
        H_RAYON_ROSTER_SCHEMA_V1
    ));
    out.push_str(&format!("gate_id = \"{}\"\n", report.gate_id));
    out.push_str("synthetic = true\n");
    out.push_str(&format!("oracle_build = \"{}\"\n", report.oracle_build));
    out.push_str(&format!("fsci_version = \"{}\"\n", report.fsci_version));
    out.push_str(&format!("fsci_commit = \"{}\"\n", report.fsci_commit));
    out.push_str(&format!("target_triple = \"{}\"\n", report.target_triple));
    out.push_str(&format!("runner_host = \"{}\"\n", report.runner_host));
    out.push_str(&format!("case_count = {}\n", report.case_count));
    out.push_str(&format!(
        "outputs_per_oracle_build = {}\n",
        report.outputs_per_oracle_build
    ));
    out.push_str(&format!(
        "observed_threads = [{}, {}, {}]\n",
        report.observed_threads[0], report.observed_threads[1], report.observed_threads[2]
    ));
    out.push_str(&format!("matching_triples = {}\n", report.matching_triples));
    out.push_str(&format!(
        "bitwise_thread_parity = {}\n",
        report.bitwise_thread_parity
    ));
    out.push_str(&format!("disposition = \"{}\"\n", report.disposition));
    out.push_str(&format!(
        "roster_digest = \"{}\"\n",
        report.roster_digest.as_str()
    ));

    for c in &report.cases {
        out.push_str("\n[[cases]]\n");
        out.push_str(&format!("case_id = \"{}\"\n", c.case_id));
        out.push_str(&format!("step_id = \"{}\"\n", c.step_id));
        out.push_str(&format!("part = \"{}\"\n", c.part));
        out.push_str(&format!("fsci_crate = \"{}\"\n", c.fsci_crate));
        out.push_str(&format!("plan_printed = \"{}\"\n", c.plan_printed));
        out.push_str(&format!("tolerance = \"{}\"\n", c.tolerance));
        out.push_str(&format!("value_decimal = \"{}\"\n", c.value_decimal));
        out.push_str(&format!(
            "value_f64_bits_hex = \"{}\"\n",
            c.value_f64_bits_hex
        ));
        out.push_str(&format!(
            "thread_1_digest = \"{}\"\n",
            c.thread_1_digest.as_str()
        ));
        out.push_str(&format!(
            "thread_4_digest = \"{}\"\n",
            c.thread_4_digest.as_str()
        ));
        out.push_str(&format!(
            "thread_16_digest = \"{}\"\n",
            c.thread_16_digest.as_str()
        ));
        out.push_str(&format!("triples_match = {}\n", c.triples_match));
    }
    out
}

/// Strictly parse and validate an `h-rayon-roster.toml` file (50 cases, no duplicates).
pub fn parse_h_rayon_roster_toml(raw: &str) -> Result<Vec<PartHTripleRecord>, OracleRefusal> {
    #[derive(Deserialize)]
    struct RosterDoc {
        schema_version: String,
        gate_id: String,
        case_count: usize,
        cases: Vec<PartHTripleRecord>,
    }
    let doc: RosterDoc = toml::from_str(raw)
        .map_err(|e| OracleRefusal::oracle_mismatch(format!("invalid h-rayon-roster.toml: {e}")))?;
    if doc.schema_version != H_RAYON_ROSTER_SCHEMA_V1 {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "unexpected h-rayon-roster schema `{}`",
            doc.schema_version
        )));
    }
    if doc.gate_id != INT_NUM_001_GATE_ID {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "unexpected h-rayon-roster gate_id `{}`",
            doc.gate_id
        )));
    }
    if doc.case_count != H_RAYON_ROSTER_STEP_IDS.len()
        || doc.cases.len() != H_RAYON_ROSTER_STEP_IDS.len()
    {
        return Err(OracleRefusal::roster_violation(format!(
            "h-rayon-roster expected {} cases, found {} (header {})",
            H_RAYON_ROSTER_STEP_IDS.len(),
            doc.cases.len(),
            doc.case_count
        )));
    }
    let mut seen = BTreeSet::new();
    for (idx, c) in doc.cases.iter().enumerate() {
        if c.step_id != H_RAYON_ROSTER_STEP_IDS[idx] {
            return Err(OracleRefusal::roster_violation(format!(
                "h-rayon-roster step mismatch at index {idx}: got `{}`, expected `{}`",
                c.step_id, H_RAYON_ROSTER_STEP_IDS[idx]
            )));
        }
        if !seen.insert(c.step_id.as_str()) {
            return Err(OracleRefusal::roster_violation(format!(
                "duplicate step `{}` in h-rayon-roster.toml",
                c.step_id
            )));
        }
    }
    Ok(doc.cases)
}

/// Mutated control (`mut-h-rayon-t16-digest`): mutates one thread-16 digest on `int-t-01` and
/// verifies `assemble_part_h_report` refuses bitwise thread parity (`FQUARRY-REF-439`, exit 8).
pub fn run_mutated_part_h_t16_control(
    report: &PartHReport,
) -> Result<OracleRefusal, OracleRefusal> {
    let mut pass_1_cases = Vec::with_capacity(report.cases.len());
    let mut pass_4_cases = Vec::with_capacity(report.cases.len());
    let mut pass_16_cases = Vec::with_capacity(report.cases.len());
    let mutated_digest = blake3_wire_digest(b"int-num-001:mutated-thread-16-digest");

    for c in &report.cases {
        let base = PartHSingleCaseOutput {
            case_id: c.case_id.clone(),
            step_id: c.step_id.clone(),
            part: c.part.clone(),
            fsci_crate: c.fsci_crate.clone(),
            value_decimal: c.value_decimal.clone(),
            value_f64_bits_hex: c.value_f64_bits_hex.clone(),
            plan_printed: c.plan_printed.clone(),
            tolerance: c.tolerance.clone(),
            output_digest: c.thread_1_digest.clone(),
        };
        pass_1_cases.push(base.clone());
        let mut c4 = base.clone();
        c4.output_digest = c.thread_4_digest.clone();
        pass_4_cases.push(c4);
        let mut c16 = base;
        c16.output_digest = if c.step_id == "int-t-01" {
            mutated_digest.clone()
        } else {
            c.thread_16_digest.clone()
        };
        pass_16_cases.push(c16);
    }

    let make_pass = |t: usize, cases: Vec<PartHSingleCaseOutput>| PartHThreadPassOutput {
        requested_threads: t,
        observed_rayon_threads: t,
        target_triple: report.target_triple.clone(),
        runner_host: report.runner_host.clone(),
        fsci_version: report.fsci_version.clone(),
        fsci_commit: report.fsci_commit.clone(),
        cases,
    };
    let mutated = assemble_part_h_report(
        &make_pass(1, pass_1_cases),
        &make_pass(4, pass_4_cases),
        &make_pass(16, pass_16_cases),
    )?;
    if mutated.bitwise_thread_parity || mutated.matching_triples != 49 {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "mut-h-rayon-t16-digest failed to detect divergence: matching_triples={}",
            mutated.matching_triples
        )));
    }
    Ok(OracleRefusal::oracle_mismatch(format!(
        "mut-h-rayon-t16-digest detected thread-16 divergence as expected (matching_triples={}/50, disposition={})",
        mutated.matching_triples, mutated.disposition
    )))
}

// ============================================================================
// Parts Z–Q — Live SciPy Differential Oracle (`scipy.stats`, else REF-531 exit 4)
// ============================================================================

/// Embedded read-only Python evaluator invoking live `scipy.stats` (never substitutes values).
const SCIPY_EVALUATOR_PY: &str = r#"
import json, math, platform, socket, sys

try:
    import numpy as np
    import scipy
    from scipy import stats
except Exception as exc:
    sys.stderr.write(f"SCIPY_UNAVAILABLE: {exc}\n")
    sys.exit(4)

def parse_rat(s):
    s = str(s).strip()
    if "/" in s:
        a, b = s.split("/", 1)
        return float(int(a)) / float(int(b))
    return float(s)

payload = json.load(sys.stdin)
results = []

for item in payload["cases"]:
    step_id = item["step_id"]
    kind = item["kind"]
    inp = item["inputs"]
    if kind == "zero_failure_bound":
        n = float(inp["n"])
        alpha = parse_rat(inp["alpha"])
        val = float(stats.beta.ppf(1.0 - alpha, 1.0, n))
    elif kind == "binomial_upper_tail":
        n = int(inp["n"])
        c = int(inp["c"])
        p = parse_rat(inp["p"])
        val = 1.0 if c == 0 else float(stats.binom.sf(c - 1, n, p))
    elif kind == "nested_joint_tail":
        n = int(inp["n"])
        a_min = int(inp["a_min"])
        w_min = int(inp["w_min"])
        p_win = parse_rat(inp["p_win"])
        p_draw = parse_rat(inp["p_draw_active"])
        p_active = p_win + p_draw
        p_cond = p_win / p_active
        total = 0.0
        for a in range(a_min, n + 1):
            pa = float(stats.binom.pmf(a, n, p_active))
            pw = 1.0 if w_min == 0 else float(stats.binom.sf(w_min - 1, a, p_cond))
            total += pa * pw
        val = float(total)
    elif kind == "binomial_cdf_power":
        n = int(inp["n"])
        c = int(inp["c"])
        p = parse_rat(inp["p"])
        pw = int(inp["panel_power"])
        val = float(stats.binom.cdf(c, n, p) ** pw)
    elif kind == "complement_or_survival_power":
        n = int(inp["n"])
        p = parse_rat(inp["p"])
        comp = bool(inp["complement"])
        val = float(stats.binom.sf(0, n, p)) if comp else float(stats.binom.pmf(0, n, p))
    elif kind == "binomial_cutoff_search":
        n = int(inp["n"])
        p = parse_rat(inp["p"])
        alpha = parse_rat(inp["alpha"])
        best = None
        for a in range(0, n + 1):
            if float(stats.binom.cdf(a, n, p)) <= alpha:
                best = a
            else:
                break
        if best is None:
            sys.stderr.write(f"SCIPY_EVAL_ERROR: cutoff None for {step_id}\n")
            sys.exit(8)
        val = float(best)
    elif kind == "binomial_cdf_exact":
        n = int(inp["n"])
        c = int(inp["c"])
        p = parse_rat(inp["p"])
        val = float(stats.binom.cdf(c, n, p))
    elif kind == "binomial_mixture_cdf_exact":
        n = int(inp["n"])
        c = int(inp["c"])
        w1 = parse_rat(inp["w1"])
        p1 = parse_rat(inp["p1"])
        w2 = parse_rat(inp["w2"])
        p2 = parse_rat(inp["p2"])
        val = float(stats.binom.cdf(c, n, w1 * p1 + w2 * p2))
    elif kind == "chi2_df1_sf":
        chi2 = parse_rat(inp["chi2"])
        val = float(stats.chi2.sf(chi2, df=1))
    elif kind == "chi2_df2_sf":
        chi2 = parse_rat(inp["chi2"])
        val = float(stats.chi2.sf(chi2, df=2))
    elif kind == "normal_quantile":
        p = parse_rat(inp["p"])
        val = float(stats.norm.ppf(p))
    elif kind == "normal_two_sided_power":
        var_total = parse_rat(inp["var_total"])
        alpha = parse_rat(inp["alpha"])
        probe = parse_rat(inp["probe_bias"])
        z = float(stats.norm.ppf(1.0 - alpha / 2.0))
        d = probe / math.sqrt(var_total)
        val = float(stats.norm.cdf(-z - d) + stats.norm.sf(z - d))
    else:
        sys.stderr.write(f"SCIPY_EVAL_ERROR: unknown kind {kind}\n")
        sys.exit(8)
    results.append({"step_id": step_id, "value": val})

out = {
    "scipy_version": scipy.__version__,
    "numpy_version": np.__version__,
    "python_version": platform.python_version(),
    "hostname": socket.gethostname(),
    "results": results,
}
json.dump(out, sys.stdout)
"#;

/// Single Parts Z–Q live SciPy comparison record (all wire numbers encoded as canonical plain
/// decimal strings so `fquarry-wire` strict JCS accepts the report verbatim and feeds directly
/// into `fquarry_verify::known_answers::int_num::ExactRat::parse` / `compare_within_tolerance`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScipyCaseRecord {
    pub case_id: String,
    pub step_id: String,
    pub part: String,
    pub oracle_build: String,
    pub candidate_decimal: String,
    pub candidate_f64_bits_hex: String,
    pub candidate_printed: String,
    pub plan_printed: String,
    pub plan_places: u32,
    pub tolerance_rational: String,
    pub tolerance_decimal: String,
    pub residual_decimal: String,
    pub within_tolerance: bool,
    pub rounds_to_plan_printed: bool,
    pub output_digest: WireDigest,
}

/// Complete Parts Z–Q live SciPy differential report (52 SciPy-checked cases; `int-r-00` owned-only).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScipyDiffReport {
    pub schema_version: String,
    pub gate_id: String,
    pub oracle_build: String,
    pub scipy_version: String,
    pub numpy_version: String,
    pub python_version: String,
    pub target_triple: String,
    pub runner_host: String,
    pub case_count: usize,
    pub owned_only_excluded: Vec<String>,
    pub all_passed: bool,
    pub max_error_decimal: String,
    pub cases: Vec<ScipyCaseRecord>,
    pub report_digest: WireDigest,
}

/// Run all 52 Parts Z–Q cases against live `python3` + `scipy.stats`.
///
/// - Unavailable Python or missing `scipy` refuses `FQUARRY-REF-531` (exit 4) before dispatch
///   (never substitutes a value).
/// - Mismatch against `required_scipy_version` refuses `FQUARRY-REF-530` (exit 8).
/// - Value exceeding registered tolerance or rounding differently from `plan_printed` refuses
///   `FQUARRY-REF-439` (exit 8).
pub fn run_scipy_diff(
    int_fixtures_dir: &Path,
    python_bin: Option<&str>,
    required_scipy_version: Option<&str>,
) -> Result<ScipyDiffReport, OracleRefusal> {
    let py = python_bin
        .map(ToString::to_string)
        .or_else(|| std::env::var("FQUARRY_SCIPY_PYTHON").ok())
        .unwrap_or_else(|| "python3".to_string());

    let mut specs = Vec::with_capacity(SCIPY_STEP_IDS.len());
    let mut py_cases = Vec::with_capacity(SCIPY_STEP_IDS.len());
    for step_id in SCIPY_STEP_IDS {
        let spec = load_int_num_fixture(int_fixtures_dir, step_id)?;
        let inputs_json = serde_json::to_value(&spec.inputs).map_err(|e| {
            OracleRefusal::oracle_mismatch(format!("serialize inputs for `{step_id}`: {e}"))
        })?;
        py_cases.push(serde_json::json!({
            "step_id": spec.step_id,
            "kind": spec.kind,
            "inputs": inputs_json,
        }));
        specs.push(spec);
    }

    let req_bytes = serde_json::to_vec(&serde_json::json!({ "cases": py_cases }))
        .map_err(|e| OracleRefusal::oracle_mismatch(format!("encode scipy request: {e}")))?;

    // -I: only the packages of that Python itself count, never those of the user or of the working folder. Otherwise
    // two users of one host would ask two different oracles.
    let mut child = Command::new(&py)
        .arg("-I")
        .arg("-c")
        .arg(SCIPY_EVALUATOR_PY)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            OracleRefusal::oracle_unavailable(format!(
                "SciPy python executable `{py}` unavailable before dispatch: {e}"
            ))
        })?;
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(&req_bytes);
    }
    let output = child.wait_with_output().map_err(|e| {
        OracleRefusal::oracle_unavailable(format!("failed waiting on SciPy runner `{py}`: {e}"))
    })?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        if output.status.code() == Some(4) || stderr.contains("SCIPY_UNAVAILABLE") {
            return Err(OracleRefusal::oracle_unavailable(format!(
                "SciPy unavailable on `{py}` before dispatch: {stderr}"
            )));
        }
        return Err(OracleRefusal::oracle_mismatch(format!(
            "SciPy runner `{py}` failed (exit {:?}): {stderr}",
            output.status.code()
        )));
    }

    #[derive(Deserialize)]
    struct PyResultItem {
        step_id: String,
        value: f64,
    }
    #[derive(Deserialize)]
    struct PyOutput {
        scipy_version: String,
        numpy_version: String,
        python_version: String,
        hostname: String,
        results: Vec<PyResultItem>,
    }
    let py_out: PyOutput = serde_json::from_slice(&output.stdout).map_err(|e| {
        OracleRefusal::oracle_mismatch(format!("invalid JSON from SciPy runner: {e}"))
    })?;

    if let Some(req_ver) = required_scipy_version
        && py_out.scipy_version != req_ver
    {
        return Err(OracleRefusal::pin_or_feature_mismatch(format!(
            "SciPy version mismatch: expected `{req_ver}`, observed `{}`",
            py_out.scipy_version
        )));
    }

    if py_out.results.len() != specs.len() {
        return Err(OracleRefusal::roster_violation(format!(
            "SciPy runner returned {} results, expected {}",
            py_out.results.len(),
            specs.len()
        )));
    }

    let oracle_build = format!(
        "scipy={}+numpy={}+python={}",
        py_out.scipy_version, py_out.numpy_version, py_out.python_version
    );
    let mut cases = Vec::with_capacity(specs.len());
    let mut max_err = 0.0f64;
    let mut all_passed = true;

    for (spec, item) in specs.iter().zip(py_out.results.iter()) {
        if spec.step_id != item.step_id {
            return Err(OracleRefusal::roster_violation(format!(
                "SciPy result step mismatch: expected `{}`, got `{}`",
                spec.step_id, item.step_id
            )));
        }
        let val = item.value;
        let cand_dec = f64_to_plain_decimal(val)?;
        let cand_printed = round_f64_half_even_decimal(val, spec.plan_places)?;
        let rounds_same = cand_printed == spec.plan_printed;

        let ref_val = if let Some(cutoff) = spec.expected_cutoff {
            f64::from(cutoff)
        } else if let Some(ref d10) = spec.derivation_10dp {
            parse_rational_str_to_f64(d10)?
        } else {
            parse_rational_str_to_f64(&spec.plan_printed)?
        };
        let residual = (val - ref_val).abs();
        let within_tol = residual <= spec.tolerance_f64;
        if !within_tol || !rounds_same {
            all_passed = false;
        }
        max_err = max_err.max(residual);

        let canon = CanonicalF64OracleValue {
            case_id: spec.case_id.clone(),
            step_id: spec.step_id.clone(),
            part: spec.part.clone(),
            oracle_crate: "scipy.stats".to_string(),
            oracle_version: py_out.scipy_version.clone(),
            value_decimal: cand_dec.clone(),
            value_f64_bits_hex: f64_bits_hex(val),
            extra_f64_bits_hex: None,
        };
        let (_, output_digest) = canonical_f64_output_digest(&canon)?;
        cases.push(ScipyCaseRecord {
            case_id: spec.case_id.clone(),
            step_id: spec.step_id.clone(),
            part: spec.part.clone(),
            oracle_build: oracle_build.clone(),
            candidate_decimal: cand_dec,
            candidate_f64_bits_hex: f64_bits_hex(val),
            candidate_printed: cand_printed,
            plan_printed: spec.plan_printed.clone(),
            plan_places: spec.plan_places,
            tolerance_rational: spec.tolerance_str.clone(),
            tolerance_decimal: f64_to_plain_decimal(spec.tolerance_f64)?,
            residual_decimal: f64_to_plain_decimal(residual)?,
            within_tolerance: within_tol,
            rounds_to_plan_printed: rounds_same,
            output_digest,
        });
    }

    let runner_host = if py_out.hostname.trim().is_empty() {
        detect_runner_host()?
    } else {
        py_out.hostname.trim().to_string()
    };
    let target_triple = current_target_triple();
    let digest_payload = serde_json::json!({
        "schema_version": SCIPY_DIFF_REPORT_SCHEMA_V1,
        "gate_id": INT_NUM_001_GATE_ID,
        "oracle_build": &oracle_build,
        "target_triple": &target_triple,
        "runner_host": &runner_host,
        "case_count": cases.len(),
        "cases": &cases,
    });
    let jcs = to_jcs_bytes(&digest_payload, ORACLE_JCS_BUDGET)
        .map_err(|e| OracleRefusal::oracle_mismatch(format!("jcs encode SciPy diff: {e}")))?;
    let report_digest = blake3_wire_digest(&jcs);

    if !all_passed {
        return Err(OracleRefusal::oracle_mismatch(format!(
            "SciPy differential mismatch beyond registered tolerance (max_error={max_err:.3e})"
        )));
    }

    Ok(ScipyDiffReport {
        schema_version: SCIPY_DIFF_REPORT_SCHEMA_V1.to_string(),
        gate_id: INT_NUM_001_GATE_ID.to_string(),
        oracle_build,
        scipy_version: py_out.scipy_version,
        numpy_version: py_out.numpy_version,
        python_version: py_out.python_version,
        target_triple,
        runner_host,
        case_count: cases.len(),
        owned_only_excluded: vec!["int-r-00".to_string()],
        all_passed,
        max_error_decimal: f64_to_plain_decimal(max_err)?,
        cases,
        report_digest,
    })
}
