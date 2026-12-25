#![forbid(unsafe_code)]
//! Immutable artifacts, effect identity, journals and fenced local cells (BD-008).
//!
//! A successful put acknowledges synced immutable files and namespaces. It is not
//! an authority grant or a qualified durable business commit. Journal replay
//! verifies a selected immutable prefix; the local cell adds fenced publication
//! and recovery. See CONTRACT.md for storage and access admission boundaries.

pub mod adopted;
pub mod authorized_reservation;
mod backend;
pub mod cas;
pub mod cell;
pub mod checkpoint;
pub mod disclosure;
pub mod economic_outbox;
pub mod effect;
pub mod fault;
pub mod forecast_registry;
pub mod frame;
pub mod import;
pub mod journal;
pub mod obligation_store;
pub mod read_cut;
pub mod replay;
pub mod reservation;
pub mod reservation_cell;
pub mod restore;
pub mod rider_review;
pub mod witness;

use std::fmt;
use std::io;

use fquarry_core::refusal::RefusalCode;
use fquarry_wire::{WireError, WireErrorKind};

pub use cas::{CasStore, ExchangeExpectation, ExchangeRef, LoadedExchange, StoreLimits};

// Every code this crate raises comes from the generated refusal registry (BD-007).
pub const FQUARRY_REF_231: &str = RefusalCode::Ref231.as_str();
pub const FQUARRY_REF_232: &str = RefusalCode::Ref232.as_str();
pub const FQUARRY_REF_233: &str = RefusalCode::Ref233.as_str();
pub const FQUARRY_REF_235: &str = RefusalCode::Ref235.as_str();
pub const FQUARRY_REF_236: &str = RefusalCode::Ref236.as_str();
pub const FQUARRY_REF_267: &str = RefusalCode::Ref267.as_str();

/// Storage failures never claim that an unsuccessful put left no immutable files.
#[derive(Debug)]
pub enum CasError {
    ContextMismatch(&'static str),
    Integrity(&'static str),
    BudgetExceeded(&'static str),
    InvalidConfiguration(&'static str),
    Wire(WireError),
    Io {
        operation: &'static str,
        source: io::Error,
    },
}

impl CasError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::ContextMismatch(_) => FQUARRY_REF_231,
            Self::Integrity(_) => FQUARRY_REF_232,
            Self::BudgetExceeded(_) => FQUARRY_REF_236,
            Self::Wire(e) if e.kind == WireErrorKind::DecodeBudgetExceeded => FQUARRY_REF_236,
            Self::Wire(_) => FQUARRY_REF_232,
            Self::InvalidConfiguration(_) | Self::Io { .. } => FQUARRY_REF_235,
        }
    }

    pub fn exit_code(&self) -> u8 {
        match self {
            Self::ContextMismatch(_) => 6,
            Self::InvalidConfiguration(_) | Self::Io { .. } => 5,
            _ => 8,
        }
    }

    fn io(operation: &'static str, source: io::Error) -> Self {
        Self::Io { operation, source }
    }
}

impl From<WireError> for CasError {
    fn from(value: WireError) -> Self {
        Self::Wire(value)
    }
}

impl fmt::Display for CasError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} (exit {}): ", self.code(), self.exit_code())?;
        match self {
            Self::ContextMismatch(field) => write!(f, "exchange context mismatch: {field}"),
            Self::Integrity(reason)
            | Self::BudgetExceeded(reason)
            | Self::InvalidConfiguration(reason) => f.write_str(reason),
            Self::Wire(error) => write!(f, "invalid exchange encoding: {}", error.message),
            Self::Io { operation, source } => write!(f, "{operation}: {source}"),
        }
    }
}

impl std::error::Error for CasError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Wire(error) => Some(error),
            Self::Io { source, .. } => Some(source),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::adopted::AdoptedError;
    use crate::cell::CellError;
    use crate::effect::EffectError;

    /// BD-009: the switch to the generated registry kept the code and exit of every typed BD-008 refusal.
    #[test]
    fn raised_refusals_keep_their_code_and_exit() {
        let parent = CasError::ContextMismatch("x");
        let cas = CasError::Integrity("x");
        let storage = CasError::InvalidConfiguration("x");
        let artifact = AdoptedError::Unusable("x");
        let effect = EffectError::Conflict("x");
        let unknown = CellError::OutcomeUnknown {
            reason: "x",
            source: None,
        };
        let raised = [
            (parent.code(), parent.exit_code(), "FQUARRY-REF-231", 6),
            (cas.code(), cas.exit_code(), "FQUARRY-REF-232", 8),
            (storage.code(), storage.exit_code(), "FQUARRY-REF-235", 5),
            (artifact.code(), artifact.exit_code(), "FQUARRY-REF-267", 8),
            (effect.code(), effect.exit_code(), "FQUARRY-REF-306", 6),
            (unknown.code(), unknown.exit_code(), "FQUARRY-REF-310", 9),
        ];
        for (code, exit, expected_code, expected_exit) in raised {
            assert_eq!((code, exit), (expected_code, expected_exit));
            let registered = RefusalCode::from_code_str(expected_code).unwrap();
            assert_eq!(registered.exit().as_u8(), expected_exit, "{expected_code}");
        }
    }
}
