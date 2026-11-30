#![forbid(unsafe_code)]
//! Pure domain arithmetic and evidence-cut selection (WP-02 / BD-004, BD-005).
//!
//! These kernels neither perform I/O nor grant authority to publish, ship, or post
//! money. Durable storage, registry admission, and independent verification belong
//! to their respective consumers.

pub mod ids;
pub mod kernelctl;
pub mod money;
pub mod time;
pub mod units;

pub use money::ExactRatio;
