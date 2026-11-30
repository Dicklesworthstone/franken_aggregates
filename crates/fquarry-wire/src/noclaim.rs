//! @generated (canonical single source for no-claim flag literals — ADR-SURF-02, Lesson L14).
//!
//! Zero-sized, false-only `NoClaimFlags` wire codec (§12.4, §34.4, ADJ-P-10, OPEN-SURF-1).
//!
//! Invariants:
//! - `std::mem::size_of::<NoClaimFlags>() == 0`.
//! - No constructor taking a boolean/value, no setter, and no accessible fields.
//! - Serializes all five permanent no-claim flags plus the provisional sixth flag
//!   (`OPEN-SURF-1`, `ADJ-P-10`) unconditionally as `false`.
//! - Deserialization refuses any `true` value, any missing flag, any duplicate flag,
//!   any unknown flag, or any non-boolean/ambiguous value with `FQUARRY-REF-491` (exit 8).
//! - Lesson L14: the six flag names may appear as string literals ONLY inside this module.

use std::fmt;
use std::fs;
use std::path::{Path, PathBuf};

use serde::de::{MapAccess, Visitor};
use serde::ser::SerializeMap;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::{WireError, WireErrorKind};

/// Five permanent false-only no-claim flag names (§12.4, INV-P6).
pub const PERMANENT_FLAG_NAMES: [&str; 5] = [
    "execution_authorized",
    "geotechnical_signoff",
    "regulatory_compliance_claim",
    "reserve_disclosure_claim",
    "source_qualification_claim",
];

/// Provisional sixth false-only no-claim flag name (ADJ-P-10, OPEN-SURF-1).
pub const PROVISIONAL_FLAG_NAME: &str = "competition_law_clearance_claim";

/// Complete sorted list of active no-claim flag names in RFC 8785 JCS UTF-16 key order.
pub const ALL_FLAG_NAMES: [&str; 6] = [
    "competition_law_clearance_claim",
    "execution_authorized",
    "geotechnical_signoff",
    "regulatory_compliance_claim",
    "reserve_disclosure_claim",
    "source_qualification_claim",
];

/// Zero-sized, false-only no-claim flag set (ADR-SURF-02, INV-P6).
///
/// Compile-fail proofs that no constructor, setter, or field assignment can produce a `true` flag:
///
/// ```compile_fail
/// use fquarry_wire::noclaim::NoClaimFlags;
/// let _ = NoClaimFlags { execution_authorized: true };
/// ```
///
/// ```compile_fail
/// use fquarry_wire::noclaim::NoClaimFlags;
/// let mut f = NoClaimFlags::new();
/// f.set_execution_authorized(true);
/// ```
///
/// ```compile_fail
/// use fquarry_wire::noclaim::NoClaimFlags;
/// let _ = NoClaimFlags::from(true);
/// ```
///
/// ```compile_fail
/// use fquarry_wire::noclaim::NoClaimFlags;
/// let mut f = NoClaimFlags::new();
/// f.execution_authorized = true;
/// ```
///
/// ```compile_fail
/// use fquarry_wire::noclaim::NoClaimFlags;
/// let _ = NoClaimFlags(());
/// ```
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct NoClaimFlags(());

impl NoClaimFlags {
    /// The sole valid value: all no-claim flags false.
    pub const FALSE: Self = Self(());

    /// Construct the zero-sized false-only flag marker.
    pub const fn new() -> Self {
        Self(())
    }

    /// Borrow all six active flag names in canonical sorted order.
    pub const fn flag_names() -> &'static [&'static str; 6] {
        &ALL_FLAG_NAMES
    }

    /// Borrow the five permanent flag names.
    pub const fn permanent_flag_names() -> &'static [&'static str; 5] {
        &PERMANENT_FLAG_NAMES
    }

    /// Borrow the provisional sixth flag name (`OPEN-SURF-1`).
    pub const fn provisional_flag_name() -> &'static str {
        PROVISIONAL_FLAG_NAME
    }
}

impl Serialize for NoClaimFlags {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(Some(ALL_FLAG_NAMES.len()))?;
        for &name in &ALL_FLAG_NAMES {
            map.serialize_entry(name, &false)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for NoClaimFlags {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct NoClaimFlagsVisitor;
        impl<'de> Visitor<'de> for NoClaimFlagsVisitor {
            type Value = NoClaimFlags;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("a JSON object containing all six no-claim flags set strictly to false")
            }

            fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Self::Value, A::Error> {
                let mut seen_mask: u8 = 0;
                const ALL_MASK: u8 = (1u8 << 6) - 1;

                while let Some(key) = map.next_key::<String>()? {
                    let Some(bit_idx) = ALL_FLAG_NAMES.iter().position(|&name| name == key) else {
                        return Err(serde::de::Error::custom(WireError::new(
                            WireErrorKind::InvalidNoClaimFlags,
                            format!("unknown field `{key}` inside NoClaimFlags"),
                        )));
                    };
                    let bit = 1u8 << bit_idx;
                    if (seen_mask & bit) != 0 {
                        return Err(serde::de::Error::custom(WireError::new(
                            WireErrorKind::InvalidNoClaimFlags,
                            format!("duplicate flag `{key}` inside NoClaimFlags"),
                        )));
                    }
                    seen_mask |= bit;

                    let _: StrictFalseOnly = map.next_value()?;
                }

                if seen_mask != ALL_MASK {
                    let missing: Vec<&str> = ALL_FLAG_NAMES
                        .iter()
                        .enumerate()
                        .filter(|(idx, _)| (seen_mask & (1u8 << idx)) == 0)
                        .map(|(_, &name)| name)
                        .collect();
                    return Err(serde::de::Error::custom(WireError::new(
                        WireErrorKind::InvalidNoClaimFlags,
                        format!(
                            "missing required NoClaimFlags entries: {}",
                            missing.join(", ")
                        ),
                    )));
                }

                Ok(NoClaimFlags::FALSE)
            }
        }
        deserializer.deserialize_map(NoClaimFlagsVisitor)
    }
}

/// Helper deserializer that accepts ONLY the JSON boolean `false`.
struct StrictFalseOnly;

impl<'de> Deserialize<'de> for StrictFalseOnly {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct FalseVisitor;
        impl<'de> Visitor<'de> for FalseVisitor {
            type Value = StrictFalseOnly;

            fn expecting(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                f.write_str("the NoClaimFlags boolean literal `false`")
            }

            fn visit_bool<E: serde::de::Error>(self, v: bool) -> Result<Self::Value, E> {
                if v {
                    Err(E::custom(WireError::new(
                        WireErrorKind::InvalidNoClaimFlags,
                        "NoClaimFlags cannot accept `true` for any flag (ADR-SURF-02)",
                    )))
                } else {
                    Ok(StrictFalseOnly)
                }
            }
        }
        deserializer.deserialize_bool(FalseVisitor)
    }
}

/// Violation reported by the Lesson L14 no-claim flag string-literal lint (§7).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct L14Violation {
    pub path: PathBuf,
    pub line: usize,
    pub flag_name: &'static str,
}

impl fmt::Display for L14Violation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "L14 violation: forbidden no-claim flag literal `{}` in {}:{}",
            self.flag_name,
            self.path.display(),
            self.line
        )
    }
}

/// Scan all `.rs` files under `root` and fail if any of the six no-claim flag
/// names appears as a Rust string literal outside `allowed_relative_paths`.
///
/// Enforces Lesson L14 (§7): no-claim flag names must live solely in the
/// generated `noclaim` module.
pub fn check_l14_flag_literals(
    root: &Path,
    allowed_relative_paths: &[&str],
) -> Result<(), Vec<L14Violation>> {
    let mut violations = Vec::new();
    let mut stack = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        let Ok(entries) = fs::read_dir(&dir) else {
            continue;
        };
        let mut sorted_entries: Vec<PathBuf> =
            entries.filter_map(|e| e.ok().map(|de| de.path())).collect();
        sorted_entries.sort();

        for path in sorted_entries {
            if path.is_dir() {
                let skip = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|name| matches!(name, "target" | ".git"));
                if !skip {
                    stack.push(path);
                }
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("rs") {
                continue;
            }
            let rel = path
                .strip_prefix(root)
                .unwrap_or(&path)
                .to_string_lossy()
                .replace('\\', "/");
            if allowed_relative_paths.iter().any(|&a| a == rel) {
                continue;
            }
            let Ok(source) = fs::read_to_string(&path) else {
                continue;
            };
            scan_rust_source_for_flag_literals(&path, &source, &mut violations);
        }
    }

    if violations.is_empty() {
        Ok(())
    } else {
        Err(violations)
    }
}

/// Extract Rust string literals (normal `"..."` and raw `r#"..."#`) from `source`
/// while ignoring line/block comments, and flag any literal containing a banned name.
fn scan_rust_source_for_flag_literals(
    path: &Path,
    source: &str,
    violations: &mut Vec<L14Violation>,
) {
    let bytes = source.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;
    let mut line = 1usize;

    while i < len {
        // Line comment
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            i += 2;
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        // Nested block comment
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            let mut depth = 1usize;
            while i < len && depth > 0 {
                if bytes[i] == b'\n' {
                    line += 1;
                    i += 1;
                } else if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
                    depth += 1;
                    i += 2;
                } else if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    depth -= 1;
                    i += 2;
                } else {
                    i += 1;
                }
            }
            continue;
        }
        // Skip Rust character literals like `'"'`, `'\\'`, `'\''` (but not lifetimes `'a`)
        if bytes[i] == b'\'' {
            if i + 2 < len && bytes[i + 1] != b'\\' && bytes[i + 2] == b'\'' {
                i += 3;
                continue;
            }
            if i + 3 < len && bytes[i + 1] == b'\\' && bytes[i + 3] == b'\'' {
                i += 4;
                continue;
            }
        }
        // Raw string literal: r"...", r#"..."#, br#"..."#
        if bytes[i] == b'r' {
            let mut j = i + 1;
            let mut hashes = 0usize;
            while j < len && bytes[j] == b'#' {
                hashes += 1;
                j += 1;
            }
            if j < len && bytes[j] == b'"' {
                let start_line = line;
                j += 1;
                let content_start = j;
                while j < len {
                    if bytes[j] == b'\n' {
                        line += 1;
                    }
                    if bytes[j] == b'"'
                        && j + 1 + hashes <= len
                        && bytes[j + 1..j + 1 + hashes].iter().all(|&b| b == b'#')
                    {
                        let lit = &source[content_start..j];
                        record_literal_violations(path, start_line, lit, violations);
                        i = j + 1 + hashes;
                        break;
                    }
                    j += 1;
                }
                if j >= len {
                    i = len;
                }
                continue;
            }
        }
        // Normal string literal: "..."
        if bytes[i] == b'"' {
            let start_line = line;
            i += 1;
            let content_start = i;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    if bytes[i + 1] == b'\n' {
                        line += 1;
                    }
                    i += 2;
                    continue;
                }
                if bytes[i] == b'\n' {
                    line += 1;
                }
                if bytes[i] == b'"' {
                    let lit = &source[content_start..i];
                    record_literal_violations(path, start_line, lit, violations);
                    i += 1;
                    break;
                }
                i += 1;
            }
            continue;
        }
        if bytes[i] == b'\n' {
            line += 1;
        }
        i += 1;
    }
}

fn record_literal_violations(
    path: &Path,
    line: usize,
    literal_content: &str,
    violations: &mut Vec<L14Violation>,
) {
    for &flag_name in &ALL_FLAG_NAMES {
        if literal_content.contains(flag_name) {
            violations.push(L14Violation {
                path: path.to_path_buf(),
                line,
                flag_name,
            });
        }
    }
}
