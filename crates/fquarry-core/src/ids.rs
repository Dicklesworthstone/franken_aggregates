//! Opaque domain identities shared by core quantities, cuts and pure kernels.
//!
//! Identity is exact, case-sensitive text: no trimming, normalization or alias
//! lookup occurs here. Possessing an ID is neither evidence nor authorization.

use std::fmt;

use serde::{Deserialize, Serialize};

/// The identifier failed syntax validation before becoming a domain reference.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum IdErrorKind {
    Empty,
    Whitespace,
    ControlCharacter,
}

/// An invalid ID never embeds its input in diagnostics, which may cross scopes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct IdError {
    pub id_type: &'static str,
    pub kind: IdErrorKind,
}

impl fmt::Display for IdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let reason = match self.kind {
            IdErrorKind::Empty => "must not be empty",
            IdErrorKind::Whitespace => "must not contain whitespace",
            IdErrorKind::ControlCharacter => "must not contain control characters",
        };
        write!(f, "{} {reason}", self.id_type)
    }
}

impl std::error::Error for IdError {}

pub(crate) fn validate_id(value: &str, id_type: &'static str) -> Result<(), IdError> {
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

/// Declare identity-only newtypes over exact text. Every identity-only name in this crate comes from
/// here, so all of them refuse empty, whitespace and control characters on construction and decode.
macro_rules! opaque_ids {
    ($($(#[$meta:meta])* $name:ident),+ $(,)?) => {
        $(
            $(#[$meta])*
            #[derive(
                Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, ::serde::Serialize,
            )]
            #[serde(transparent)]
            pub struct $name(String);

            impl $name {
                pub fn new(value: &str) -> Result<Self, $crate::ids::IdError> {
                    $crate::ids::validate_id(value, stringify!($name))?;
                    Ok(Self(value.to_owned()))
                }

                pub fn as_str(&self) -> &str {
                    &self.0
                }
            }

            impl ::std::fmt::Display for $name {
                fn fmt(&self, f: &mut ::std::fmt::Formatter<'_>) -> ::std::fmt::Result {
                    f.write_str(self.as_str())
                }
            }

            impl AsRef<str> for $name {
                fn as_ref(&self) -> &str {
                    self.as_str()
                }
            }

            impl ::std::str::FromStr for $name {
                type Err = $crate::ids::IdError;

                fn from_str(value: &str) -> Result<Self, Self::Err> {
                    Self::new(value)
                }
            }

            impl<'de> ::serde::Deserialize<'de> for $name {
                fn deserialize<D: ::serde::Deserializer<'de>>(
                    deserializer: D,
                ) -> Result<Self, D::Error> {
                    let value = <String as ::serde::Deserialize>::deserialize(deserializer)?;
                    Self::new(&value).map_err(::serde::de::Error::custom)
                }
            }
        )+
    };
}
pub(crate) use opaque_ids;

opaque_ids! {
    /// A comparable sales stratum resolved by the caller across both populations.
    SalesStratumId,
    /// Registered dimensional unit and edition.
    UnitId,
    /// Registered conversion or measurement card.
    CardId,
    /// Claim identity, resolved under the caller's evidence scope.
    ClaimId,
    /// Physical, spatial and temporal support identity.
    SupportId,
    /// Identity of the flow counted by a quantity.
    CountedFlowId,
    /// Immutable evidence-cut identity, including its world and completeness.
    EvidenceCutId,
    /// Pinned site calendar and time-zone mapping.
    SiteCalendarId,
    /// Registered test or measurement method and its edition.
    MethodEditionId,
    /// Registered sieve series, distinct from aperture or a mesh label.
    SieveSeriesId,
    /// Independent witness reference; its existence does not verify the witness.
    WitnessRef,
    /// Identified gaps in an incomplete source cut.
    GapSetRef,
    /// Version of a domain record, distinct from its first availability.
    RevisionId,
    /// Exact request identity used to resolve retries.
    OccurrenceId,
    /// Business-effect identity, shared across its authorized transitions.
    DomainEffectKey,
    /// One authorized transition of a business effect.
    EffectTransitionKey,
    /// Simulation run identity.
    SimRunId,
    /// Simulation-world identity within a run.
    SimWorldId,
    /// Immutable ledger cut selected for read-only replay.
    LedgerCutRef,
    /// Tenant identity, not an authorization grant.
    TenantId,
    /// Tenant data grant reference, verified by the authority boundary.
    DataGrantId,
    /// Public evidence cut selected for Reality analysis.
    PublicCutRef,
    /// Realization shared by paired exogenous innovations.
    RealizationId,
    /// Scenario-defined exogenous process.
    ExogenousProcessId,
    /// Stable entity identity within a scenario.
    EntityId,
    /// Scenario opportunity independent of policy actions and scheduler order.
    ScenarioOpportunityId,
    /// Namespace identity; the namespace kind remains a separate required axis.
    RngNamespaceId,
    /// Parallel profile reference, requiring runtime admission before execution.
    DeterministicParallelProfileRef,
    /// Thread-count-independent logical partition specification.
    LogicalPartitionSpecRef,
    /// Fixed reduction tree specification.
    ReductionTreeRef,
    /// Intermediate accumulator range proof reference.
    AccumulatorProofRef,
    /// Logical cancellation/checkpoint rule reference.
    LogicalCancellationRuleRef,
    /// Independent verification receipt reference.
    VerificationReceiptId,
    /// Compiled geography artifact identity (`BD-006`, §10.4).
    GeoArtifactId,
    /// Optional spatial or market cluster identity (`BD-006`, §10.4).
    ClusterId,
}

/// Domain world identity (ADR-AUTH-01); each variant preserves its own cut/grant.
///
/// The envelope receives only `wire_world()`. This projection neither converts
/// evidence across worlds nor grants permission to perform an effect.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum WorldRef {
    Sim(SimRunId, SimWorldId),
    Replay(LedgerCutRef),
    Shadow(TenantId, DataGrantId),
    Reality(PublicCutRef),
}

impl WorldRef {
    pub const fn wire_world(&self) -> fquarry_wire::WorldRef {
        match self {
            Self::Sim(..) => fquarry_wire::WorldRef::Sim,
            Self::Replay(..) => fquarry_wire::WorldRef::Replay,
            Self::Shadow(..) => fquarry_wire::WorldRef::Shadow,
            Self::Reality(..) => fquarry_wire::WorldRef::Reality,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fquarry_wire::canonical::{DecodeBudget, from_strict_json, to_jcs_bytes};

    #[test]
    fn opaque_ids_preserve_identity_and_reject_blank_or_control_inputs() {
        let id = ClaimId::new("claim:site-7/lot-3@r2").unwrap();
        assert_eq!(id.as_str(), "claim:site-7/lot-3@r2");
        assert_eq!(id.to_string().parse::<ClaimId>().unwrap(), id);
        assert_ne!(
            ClaimId::new("claim:A").unwrap(),
            ClaimId::new("claim:a").unwrap()
        );
        for value in ["", " ", " x", "x ", "x y", "x\u{a0}y", "x\n", "x\0y"] {
            assert!(
                ClaimId::new(value).is_err(),
                "accepted invalid ID {value:?}"
            );
            let json = serde_json::to_string(value).unwrap();
            assert!(serde_json::from_str::<ClaimId>(&json).is_err());
        }
        for json in ["null", "1", "[]", "{}"] {
            assert!(serde_json::from_str::<ClaimId>(json).is_err());
        }
    }

    #[test]
    fn identities_are_not_unicode_normalized() {
        let composed = EntityId::new("entity:\u{00e9}").unwrap();
        let decomposed = EntityId::new("entity:e\u{0301}").unwrap();
        assert_ne!(composed, decomposed);
        assert_ne!(
            serde_json::to_vec(&composed).unwrap(),
            serde_json::to_vec(&decomposed).unwrap()
        );
    }

    #[test]
    fn all_world_variants_have_known_canonical_bytes_and_matching_wire_tags() {
        let cases = [
            (
                WorldRef::Sim(
                    SimRunId::new("run-1").unwrap(),
                    SimWorldId::new("world-1").unwrap(),
                ),
                r#"{"Sim":["run-1","world-1"]}"#,
                fquarry_wire::WorldRef::Sim,
            ),
            (
                WorldRef::Replay(LedgerCutRef::new("cut-1").unwrap()),
                r#"{"Replay":"cut-1"}"#,
                fquarry_wire::WorldRef::Replay,
            ),
            (
                WorldRef::Shadow(
                    TenantId::new("tenant-1").unwrap(),
                    DataGrantId::new("grant-1").unwrap(),
                ),
                r#"{"Shadow":["tenant-1","grant-1"]}"#,
                fquarry_wire::WorldRef::Shadow,
            ),
            (
                WorldRef::Reality(PublicCutRef::new("public-1").unwrap()),
                r#"{"Reality":"public-1"}"#,
                fquarry_wire::WorldRef::Reality,
            ),
        ];
        for (world, expected, tag) in cases {
            let encoded = to_jcs_bytes(&world, DecodeBudget::standard()).unwrap();
            assert_eq!(encoded, expected.as_bytes());
            let (decoded, canonical): (WorldRef, _) =
                from_strict_json(&encoded, DecodeBudget::standard()).unwrap();
            assert_eq!(decoded, world);
            assert_eq!(canonical, encoded);
            assert_eq!(world.wire_world(), tag);
        }
    }

    #[test]
    fn world_payloads_cannot_deserialize_unvalidated_or_wrong_variant_ids() {
        for json in [
            r#"{"Sim":["","world-1"]}"#,
            r#"{"Shadow":["tenant-1"," "]}"#,
            r#"{"Reality":""}"#,
            r#"{"Reality":1}"#,
            r#"{"Replay":["cut-1","extra"]}"#,
            r#"{"Other":"cut-1"}"#,
        ] {
            assert!(serde_json::from_str::<WorldRef>(json).is_err());
        }
    }

    #[test]
    fn effect_and_occurrence_identities_are_independent() {
        let effect = DomainEffectKey::new("ticket-42").unwrap();
        let first_attempt = OccurrenceId::new("attempt-1").unwrap();
        let retry_attempt = first_attempt.clone();
        let reserve = EffectTransitionKey::new("ticket-42:reserve").unwrap();
        let fulfil = EffectTransitionKey::new("ticket-42:fulfil:1").unwrap();
        assert_eq!(first_attempt, retry_attempt);
        assert_ne!(reserve, fulfil);
        assert_eq!(effect.as_str(), "ticket-42");
    }

    #[test]
    fn revisions_effect_keys_and_occurrences_have_one_canonical_form() {
        fn round_trip<T>(id: &T, expected: &str)
        where
            T: Serialize + for<'de> Deserialize<'de> + PartialEq + std::fmt::Debug,
        {
            let encoded = to_jcs_bytes(id, DecodeBudget::standard()).unwrap();
            assert_eq!(encoded, expected.as_bytes());
            let (decoded, canonical): (T, _) =
                from_strict_json(&encoded, DecodeBudget::standard()).unwrap();
            assert_eq!((&decoded, canonical), (id, encoded));
        }
        round_trip(&RevisionId::new("revision-3").unwrap(), r#""revision-3""#);
        round_trip(
            &DomainEffectKey::new("ticket-42").unwrap(),
            r#""ticket-42""#,
        );
        round_trip(
            &EffectTransitionKey::new("ticket-42:fulfil:1").unwrap(),
            r#""ticket-42:fulfil:1""#,
        );
        round_trip(&OccurrenceId::new("attempt-1").unwrap(), r#""attempt-1""#);
    }
}
