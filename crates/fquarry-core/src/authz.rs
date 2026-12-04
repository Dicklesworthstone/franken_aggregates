//! Authorization, pooled arbitration (`BD-049.02`), minimum obligation pack
//! (`BD-049.03`), and admitted allocation-lane record (`BD-049`) inside
//! `fquarry-core` (slotted to graduate to `fquarry-authz` at M2 per §33 / §36.4).
//!
//! `authority` stays canonical in `crate::contract::authority` (re-exported here);
//! `obligation` re-exports `BD-049.01`'s `contract::obligation` types alongside
//! `BD-049.03`'s §23 minimum pack, jurisdiction, duty-clock, and repair-hold layer.

pub mod arbiter;
pub mod lane;
pub mod obligation;

pub use crate::contract::authority;
