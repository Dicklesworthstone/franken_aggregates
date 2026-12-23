#![forbid(unsafe_code)]
//! Immutable artifacts, effect identity, journals and fenced local cells (BD-008).
//!
//! A successful put acknowledges synced immutable files and namespaces. It is not
//! an authority grant or a qualified durable business commit. Journal replay
//! verifies a selected immutable prefix; the local cell adds fenced publication
//! and recovery. See CONTRACT.md for storage and access admission boundaries.

mod backend;
pub mod adopted;
pub mod authorized_reservation;
pub mod cas;
pub mod cell;
pub mod effect;
pub mod economic_outbox;
pub mod fault;
pub mod forecast_registry;
pub mod frame;
pub mod journal;
pub mod obligation_store;
pub mod read_cut;
pub mod replay;
pub mod reservation;
pub mod reservation_cell;
pub mod restore;
pub mod witness;

use std::fmt;
use std::io;

use fquarry_wire::{WireError, WireErrorKind};

pub use cas::{CasStore, ExchangeExpectation, ExchangeRef, LoadedExchange, StoreLimits};

pub const FQUARRY_REF_231: &str = "FQUARRY-REF-231";
pub const FQUARRY_REF_232: &str = "FQUARRY-REF-232";
pub const FQUARRY_REF_235: &str = "FQUARRY-REF-235";
pub const FQUARRY_REF_236: &str = "FQUARRY-REF-236";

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
