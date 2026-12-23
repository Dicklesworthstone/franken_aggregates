//! Persisted S0 data-contract schemas and pure licence/rights guards (WP-08 / BD-019, plan §38.4).
//!
//! - `rider` (BD-019.01): `FMT-RIDER-1` (`RiderDisposition`), `G-LIC-RIDER`, `OPEN-LIC-1`
//!   fail-closed default, and `fquarry policy rider-status` `FMT-ENV-1` envelope builder.
//! - `rights` (BD-019.02): §38.4 licence tiers (`T1`–`T4`), `LicenceSet`, compositional
//!   `ConfidentialityPredicateSet`, statutory constants, `DataSourceRecord`, `FMT-NOTICE-1`
//!   deterministic notice bundle, and shared lineage/observation types.
//! - `sources` (BD-019.02): strict `FMT-DATASRC-1` TOML decoders for `registries/sources.toml`
//!   and `registries/m0_week1_mirror.toml` (accepting BD-018.01's frozen Week-1 roster unchanged).
//! - `guards` (BD-019.02): `G-DATA-LIC` and `G-DATA-CONF` enforcement (including CA PRC §2207(g)
//!   subtraction/differencing audit, TOARC municipal floor, ADJ-E1-17 predicate conjunctions,
//!   provenance-tag competition wall `FQUARRY-REF-701`, `DealCleanRoom` `FQUARRY-REF-462`, and
//!   `TwinCalibration` `FQUARRY-REF-460`).
//! - `table_claim` (BD-019.07): counts and totals of one publisher table's stored rows, by place and year.

pub mod guards;
pub mod rider;
pub mod rights;
pub mod sources;
pub mod table_claim;
