//! Identity-only references that later domains share (BD-006, plan §14.4 and §28).
//!
//! Each type names one thing and does nothing else: it has no arithmetic, no lookup and no
//! authority. The consumer resolves a reference at its own evidence or authority boundary.

use crate::ids::{VerificationReceiptId, opaque_ids};
use crate::time::HalfOpenInterval;

opaque_ids! {
    /// Site identity (§28).
    SiteId,
    /// Legal entity identity (§28).
    LegalEntityId,
    /// Site revision identity (§28).
    SiteRevisionId,
    /// Operation episode identity (§28).
    OperationEpisodeId,
    /// Contracting or custody party, distinct from the role a person holds.
    PartyId,
    /// Accountable human role (§14.4, §23.4).
    PrincipalRoleRef,
    /// Obligation case (§14.4, §23.4).
    ObligationCaseRef,
    /// Epoch of the hold set a decision read. A later epoch makes that decision stale.
    HoldEpoch,
    /// One physical movement of material between custody points.
    MovementId,
    /// Schedule whose joint feasibility another module established (§26).
    FeasibleScheduleRef,
    /// One reservable unit of capacity.
    CapacitySlotRef,
    /// Certificate for a driver-legal tour (§20).
    TourCertificateRef,
    /// Witness for material reclaimed from a stockpile.
    ReclaimWitnessRef,
    /// Receipt that a source or lot met a qualification.
    QualificationReceiptRef,
    /// Registered mapping between two supports, used by a reconciled allocation (§10).
    SupportMappingId,
}

/// The verifier's receipt identity under the name §14.4 gives it.
pub type VerifierReceiptId = VerificationReceiptId;

/// Half-open interval in which a record or study applies (§9, §14.4).
pub type EffectiveInterval = HalfOpenInterval;
