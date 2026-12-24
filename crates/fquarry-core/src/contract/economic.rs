//! Canonical §25.4 `EconomicEvent`, `EconomicEventRef`, and shared §14.4 / §21
//! commercial-settlement reference types (`BD-049.01` / `BD-006` ownership home in
//! `fquarry-core::contract`; consumed without redefinition by `BD-042.01` and
//! downstream M1 accounting/gym beads).
//!
//! Pure deterministic domain types (`ExactRatio`, `UnitRate`, `ExactMoney`, zero
//! floating-point, zero wall-clock reads, zero unsafe code).

use std::collections::BTreeSet;
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::PosixNanos;
use serde::{Deserialize, Deserializer, Serialize};

use crate::ids::{
    DomainEffectKey, EffectTransitionKey, EntityId, EvidenceCutId, IdError, IdErrorKind,
    OccurrenceId,
};
use crate::money::{ExactMoney, ExactRatio, MoneyError, Posting, QtyBasisId, UnitRate};
use crate::refusal::RefusalCode;

pub const FQUARRY_REF_491: &str = RefusalCode::Ref491.as_str();
const ECONOMIC_EVENT_DOMAIN_TAG: &[u8] = b"fquarry.economic-event.v1\0";

fn validate_ref(value: &str, id_type: &'static str) -> Result<(), IdError> {
    let kind = if value.is_empty() {
        Some(IdErrorKind::Empty)
    } else if value.chars().any(char::is_control) {
        Some(IdErrorKind::ControlCharacter)
    } else if value.chars().any(char::is_whitespace) {
        Some(IdErrorKind::Whitespace)
    } else {
        None
    };
    match kind {
        Some(kind) => Err(IdError { id_type, kind }),
        None => Ok(()),
    }
}

macro_rules! economic_ref_ids {
    ($($(#[$meta:meta])* $name:ident),+ $(,)?) => {
        $(
            $(#[$meta])*
            #[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
            #[serde(transparent)]
            pub struct $name(String);

            impl $name {
                pub fn new(value: &str) -> Result<Self, IdError> {
                    validate_ref(value, stringify!($name))?;
                    Ok(Self(value.to_owned()))
                }

                pub fn as_str(&self) -> &str {
                    &self.0
                }
            }

            impl fmt::Display for $name {
                fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                    f.write_str(self.as_str())
                }
            }

            impl AsRef<str> for $name {
                fn as_ref(&self) -> &str {
                    self.as_str()
                }
            }

            impl<'de> Deserialize<'de> for $name {
                fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
                    let s = String::deserialize(deserializer)?;
                    Self::new(&s).map_err(serde::de::Error::custom)
                }
            }
        )+
    };
}

economic_ref_ids! {
    /// Canonical single-owner reference to an `EconomicEvent` (§25.4).
    EconomicEventRef,
    /// Originating domain/business source event reference (§14.4, §25.4).
    SourceEventRef,
    /// Originating physical `CustodyTransferEvent` seam reference (§14.4, §17, §25.4).
    CustodyTransferEventRef,
    /// Controller-approved accounting/tax policy identifier (§14.4, §25.4).
    PolicyRef,
    /// Commercial carrier relationship reference (§14.4, §20, §21, §25).
    CarrierRelationship,
    /// Inventory cost-lot reference preserved across transfers and eliminations (§25.4).
    LotRef,
    /// Chart-of-accounts / posting-leg account code (§25.3).
    AccountCode,
}

/// Shared closed freight role enum across §§20, 21 and 25 (§14.4 DESIGN).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FreightRole {
    Principal,
    Agent,
}

/// Control transfer point preserved on classified `EconomicEvent` records (§21, §25.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ControlTransferPoint {
    ScaleHouseFobOrigin,
    DeliveredDestination,
    RailLoadout,
    BargeLoadout,
}

/// Title cutoff preserved on classified `EconomicEvent` records (§21, §25.3).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TransferTitleCutoff {
    AtScaleDispatch,
    AtCustomerReceipt,
    AtCarrierAcceptance,
}

/// Distinct freight leg classifications (§21, §25.4).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum FreightLegClass {
    MineToPlant,
    InwardYard,
    ExternalDelivery,
    InternalTransfer,
}

/// Six separate economic leg families required by `ADR-ACCT-01` (ADJ-X4-6).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EconomicLegKind {
    Product,
    CustomerFreight,
    CarrierAp,
    FuelDetention,
    Taxes,
    Internal,
}

impl EconomicLegKind {
    pub const ALL: [Self; 6] = [
        Self::Product,
        Self::CustomerFreight,
        Self::CarrierAp,
        Self::FuelDetention,
        Self::Taxes,
        Self::Internal,
    ];
}

/// Posting side of an economic event leg.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PostingSide {
    Debit,
    Credit,
}

/// Single posting mode per accepted recognition effect (`ADR-ACCT-01`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum PostingMode {
    Standard,
    Reversal,
    Adjustment,
}

/// Exact monetary leg specification: either an exact rational `ExactMoney` or a
/// typed `UnitRate × quantity` product rounded once at the posting boundary.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum EconomicLegAmount {
    Exact(ExactMoney),
    UnitCharged {
        rate: UnitRate,
        quantity: ExactRatio,
        quantity_basis: QtyBasisId,
    },
}

impl EconomicLegAmount {
    /// Compute the unrounded exact major-currency amount (`fquarry-core::money`).
    pub fn exact_money(&self) -> Result<ExactMoney, MoneyError> {
        match self {
            Self::Exact(money) => Ok(money.clone()),
            Self::UnitCharged {
                rate,
                quantity,
                quantity_basis,
            } => rate.charge(*quantity, quantity_basis),
        }
    }

    /// Round once at the posting boundary under the registered `RoundingPolicy`
    /// and return both minor units and exact signed residual (`input == money + residual`).
    pub fn post(&self) -> Result<Posting, MoneyError> {
        self.exact_money()?.post()
    }
}

/// One classified leg carried inside an `EconomicEvent`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EconomicEventLeg {
    pub leg_id: String,
    pub kind: EconomicLegKind,
    pub side: PostingSide,
    pub account: AccountCode,
    pub amount: EconomicLegAmount,
    pub freight_role: Option<FreightRole>,
    pub carrier: Option<CarrierRelationship>,
    pub freight_leg_class: Option<FreightLegClass>,
    pub lot: Option<LotRef>,
}

/// Validation and serialization errors for `EconomicEvent`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EconomicEventError {
    InvalidEvent(&'static str),
    Money(MoneyError),
    Wire(String),
}

impl EconomicEventError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidEvent(_) | Self::Wire(_) => FQUARRY_REF_491,
            Self::Money(e) => e.code(),
        }
    }

    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::InvalidEvent(_) | Self::Wire(_) => 8,
            Self::Money(e) => e.exit_code(),
        }
    }
}

impl fmt::Display for EconomicEventError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEvent(msg) => write!(f, "{} (exit 8): {msg}", self.code()),
            Self::Money(err) => write!(f, "{err}"),
            Self::Wire(msg) => write!(f, "{} (exit 8): {msg}", self.code()),
        }
    }
}

impl std::error::Error for EconomicEventError {}

impl From<MoneyError> for EconomicEventError {
    fn from(value: MoneyError) -> Self {
        Self::Money(value)
    }
}

/// Canonical §25.4 `EconomicEvent` emitted by the §33.5 outbox and consumed by
/// `fquarry-runtime::fa_bridge::fold` without redefinition.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EconomicEvent {
    pub event_id: EconomicEventRef,
    pub effect_key: DomainEffectKey,
    pub transition_key: EffectTransitionKey,
    pub occurrence: OccurrenceId,
    pub entity: EntityId,
    pub source: SourceEventRef,
    pub custody: Option<CustodyTransferEventRef>,
    pub effective: PosixNanos,
    pub recorded_cut: EvidenceCutId,
    pub policy: PolicyRef,
    pub supersedes: Option<EconomicEventRef>,
    pub posting_mode: PostingMode,
    pub control_transfer_point: Option<ControlTransferPoint>,
    pub transfer_title_cutoff: Option<TransferTitleCutoff>,
    pub legs: Vec<EconomicEventLeg>,
}

impl EconomicEvent {
    /// Validate structural integrity, unique leg keys, non-self-supersession,
    /// compatible currency/scale across legs, and exact non-overflowing leg amounts.
    pub fn validate(&self) -> Result<(), EconomicEventError> {
        if self.supersedes.as_ref() == Some(&self.event_id) {
            return Err(EconomicEventError::InvalidEvent(
                "economic event cannot supersede itself",
            ));
        }
        if self.legs.is_empty() {
            return Err(EconomicEventError::InvalidEvent(
                "economic event must carry at least one classified leg",
            ));
        }
        let mut seen_leg_ids = BTreeSet::new();
        let mut expected_currency: Option<String> = None;
        let mut expected_scale: Option<u8> = None;
        for leg in &self.legs {
            if leg.leg_id.trim().is_empty() {
                return Err(EconomicEventError::InvalidEvent(
                    "economic event leg_id must be non-empty",
                ));
            }
            if !seen_leg_ids.insert(leg.leg_id.as_str()) {
                return Err(EconomicEventError::InvalidEvent(
                    "duplicate leg_id within economic event",
                ));
            }
            let exact = leg.amount.exact_money()?;
            if exact.amount() < ExactRatio::from_integer(0) {
                return Err(EconomicEventError::InvalidEvent(
                    "economic event leg amount must be nonnegative; encode direction via PostingSide",
                ));
            }
            let posted = exact.post()?;
            let basis = posted.money.basis();
            match (&expected_currency, expected_scale) {
                (None, None) => {
                    expected_currency = Some(basis.currency().as_str().to_owned());
                    expected_scale = Some(basis.decimal_places());
                }
                (Some(cur), Some(sc)) => {
                    if cur != basis.currency().as_str() || sc != basis.decimal_places() {
                        return Err(EconomicEventError::Money(MoneyError::IncompatibleBasis));
                    }
                }
                _ => unreachable!(),
            }
        }
        Ok(())
    }

    /// Domain-separated BLAKE3-256 digest over canonical JCS JSON bytes.
    pub fn digest(&self) -> Result<WireDigest, EconomicEventError> {
        self.validate()?;
        let bytes = to_jcs_bytes(self, DecodeBudget::standard())
            .map_err(|e| EconomicEventError::Wire(e.to_string()))?;
        let mut hasher = blake3::Hasher::new();
        hasher.update(ECONOMIC_EVENT_DOMAIN_TAG);
        hasher.update(&bytes);
        WireDigest::parse_hex(hasher.finalize().to_hex().as_str())
            .map_err(|e| EconomicEventError::Wire(e.to_string()))
    }
}
