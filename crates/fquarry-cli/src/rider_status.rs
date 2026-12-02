//! `fquarry policy rider-status [--show-open OPEN-LIC-1] [--workflow ID]` (BD-019.01, §38.7, INV-SURF-11).
//!
//! Reports the compiled-in `registries/rider_dispositions.toml` through the `fquarry-core` rider kernel.
//! This build loads no owner review trust root and no licensor grant, so every disposition is reported
//! `UnsignedOrPending` under `UnresolvedOpenLic1FailClosed`: each workflow is shown with its
//! FQUARRY-REF-269 refusal, never as admitted. The route is the registered remedy of FQUARRY-REF-269.
use std::time::{SystemTime, UNIX_EPOCH};

use fquarry_core::data_contract::rider::{
    FQUARRY_REF_269, OpenLic1PermissionStatus, ReviewSignatureCheck, RiderDispositionRegistry,
    RiderRefusal, RiderStatusQuery, build_rider_status_envelope,
};
use fquarry_wire::steplog::blake3_digest;

use crate::queries::{QueryError, QueryOutput};

/// The registry bytes this binary reports; their BLAKE3 digest is the envelope's committed head.
pub const RIDER_DISPOSITIONS: &str = include_str!("../../../registries/rider_dispositions.toml");

/// Status of the compiled-in registry evaluated at the current UTC second.
pub fn rider_status(
    show_open: Option<&str>,
    workflow: Option<&str>,
) -> Result<QueryOutput, QueryError> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .ok()
        .and_then(|elapsed| i64::try_from(elapsed.as_secs()).ok())
        .ok_or_else(|| QueryError {
            code: "FQUARRY-REF-235",
            exit: 5,
            message: "the host clock is before the Unix epoch or out of range".into(),
        })?;
    rider_status_from(RIDER_DISPOSITIONS, show_open, workflow, now)
}

/// Status of an explicit registry document at an explicit UTC second (pure; used by tests).
pub fn rider_status_from(
    source: &str,
    show_open: Option<&str>,
    workflow: Option<&str>,
    current_utc: i64,
) -> Result<QueryOutput, QueryError> {
    let registry: RiderDispositionRegistry =
        toml::from_str(source).map_err(|error| QueryError {
            code: "FQUARRY-REF-534",
            exit: 8,
            message: format!("invalid rider disposition registry: {error}"),
        })?;
    // No trust root is loaded by this binary: every signature check fails closed.
    let signature_checks: Vec<(String, ReviewSignatureCheck)> = registry
        .dispositions
        .iter()
        .map(|entry| {
            (
                entry.workflow.0.clone(),
                ReviewSignatureCheck::UnsignedOrPending,
            )
        })
        .collect();
    let query = RiderStatusQuery {
        show_open,
        workflow_filter: workflow,
        current_utc,
        build_digest: blake3_digest(source.as_bytes()),
    };
    let envelope = build_rider_status_envelope(
        &registry,
        &query,
        &signature_checks,
        &OpenLic1PermissionStatus::UnresolvedOpenLic1FailClosed,
    )
    .map_err(refusal)?;
    let data = serde_json::to_value(&envelope.data).map_err(|error| QueryError {
        code: "FQUARRY-REF-534",
        exit: 8,
        message: format!("rider status payload did not serialize: {error}"),
    })?;
    Ok(QueryOutput {
        data,
        world: envelope.world,
        synthetic: envelope.synthetic,
        as_of: Some(envelope.as_of),
        warnings: envelope.warnings,
    })
}

fn refusal(refusal: RiderRefusal) -> QueryError {
    // Every rider refusal is FQUARRY-REF-269 (exit 7); keep the kernel's exit, never widen it.
    debug_assert_eq!(refusal.code, FQUARRY_REF_269);
    QueryError {
        code: FQUARRY_REF_269,
        exit: refusal.exit_code,
        message: refusal.message,
    }
}
