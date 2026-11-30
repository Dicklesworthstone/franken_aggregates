#![forbid(unsafe_code)]
//! `xtask` library for FrankenAggregates (WP-01 / BD-001.01).
//!
//! Owns the xtask command allowlist (Lesson L18), canonical JCS/BLAKE3 helpers,
//! §40.3 bootstrap smoke-log schema, GATE-SCOPE-01 scope/clean-build checks,
//! and the frozen 1 + 12 GATE-SCOPE-01 control suite runner.

pub mod allowlist;
pub mod canonical;
pub mod controls;
pub mod forecast_day1;
pub mod scope;
pub mod smokelog;
