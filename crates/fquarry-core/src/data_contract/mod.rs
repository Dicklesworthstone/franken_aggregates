//! Persisted S0 data-contract schemas and pure licence/rights guards (WP-08 / BD-019, plan §38.4).
//!
//! - `rider` (BD-019.01): `FMT-RIDER-1` (`RiderDisposition`), `G-LIC-RIDER`, `OPEN-LIC-1`
//!   fail-closed default, and `fquarry policy rider-status` `FMT-ENV-1` envelope builder.
//! - Rights, confidentiality, and competition-wall types (`LicenceTier`, `DataSourceRecord`, …)
//!   are added beside `rider` by BD-019.02.

pub mod rider;
