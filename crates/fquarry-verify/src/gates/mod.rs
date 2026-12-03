//! Gate bundle format, verifier trust root, independent step-log verification,
//! verdicts, and offline rerun engine (`gates`, WP-06 / BD-013, plan §§40–41).

pub mod bundle;
pub mod collect;
pub mod stage_design;
pub mod steplog_verify;
pub mod trust_root;
pub mod verdict;
pub mod verify;
