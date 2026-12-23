#![forbid(unsafe_code)]
//! `fquarry-runtime` — sole `asupersync` owner in the `main` closure (ADR-RT-01, INV-RT-1).
//!
//! Candidate M0 synthetic intake uses the pinned runtime profile and the fenced
//! authority/resource ledger. Independent INT-AS-001 witnesses, subprocess
//! supervision (BD-011) and live stack admission (BD-066) remain Pending (§35.7).

pub mod economics;
pub mod fa_bridge;
pub mod intake;
pub mod lab_harness;
pub mod lab_search;
pub mod quarantine;
mod scenario;
pub mod supervise;

/// Exact pinned `asupersync` crate release for the M0 candidate profile (§35.4).
pub const ASUPERSYNC_PIN_VERSION: &str = "0.7.0";

/// Effective candidate feature profile (defaults off; `sqlite`, `service-protocols`,
/// `simd-intrinsics`, and `nightly-outcome-try` stay out).
pub const CANDIDATE_FEATURE_PROFILE: &[&str] = &["slim-runtime-profile", "process"];

/// Compile-time candidate profile descriptor confirming `asupersync::Cx` and
/// `asupersync::process::Command` resolve under `slim-runtime-profile` + `process`
/// with default features disabled.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuntimeCandidateProfile {
    pub asupersync_version: &'static str,
    pub features: &'static [&'static str],
    pub cx_type_name: &'static str,
    pub process_command_type_name: &'static str,
    pub admitted: bool,
}

/// Return the un-admitted M0 candidate profile metadata.
pub fn candidate_profile() -> RuntimeCandidateProfile {
    RuntimeCandidateProfile {
        asupersync_version: ASUPERSYNC_PIN_VERSION,
        features: CANDIDATE_FEATURE_PROFILE,
        cx_type_name: std::any::type_name::<asupersync::Cx>(),
        process_command_type_name: std::any::type_name::<asupersync::process::Command>(),
        admitted: false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_profile_exposes_slim_and_process_types_without_claiming_admission() {
        let profile = candidate_profile();
        assert_eq!(profile.asupersync_version, "0.7.0");
        assert_eq!(profile.features, &["slim-runtime-profile", "process"]);
        assert!(profile.cx_type_name.contains("Cx"));
        assert!(profile.process_command_type_name.contains("Command"));
        assert!(!profile.admitted);
    }
}
