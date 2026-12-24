#![forbid(unsafe_code)]
//! Pure domain arithmetic, evidence cuts and checked claims (WP-02 / BD-004–006).
//!
//! These kernels neither perform I/O nor grant authority to publish, ship, or post
//! money. Durable storage, registry admission, and independent verification belong
//! to their respective consumers.

pub mod authz;
pub mod contract;
pub mod data_contract;
pub mod ids;
pub mod kernelctl;
pub mod money;
pub mod refusal;
pub mod registry;
pub mod time;
pub mod units;
pub mod verbs;

pub use money::ExactRatio;
