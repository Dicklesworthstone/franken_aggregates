#![forbid(unsafe_code)]
//! `xtask` library for FrankenAggregates (WP-01 / BD-001.01, BD-001.02).
//!
//! Owns the xtask command allowlist (Lesson L18), canonical JCS/BLAKE3 helpers,
//! §40.3 bootstrap smoke-log schema, GATE-SCOPE-01 scope/clean-build checks,
//! the frozen 1 + 12 GATE-SCOPE-01 control suite runner, and the BD-001.02
//! `franken-stack.lock` / `TargetGraph` / `check-stack-use` tooling.

pub mod allowlist;
pub mod canonical;
pub mod capture_audit;
pub mod controls;
pub mod e2e_log;
pub mod external_case;
pub mod first_print;
pub mod forecast_day1;
pub mod gen_refusals;
pub mod gen_verbs;
pub mod rider;
pub mod roster_agreement;
pub mod scope;
pub mod sign_collection;
pub mod slices;
pub mod smokelog;
pub mod stack_admission;
pub mod stack_use;
pub mod time_witness;
pub mod verify_bundle;
