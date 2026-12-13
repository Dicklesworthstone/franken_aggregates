//! `WP-18` (`BD-042`) — Accounting bridge and pure-Rust in-gym fold (`ADR-ACCT-01`,
//! `ADR-ACCT-02`, `ADR-ACCT-21`, §25.4, §39.3–§39.7).
//!
//! `fold` (`BD-042.01`) is pure deterministic Rust with zero subprocess edges and
//! labels every monetary output `NotBookedInFA`. Native FA subprocess orchestration
//! (`BD-042.02`) and held exact-cent FA parity (`BD-042`) build alongside this module.

pub mod fold;
