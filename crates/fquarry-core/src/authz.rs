//! Authority evaluation, pooled arbitration, and obligation modules (`WP-28` / `BD-049`).
//!
//! `fquarry-core::authz` stays inside `fquarry-core` at M0–M1 (no new crate;
//! splits to `fquarry-authz` only at M2 per plan §33.4 / §46.2). Pure, `#![forbid(unsafe_code)]`,
//! deterministic (`INV-P5`), zero I/O, zero authority to publish or act.

pub mod arbiter;

pub use crate::contract::authority;
pub use crate::contract::obligation;
