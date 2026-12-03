//! Spatial and temporal support types owned by `fquarry-core::contract` (`BD-006`, plan §10.4).
//!
//! Single owner (§10.4 "DESIGN (type owners)"):
//! `SupportSpec`, `SpatialSupport`, `TimeSupport`, `SupportRole`, and `GeoArtifactId` (defined in
//! `crate::ids` and re-exported here) are defined once here and consumed without redefinition by
//! `BD-052` (`SupportMapping`, reader/oracle), `BD-053`, `BD-027.01`, `BD-028`, `BD-029`, `BD-034`.

use serde::{Deserialize, Serialize};

use crate::ids::{ClusterId, EvidenceCutId, GeoArtifactId, SupportId};
use crate::time::HalfOpenInterval;

/// Role played by a support specification in a domain claim or routing contract (§10.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SupportRole {
    Origin,
    Destination,
    Custody,
    Qualification,
    ObservationFrame,
}

/// Spatial extent and boundary descriptor for a `SupportSpec` (§10.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SpatialSupport {
    pub support_id: SupportId,
    pub label: String,
    pub crs_horizontal: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crs_vertical: Option<String>,
}

/// Temporal extent descriptor for a `SupportSpec` (§10.4).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeSupport {
    pub valid: HalfOpenInterval,
    pub clock_label: String,
}

/// Complete §10.4 `SupportSpec` binding spatial support, role, time support, optional compiled
/// geography revision, evidence cut basis, and optional cluster identity.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SupportSpec {
    pub spatial: SpatialSupport,
    pub role: SupportRole,
    pub time: TimeSupport,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub geography: Option<GeoArtifactId>,
    pub basis: EvidenceCutId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cluster: Option<ClusterId>,
}

impl SupportSpec {
    /// Validate that the support's spatial metadata is non-empty and its temporal interval is valid.
    pub fn validate(&self) -> Result<(), String> {
        if self.spatial.label.trim().is_empty() {
            return Err("SpatialSupport.label must be non-empty".into());
        }
        if self.spatial.crs_horizontal.trim().is_empty() {
            return Err("SpatialSupport.crs_horizontal must be non-empty".into());
        }
        if self.time.clock_label.trim().is_empty() {
            return Err("TimeSupport.clock_label must be non-empty".into());
        }
        Ok(())
    }
}
