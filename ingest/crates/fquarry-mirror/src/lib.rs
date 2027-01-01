//! `fquarry-mirror` — Non-agent public-data mirror, raw CAS custody, body canaries,
//! shared durable SEC rate budget, snapshot-lane archival, and Week-2 producer audit.
//!
//! Lives in the isolated `ingest/` Cargo closure (`ADR-SUB-02`, `ADR-DATA-02`, `INV-DATA-3`).

#![forbid(unsafe_code)]

pub mod audit;
pub mod canary;
pub mod cas;
pub mod custody;
pub mod fetch;
pub mod follow;
pub mod roster;
pub mod sec_budget;
pub mod types;

pub use audit::{AuditFinding, ProducerAuditReport, ProducerAuditVerdict, run_producer_audit};
pub use canary::{CanaryEvaluation, evaluate_canary_and_schema, run_canary_predicate};
pub use cas::{MirrorCas, RunChainReport};
pub use custody::{
    ExecutionPrincipal, MirrorConfig, detect_current_principal, detect_os_username,
    enforce_mirror_custody, enforce_no_silent_stand_in, is_loopback_url,
};
pub use fetch::{FetchOptions, FetchResult, capture_terms, fetch_source, sec_budgeted_probe_get};
pub use follow::CaptureList;
pub use roster::{
    FMT_DATASRC_1, FrozenRoster, MirrorRoster, NON_WEEK1_MVC0_EXCLUDED_IDS, NewUrl, ResolutionMode,
    RosterChanges, RosterEntry, RosterFreezeSummary, RosterRevision, expand_abbreviated_url,
    is_sec_edgar_source,
};
pub use sec_budget::{
    DurableBucketState, SEC_MAX_REQUESTS_PER_WINDOW, SEC_WINDOW_MS, SecPermit,
    SharedSecRateLimiter, max_requests_in_any_window, order_sec_sources_bulk_first,
};
pub use types::{
    AdmittedSnapshot, ArtifactOriginKind, AvailabilityBound, BanReason, Digest, EndpointStatus,
    HalfOpenInterval, IsolationBoundary, LaneSnapshotRecord, LicenceTier, MAX_FETCH_BYTES,
    MIRROR_RUN_SCHEMA, MirrorError, MirrorFailure, MirrorOutcome, MirrorReceipt, MirrorRunManifest,
    MirrorRunSpan, RefusalCode, RunReceipt, SnapshotLane, TermsReceipt,
};
