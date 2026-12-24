//! Effective time, knowledge time, and recorded membership are separate axes
//! (BD-004, ADR-CORE-03). No function reads or advances a host clock.
//! Witness identifiers and calendar offsets are supplied evidence. This module
//! checks consistency, not signatures or the truth of a time-zone database.
//! BD-009 owns authenticated journal membership and replay receipts.

use crate::ids::{EvidenceCutId, GapSetRef, SiteCalendarId, WitnessRef, WorldRef};
use crate::refusal::RefusalCode;
use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{DecodeBudget, to_jcs_bytes};
use fquarry_wire::exact::{ExactU128, PosixNanos};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

pub const FQUARRY_REF_205: &str = RefusalCode::Ref205.as_str();
pub const FQUARRY_REF_309: &str = RefusalCode::Ref309.as_str();
const NANOS_PER_SECOND: i128 = 1_000_000_000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TimeError {
    Unverified(&'static str),
    Invalid(String),
    Incomplete,
}
impl TimeError {
    pub const fn code(&self) -> &'static str {
        match self {
            Self::Incomplete => FQUARRY_REF_309,
            _ => FQUARRY_REF_205,
        }
    }
    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::Incomplete => 4,
            _ => 8,
        }
    }
}
impl fmt::Display for TimeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.code())?;
        match self {
            Self::Unverified(reason) => f.write_str(reason),
            Self::Invalid(reason) => f.write_str(reason),
            Self::Incomplete => f.write_str("the requested source cut is incomplete"),
        }
    }
}
impl std::error::Error for TimeError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "IntervalFields")]
pub struct HalfOpenInterval {
    start: PosixNanos,
    end: PosixNanos,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct IntervalFields {
    start: PosixNanos,
    end: PosixNanos,
}
impl TryFrom<IntervalFields> for HalfOpenInterval {
    type Error = TimeError;
    fn try_from(value: IntervalFields) -> Result<Self, Self::Error> {
        Self::new(value.start, value.end)
    }
}
impl HalfOpenInterval {
    pub fn new(start: PosixNanos, end: PosixNanos) -> Result<Self, TimeError> {
        if start >= end {
            return Err(TimeError::Invalid("interval must have start < end".into()));
        }
        Ok(Self { start, end })
    }
    pub const fn start(self) -> PosixNanos {
        self.start
    }
    pub const fn end(self) -> PosixNanos {
        self.end
    }
    pub fn contains(self, instant: PosixNanos) -> bool {
        self.start <= instant && instant < self.end
    }
}
pub type TimeWindow = HalfOpenInterval;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AggClock {
    Event,
    Hour,
    Day,
    Week,
    Quarter,
    Year,
}
/// Declaration order is logical cut order in section 9.4, never host task order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum EventPhase {
    Matured,
    Observation,
    EvidenceCut,
    Admission,
    Commit,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AggTime {
    pub tick: ExactU128,
    pub phase: EventPhase,
    pub sequence: ExactU128,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum AvailabilityBound {
    Witnessed { at: PosixNanos, witness: WitnessRef },
    Unknown,
}
impl AvailabilityBound {
    pub fn instant(&self) -> Result<PosixNanos, TimeError> {
        match self {
            Self::Witnessed { at, .. } => Ok(*at),
            Self::Unknown => Err(TimeError::Unverified("first availability is unknown")),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalPosition {
    pub sequence: ExactU128,
    pub frame: WireDigest,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "TemporalStampInput")]
pub struct TemporalStamp {
    pub valid: HalfOpenInterval,
    pub observed_at: PosixNanos,
    pub first_available: AvailabilityBound,
    pub recorded_at: JournalPosition,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct TemporalStampInput {
    valid: HalfOpenInterval,
    observed_at: PosixNanos,
    first_available: AvailabilityBound,
    recorded_at: JournalPosition,
}

impl TryFrom<TemporalStampInput> for TemporalStamp {
    type Error = TimeError;

    fn try_from(input: TemporalStampInput) -> Result<Self, Self::Error> {
        let stamp = Self {
            valid: input.valid,
            observed_at: input.observed_at,
            first_available: input.first_available,
            recorded_at: input.recorded_at,
        };
        stamp.validate_chronology()?;
        Ok(stamp)
    }
}

impl TemporalStamp {
    /// Enforce `first_available >= observed_at` whenever availability is witnessed.
    pub fn validate_chronology(&self) -> Result<(), TimeError> {
        if let AvailabilityBound::Witnessed { at, .. } = self.first_available
            && at < self.observed_at
        {
            return Err(TimeError::Unverified(
                "availability precedes the observation",
            ));
        }
        Ok(())
    }
}
/// Caller-supplied membership avoids sequence-only inclusion of a journal fork.
/// BD-009 must authenticate the head and frames before supplying this projection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecordedMembership {
    head: WireDigest,
    frames: BTreeMap<ExactU128, WireDigest>,
}
impl RecordedMembership {
    pub fn new(
        head: WireDigest,
        positions: impl IntoIterator<Item = JournalPosition>,
    ) -> Result<Self, TimeError> {
        let mut frames = BTreeMap::new();
        let mut digests = BTreeSet::new();
        for position in positions {
            if !digests.insert(position.frame.clone())
                || frames.insert(position.sequence, position.frame).is_some()
            {
                return Err(TimeError::Invalid("duplicate journal membership".into()));
            }
        }
        if frames.last_key_value().map(|(_, digest)| digest) != Some(&head) {
            return Err(TimeError::Unverified(
                "recorded head is not the final member",
            ));
        }
        Ok(Self { head, frames })
    }
    pub fn head(&self) -> &WireDigest {
        &self.head
    }
    pub fn contains(&self, position: &JournalPosition) -> bool {
        self.frames.get(&position.sequence) == Some(&position.frame)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum CutCompleteness {
    Verified { witness: WitnessRef },
    Partial { gaps: GapSetRef },
    Unknown,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EvidenceCutFields {
    pub world: WorldRef,
    pub valid_at: PosixNanos,
    pub known_at: AvailabilityBound,
    pub recorded_head: WireDigest,
    pub calendar: SiteCalendarId,
    pub source_cut: WireDigest,
    pub completeness: CutCompleteness,
}
/// The digest binds every field, including world and completeness; it upgrades no evidence.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "CutRecord")]
pub struct EvidenceCut {
    id: EvidenceCutId,
    fields: EvidenceCutFields,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CutRecord {
    id: EvidenceCutId,
    fields: EvidenceCutFields,
}
impl TryFrom<CutRecord> for EvidenceCut {
    type Error = TimeError;
    fn try_from(record: CutRecord) -> Result<Self, Self::Error> {
        let cut = Self::new(record.fields)?;
        if cut.id != record.id {
            return Err(TimeError::Unverified(
                "cut identity does not match its fields",
            ));
        }
        Ok(cut)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ExclusionReason {
    OutsideValidInterval,
    NotYetAvailable,
    NotRecordedAtHead,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Eligibility {
    Included,
    Excluded(ExclusionReason),
}
impl EvidenceCut {
    pub fn new(fields: EvidenceCutFields) -> Result<Self, TimeError> {
        let canonical = to_jcs_bytes(&fields, DecodeBudget::standard())
            .map_err(|error| TimeError::Invalid(error.to_string()))?;
        let mut hash = blake3::Hasher::new();
        hash.update(b"fquarry.evidence-cut.v1\0");
        hash.update(&canonical);
        let id = EvidenceCutId::new(hash.finalize().to_hex().as_ref())
            .map_err(|error| TimeError::Invalid(error.to_string()))?;
        Ok(Self { id, fields })
    }
    pub fn id(&self) -> &EvidenceCutId {
        &self.id
    }
    pub fn fields(&self) -> &EvidenceCutFields {
        &self.fields
    }
    /// Individual eligibility can be reported on partial cuts; exhaustive consumers use this guard.
    pub fn require_complete(&self) -> Result<(), TimeError> {
        match &self.fields.completeness {
            CutCompleteness::Verified { .. } => Ok(()),
            CutCompleteness::Partial { .. } | CutCompleteness::Unknown => {
                Err(TimeError::Incomplete)
            }
        }
    }
    pub fn eligibility(
        &self,
        stamp: &TemporalStamp,
        membership: &RecordedMembership,
    ) -> Result<Eligibility, TimeError> {
        if membership.head() != &self.fields.recorded_head {
            return Err(TimeError::Unverified(
                "membership belongs to a different head",
            ));
        }
        let known_at = self.fields.known_at.instant()?;
        // Validate stamp availability BEFORE testing `valid.contains(...)` so a
        // malformed stamp (`first_available < observed_at` or unknown availability)
        // refuses FQUARRY-REF-205 instead of hiding behind `OutsideValidInterval`.
        let first_available = stamp.first_available.instant()?;
        if first_available < stamp.observed_at {
            return Err(TimeError::Unverified(
                "availability precedes the observation",
            ));
        }
        if !stamp.valid.contains(self.fields.valid_at) {
            return Ok(Eligibility::Excluded(ExclusionReason::OutsideValidInterval));
        }
        if first_available > known_at {
            return Ok(Eligibility::Excluded(ExclusionReason::NotYetAvailable));
        }
        if !membership.contains(&stamp.recorded_at) {
            return Ok(Eligibility::Excluded(ExclusionReason::NotRecordedAtHead));
        }
        Ok(Eligibility::Included)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum DstFold {
    First,
    Second,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OffsetPeriod {
    pub utc: HalfOpenInterval,
    pub offset_seconds: i32,
}
/// One dated shift or closure of a site, in UTC. A shift across a clock change is an hour longer or shorter than
/// its local times suggest, so nothing recurs and nothing is inferred.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SitePeriod {
    pub name: String,
    pub utc: HalfOpenInterval,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalendarFields {
    pub id: SiteCalendarId,
    pub zone: String,
    pub tz_revision: String,
    pub witness: Option<WitnessRef>,
    pub offsets: Vec<OffsetPeriod>,
    /// Empty means that no shifts are pinned, not that the site is closed.
    pub shifts: Vec<SitePeriod>,
    pub holidays: Vec<SitePeriod>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SiteStatus<'a> {
    OnShift(&'a SitePeriod),
    Holiday(&'a SitePeriod),
    OffShift,
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "CalendarFields", into = "CalendarFields")]
pub struct SiteCalendar(CalendarFields);
impl From<SiteCalendar> for CalendarFields {
    fn from(calendar: SiteCalendar) -> Self {
        calendar.0
    }
}
impl TryFrom<CalendarFields> for SiteCalendar {
    type Error = TimeError;
    fn try_from(fields: CalendarFields) -> Result<Self, Self::Error> {
        Self::new(fields)
    }
}
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CalendarMapping {
    pub utc: PosixNanos,
    pub calendar: SiteCalendarId,
    pub tz_revision: String,
    pub offset_seconds: i32,
    pub fold: Option<DstFold>,
}
impl SiteCalendar {
    pub fn new(fields: CalendarFields) -> Result<Self, TimeError> {
        if fields.zone.trim().is_empty() || fields.tz_revision.trim().is_empty() {
            return Err(TimeError::Unverified(
                "calendar zone and revision are required",
            ));
        }
        if fields.offsets.is_empty() {
            return Err(TimeError::Unverified("calendar has no pinned UTC mapping"));
        }
        for period in &fields.offsets {
            if !(-86_400..=86_400).contains(&period.offset_seconds) {
                return Err(TimeError::Invalid("UTC offset exceeds one day".into()));
            }
        }
        for adjacent in fields.offsets.windows(2) {
            if adjacent[0].utc.end != adjacent[1].utc.start {
                return Err(TimeError::Unverified(
                    "calendar mappings overlap or have gaps",
                ));
            }
        }
        let (first, last) = (
            fields.offsets[0].utc,
            fields.offsets[fields.offsets.len() - 1].utc,
        );
        let mut site: Vec<_> = fields.shifts.iter().chain(&fields.holidays).collect();
        site.sort_unstable_by_key(|period| period.utc.start);
        for period in &site {
            if period.name.trim().is_empty()
                || period.utc.start < first.start
                || period.utc.end > last.end
            {
                return Err(TimeError::Unverified(
                    "a shift or holiday has no name or lies outside the pinned mapping",
                ));
            }
        }
        if site
            .windows(2)
            .any(|pair| pair[1].utc.start < pair[0].utc.end)
        {
            return Err(TimeError::Invalid(
                "site shifts and holidays overlap".into(),
            ));
        }
        Ok(Self(fields))
    }
    pub fn fields(&self) -> &CalendarFields {
        &self.0
    }
    /// What the pinned calendar says about the site at one instant. Without a witness, a pinned shift or coverage
    /// of the instant the answer is unknown, never "off shift".
    pub fn status_at(&self, instant: PosixNanos) -> Result<SiteStatus<'_>, TimeError> {
        if self.0.witness.is_none() {
            return Err(TimeError::Unverified("site calendar has no witness"));
        }
        if self.0.shifts.is_empty() {
            return Err(TimeError::Unverified("site calendar has no pinned shifts"));
        }
        if !self
            .0
            .offsets
            .iter()
            .any(|period| period.utc.contains(instant))
        {
            return Err(TimeError::Unverified(
                "instant is outside calendar coverage",
            ));
        }
        let at = |periods: &[SitePeriod]| periods.iter().position(|p| p.utc.contains(instant));
        Ok(match (at(&self.0.shifts), at(&self.0.holidays)) {
            (Some(shift), _) => SiteStatus::OnShift(&self.0.shifts[shift]),
            (None, Some(holiday)) => SiteStatus::Holiday(&self.0.holidays[holiday]),
            (None, None) => SiteStatus::OffShift,
        })
    }
    /// Local is a civil nanosecond coordinate; the offset and fold become evidence.
    pub fn map_local(
        &self,
        local: PosixNanos,
        fold: Option<DstFold>,
    ) -> Result<CalendarMapping, TimeError> {
        if self.0.witness.is_none() {
            return Err(TimeError::Unverified("calendar mapping has no witness"));
        }
        let mut candidates = Vec::new();
        for period in &self.0.offsets {
            let offset = i128::from(period.offset_seconds) * NANOS_PER_SECOND;
            // If `local - offset` overflows i128, this offset period cannot
            // contain a valid UTC instant; continue checking remaining periods.
            let Some(utc) = local.0.checked_sub(offset).map(PosixNanos) else {
                continue;
            };
            if period.utc.contains(utc) {
                candidates.push((utc, period.offset_seconds));
            }
        }
        candidates.sort_unstable();
        let (candidate, resolved_fold) = match candidates.as_slice() {
            [only] if fold != Some(DstFold::Second) => (*only, None),
            [first, _] if fold == Some(DstFold::First) => (*first, fold),
            [_, second] if fold == Some(DstFold::Second) => (*second, fold),
            [] => {
                return Err(TimeError::Unverified(
                    "local time is outside coverage or in a DST gap",
                ));
            }
            _ => {
                return Err(TimeError::Unverified(
                    "local time needs an unambiguous DST fold",
                ));
            }
        };
        Ok(CalendarMapping {
            utc: candidate.0,
            calendar: self.0.id.clone(),
            tz_revision: self.0.tz_revision.clone(),
            offset_seconds: candidate.1,
            fold: resolved_fold,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ids::PublicCutRef;
    use proptest::prelude::*;
    fn digest(character: char) -> WireDigest {
        WireDigest::parse_hex(&character.to_string().repeat(64)).unwrap()
    }
    fn interval(start: i128, end: i128) -> HalfOpenInterval {
        HalfOpenInterval::new(PosixNanos(start), PosixNanos(end)).unwrap()
    }
    fn witnessed(at: i128) -> AvailabilityBound {
        AvailabilityBound::Witnessed {
            at: PosixNanos(at),
            witness: WitnessRef::new("synthetic-time-witness").unwrap(),
        }
    }
    fn position(sequence: u128, frame: char) -> JournalPosition {
        JournalPosition {
            sequence: ExactU128(sequence),
            frame: digest(frame),
        }
    }
    fn membership() -> RecordedMembership {
        RecordedMembership::new(digest('b'), [position(1, 'a'), position(2, 'b')]).unwrap()
    }
    fn fields() -> EvidenceCutFields {
        EvidenceCutFields {
            world: WorldRef::Reality(PublicCutRef::new("synthetic-public-cut").unwrap()),
            valid_at: PosixNanos(50),
            known_at: witnessed(10),
            recorded_head: digest('b'),
            calendar: SiteCalendarId::new("synthetic-calendar-v1").unwrap(),
            source_cut: digest('c'),
            completeness: CutCompleteness::Verified {
                witness: WitnessRef::new("synthetic-roster-witness").unwrap(),
            },
        }
    }
    fn stamp() -> TemporalStamp {
        TemporalStamp {
            valid: interval(0, 100),
            observed_at: PosixNanos(5),
            first_available: witnessed(10),
            recorded_at: position(1, 'a'),
        }
    }
    #[test]
    fn intervals_are_half_open_and_invalid_wire_intervals_refuse() {
        let range = interval(10, 20);
        assert!(!range.contains(PosixNanos(9)));
        assert!(range.contains(PosixNanos(10)));
        assert!(range.contains(PosixNanos(19)));
        assert!(!range.contains(PosixNanos(20)));
        for raw in [
            r#"{"start":"10","end":"10"}"#,
            r#"{"start":"20","end":"10"}"#,
            r#"{"start":10,"end":"20"}"#,
        ] {
            assert!(serde_json::from_str::<HalfOpenInterval>(raw).is_err());
        }
        let bytes = to_jcs_bytes(&range, DecodeBudget::standard()).unwrap();
        assert_eq!(bytes, br#"{"end":"20","start":"10"}"#);
        let (decoded, canonical): (TimeWindow, _) =
            fquarry_wire::canonical::from_strict_json(&bytes, DecodeBudget::standard()).unwrap();
        assert_eq!((decoded, canonical), (range, bytes));
    }
    #[test]
    fn late_recovery_needs_both_a_later_knowledge_cut_and_recorded_membership() {
        // Valid at 50; observed at 5; available at 20; recovered into frame b.
        let mut recovered = stamp();
        recovered.first_available = witnessed(20);
        recovered.recorded_at = position(2, 'b');
        let prospective = EvidenceCut::new(fields()).unwrap();
        assert_eq!(
            prospective.eligibility(&recovered, &membership()).unwrap(),
            Eligibility::Excluded(ExclusionReason::NotYetAvailable)
        );
        let mut old_head = fields();
        old_head.known_at = witnessed(20);
        old_head.recorded_head = digest('a');
        let old_members = RecordedMembership::new(digest('a'), [position(1, 'a')]).unwrap();
        assert_eq!(
            EvidenceCut::new(old_head)
                .unwrap()
                .eligibility(&recovered, &old_members)
                .unwrap(),
            Eligibility::Excluded(ExclusionReason::NotRecordedAtHead)
        );
        let mut retrospective = fields();
        retrospective.known_at = witnessed(20);
        let retrospective = EvidenceCut::new(retrospective).unwrap();
        assert_eq!(
            retrospective
                .eligibility(&recovered, &membership())
                .unwrap(),
            Eligibility::Included
        );
        for _ in 0..2 {
            assert_eq!(
                EvidenceCut::new(prospective.fields().clone()).unwrap(),
                prospective
            );
            assert_eq!(
                EvidenceCut::new(retrospective.fields().clone()).unwrap(),
                retrospective
            );
        }
    }
    #[test]
    fn superseded_approval_keeps_its_predecessor_queryable() {
        // Predecessor applies [0,50); successor applies [50,100).
        let mut predecessor = stamp();
        predecessor.valid = interval(0, 50);
        let mut successor = stamp();
        successor.valid = interval(50, 100);
        successor.recorded_at = position(2, 'b');
        let after = EvidenceCut::new(fields()).unwrap();
        assert_eq!(
            after.eligibility(&predecessor, &membership()).unwrap(),
            Eligibility::Excluded(ExclusionReason::OutsideValidInterval)
        );
        assert_eq!(
            after.eligibility(&successor, &membership()).unwrap(),
            Eligibility::Included
        );
        let mut before = fields();
        before.valid_at = PosixNanos(49);
        let before = EvidenceCut::new(before).unwrap();
        assert_eq!(
            before.eligibility(&predecessor, &membership()).unwrap(),
            Eligibility::Included
        );
        assert_eq!(
            before.eligibility(&successor, &membership()).unwrap(),
            Eligibility::Excluded(ExclusionReason::OutsideValidInterval)
        );
    }
    #[test]
    fn same_sequence_on_another_fork_is_not_recorded_membership() {
        let mut other_fork = stamp();
        other_fork.recorded_at.frame = digest('f');
        let cut = EvidenceCut::new(fields()).unwrap();
        assert_eq!(
            cut.eligibility(&other_fork, &membership()).unwrap(),
            Eligibility::Excluded(ExclusionReason::NotRecordedAtHead)
        );
        let wrong_head = RecordedMembership::new(digest('f'), [position(2, 'f')]).unwrap();
        assert_eq!(
            cut.eligibility(&stamp(), &wrong_head).unwrap_err().code(),
            FQUARRY_REF_205
        );
        assert!(
            RecordedMembership::new(digest('b'), [position(1, 'a'), position(1, 'b')]).is_err()
        );
        assert!(
            RecordedMembership::new(digest('b'), [position(1, 'a'), position(2, 'a')]).is_err()
        );
        assert!(RecordedMembership::new(digest('b'), [position(1, 'a')]).is_err());
    }
    #[test]
    fn unknown_or_inconsistent_availability_never_becomes_visible() {
        let cut = EvidenceCut::new(fields()).unwrap();
        let mut unknown = stamp();
        unknown.first_available = AvailabilityBound::Unknown;
        let error = cut.eligibility(&unknown, &membership()).unwrap_err();
        assert_eq!((error.code(), error.exit_code()), (FQUARRY_REF_205, 8));
        // A time that an agent writes on its own record is input metadata: no value of it makes the record visible.
        for claimed in [i128::MIN, 0, 5, 9, 10, 11, i128::MAX] {
            unknown.observed_at = PosixNanos(claimed);
            let error = cut.eligibility(&unknown, &membership()).unwrap_err();
            assert_eq!((error.code(), error.exit_code()), (FQUARRY_REF_205, 8));
        }
        unknown.observed_at = stamp().observed_at;
        unknown.first_available = witnessed(4);
        let err_backwards = cut.eligibility(&unknown, &membership()).unwrap_err();
        assert_eq!(
            (err_backwards.code(), err_backwards.exit_code()),
            (FQUARRY_REF_205, 8)
        );
        // Regression (BD-004 review #4): malformed stamp (`first_available < observed_at`)
        // MUST still refuse FQUARRY-REF-205 even when `valid_at` is outside `stamp.valid`!
        let mut outside_and_backwards = unknown.clone();
        outside_and_backwards.valid = interval(0, 10); // cut.valid_at is 50 (outside [0, 10))
        let err_outside = cut
            .eligibility(&outside_and_backwards, &membership())
            .unwrap_err();
        assert_eq!(
            (err_outside.code(), err_outside.exit_code()),
            (FQUARRY_REF_205, 8)
        );
        // Strict JSON deserialization of TemporalStamp also enforces `first_available >= observed_at`.
        let raw_bad_stamp = serde_json::to_vec(&outside_and_backwards).unwrap();
        assert!(
            fquarry_wire::canonical::from_strict_json::<TemporalStamp>(
                &raw_bad_stamp,
                DecodeBudget::standard(),
            )
            .is_err()
        );
        let mut unknown_cut = fields();
        unknown_cut.known_at = AvailabilityBound::Unknown;
        let err_cut = EvidenceCut::new(unknown_cut)
            .unwrap()
            .eligibility(&stamp(), &membership())
            .unwrap_err();
        assert_eq!((err_cut.code(), err_cut.exit_code()), (FQUARRY_REF_205, 8));
    }

    #[test]
    fn map_local_ignores_overflow_in_unrelated_offset_period() {
        // Regression (BD-004 review #3): when `local` is near `i128::MIN`, an unrelated
        // period with a positive offset overflows `local - offset`, yet the second period
        // with a negative offset holds the unique valid UTC match and MUST succeed!
        let offset_pos = 3_600_i32;
        let offset_neg = -3_600_i32;
        let neg_ns = i128::from(offset_neg) * NANOS_PER_SECOND;
        let target_local = PosixNanos(i128::MIN + 1_000);
        let expected_utc = PosixNanos(target_local.0 - neg_ns);
        let split_utc = expected_utc.0 - 10_000;
        let cal = SiteCalendar::new(CalendarFields {
            id: SiteCalendarId::new("synthetic-overflow-cal").unwrap(),
            zone: "Etc/Synthetic".into(),
            tz_revision: "synthetic-v1".into(),
            witness: Some(WitnessRef::new("synthetic-cal-witness").unwrap()),
            offsets: vec![
                OffsetPeriod {
                    utc: interval(i128::MIN, split_utc),
                    offset_seconds: offset_pos,
                },
                OffsetPeriod {
                    utc: interval(split_utc, split_utc + 100_000),
                    offset_seconds: offset_neg,
                },
            ],
            shifts: Vec::new(),
            holidays: Vec::new(),
        })
        .unwrap();
        let mapped = cal
            .map_local(target_local, None)
            .expect("unrelated period overflow must not abort valid match");
        assert_eq!(mapped.utc, expected_utc);
        assert_eq!(mapped.offset_seconds, offset_neg);
    }
    #[test]
    fn incomplete_cut_retains_disposition_and_requires_degraded_exit() {
        for completeness in [
            CutCompleteness::Unknown,
            CutCompleteness::Partial {
                gaps: GapSetRef::new("synthetic-missing-source").unwrap(),
            },
        ] {
            let mut data = fields();
            data.completeness = completeness.clone();
            let cut = EvidenceCut::new(data).unwrap();
            assert_eq!(&cut.fields().completeness, &completeness);
            let error = cut.require_complete().unwrap_err();
            assert_eq!((error.code(), error.exit_code()), (FQUARRY_REF_309, 4));
            assert_eq!(
                cut.eligibility(&stamp(), &membership()).unwrap(),
                Eligibility::Included
            );
        }
        assert!(
            EvidenceCut::new(fields())
                .unwrap()
                .require_complete()
                .is_ok()
        );
    }
    #[test]
    fn cut_identity_binds_every_axis_and_decode_detects_tampering() {
        let base = EvidenceCut::new(fields()).unwrap();
        let mut variants = Vec::new();
        let mut data = fields();
        data.world = WorldRef::Replay(crate::ids::LedgerCutRef::new("synthetic-replay").unwrap());
        variants.push(data);
        let mut data = fields();
        data.valid_at = PosixNanos(51);
        variants.push(data);
        let mut data = fields();
        data.known_at = witnessed(11);
        variants.push(data);
        let mut data = fields();
        data.recorded_head = digest('d');
        variants.push(data);
        let mut data = fields();
        data.calendar = SiteCalendarId::new("v2").unwrap();
        variants.push(data);
        let mut data = fields();
        data.source_cut = digest('d');
        variants.push(data);
        let mut data = fields();
        data.completeness = CutCompleteness::Unknown;
        variants.push(data);
        for variant in variants {
            assert_ne!(base.id(), EvidenceCut::new(variant).unwrap().id());
        }
        let raw = serde_json::to_string(&base).unwrap();
        assert_eq!(serde_json::from_str::<EvidenceCut>(&raw).unwrap(), base);
        let mut altered = serde_json::to_value(&base).unwrap();
        altered["fields"]["valid_at"] = serde_json::json!("51");
        assert!(serde_json::from_value::<EvidenceCut>(altered).is_err());
    }
    fn fallback_calendar() -> SiteCalendar {
        // Synthetic hand-pinned 2026 fall-back: 06:00Z changes -04:00 to -05:00.
        SiteCalendar::new(CalendarFields {
            id: SiteCalendarId::new("synthetic-fall-back-2026").unwrap(),
            zone: "America/New_York".into(),
            tz_revision: "synthetic-fixture-v1".into(),
            witness: Some(WitnessRef::new("synthetic-calendar-witness").unwrap()),
            offsets: vec![
                OffsetPeriod {
                    utc: interval(1_793_404_800_000_000_000, 1_793_512_800_000_000_000),
                    offset_seconds: -14_400,
                },
                OffsetPeriod {
                    utc: interval(1_793_512_800_000_000_000, 1_793_577_600_000_000_000),
                    offset_seconds: -18_000,
                },
            ],
            shifts: vec![],
            holidays: vec![],
        })
        .unwrap()
    }
    fn site_period(name: &str, start: i128, end: i128) -> SitePeriod {
        SitePeriod {
            name: name.into(),
            utc: interval(start * NANOS_PER_SECOND, end * NANOS_PER_SECOND),
        }
    }
    /// Local times by hand from the 2026 U.S. rule. Saturday 31 October, EDT: day 06:00 to 14:00 is 10:00Z to
    /// 18:00Z. The night shift starts 22:00 EDT = 02:00Z and ends Sunday 06:00 EST = 11:00Z, nine hours later.
    /// Sunday's closure, 08:00 to 18:00 EST, is 13:00Z to 23:00Z.
    fn staffed_calendar() -> CalendarFields {
        let mut data = fallback_calendar().fields().clone();
        data.shifts = vec![
            site_period("night", 1_793_498_400, 1_793_530_800),
            site_period("day", 1_793_440_800, 1_793_469_600),
        ];
        data.holidays = vec![site_period("closure", 1_793_538_000, 1_793_574_000)];
        data
    }
    #[test]
    fn site_shifts_and_holidays_follow_the_pinned_calendar_across_the_clock_change() {
        let calendar = SiteCalendar::new(staffed_calendar()).unwrap();
        let local = |seconds: i128, fold| {
            let at = PosixNanos(seconds * NANOS_PER_SECOND);
            calendar.map_local(at, fold).unwrap().utc
        };
        let name = |instant| match calendar.status_at(instant).unwrap() {
            SiteStatus::OnShift(period) | SiteStatus::Holiday(period) => period.name.clone(),
            SiteStatus::OffShift => "off".to_string(),
        };
        // Civil coordinates: midnight at the start of 31 October is 1_793_404_800, of 1 November 1_793_491_200.
        let (saturday, sunday) = (1_793_404_800, 1_793_491_200);
        let hour = 3_600;
        for (at, expected) in [
            (local(saturday + 6 * hour - 1, None), "off"),
            (local(saturday + 6 * hour, None), "day"),
            (local(saturday + 14 * hour, None), "off"),
            (local(saturday + 22 * hour, None), "night"),
            // Both occurrences of 01:30 belong to the same shift.
            (local(sunday + hour + 1_800, Some(DstFold::First)), "night"),
            (local(sunday + hour + 1_800, Some(DstFold::Second)), "night"),
            (local(sunday + 6 * hour - 1, None), "night"),
            (local(sunday + 6 * hour, None), "off"),
            (local(sunday + 8 * hour, None), "closure"),
            (local(sunday + 18 * hour, None), "off"),
        ] {
            assert_eq!(name(at), expected, "{at:?}");
        }
        assert!(matches!(
            calendar.status_at(local(sunday + 9 * hour, None)),
            Ok(SiteStatus::Holiday(_))
        ));
        let SiteStatus::OnShift(night) = calendar.status_at(local(sunday, None)).unwrap() else {
            panic!("midnight belongs to the night shift");
        };
        let worked = night.utc.end().0 - night.utc.start().0;
        assert_eq!(worked, 9 * hour * NANOS_PER_SECOND);
        let raw = serde_json::to_string(&calendar).unwrap();
        assert_eq!(
            serde_json::from_str::<SiteCalendar>(&raw).unwrap(),
            calendar
        );
    }
    #[test]
    fn unknown_site_hours_and_contradictory_periods_refuse() {
        let noon = PosixNanos(1_793_462_400 * NANOS_PER_SECOND);
        let refused = |data: CalendarFields, instant| {
            let error = SiteCalendar::new(data)
                .unwrap()
                .status_at(instant)
                .unwrap_err();
            assert_eq!((error.code(), error.exit_code()), (FQUARRY_REF_205, 8));
        };
        // A calendar that pins no shifts knows the time but not whether anyone is working.
        refused(fallback_calendar().fields().clone(), noon);
        let mut unwitnessed = staffed_calendar();
        unwitnessed.witness = None;
        refused(unwitnessed, noon);
        refused(
            staffed_calendar(),
            PosixNanos(1_793_577_600 * NANOS_PER_SECOND),
        );

        let day = (1_793_440_800, 1_793_469_600);
        for bad in [
            site_period(" ", 1_793_480_000, 1_793_480_001),
            site_period("before the mapping", 1_793_404_799, 1_793_404_801),
            site_period("after the mapping", 1_793_577_599, 1_793_577_601),
            site_period("overlaps the day shift", day.1 - 1, day.1 + 1),
            site_period("inside the day shift", day.0 + 1, day.1 - 1),
        ] {
            for as_holiday in [false, true] {
                let mut data = staffed_calendar();
                let periods = if as_holiday {
                    &mut data.holidays
                } else {
                    &mut data.shifts
                };
                periods.push(bad.clone());
                let raw = serde_json::to_value(&data).unwrap();
                assert_eq!(
                    SiteCalendar::new(data).unwrap_err().code(),
                    FQUARRY_REF_205,
                    "{bad:?}"
                );
                assert!(serde_json::from_value::<SiteCalendar>(raw).is_err());
            }
        }
        let mut touching = staffed_calendar();
        touching
            .shifts
            .push(site_period("evening", day.1, 1_793_498_400));
        assert!(
            SiteCalendar::new(touching).is_ok(),
            "one shift may start as another ends"
        );
    }
    #[test]
    fn two_dst_occurrences_have_independently_specified_cuts_on_replay() {
        let calendar = fallback_calendar();
        let local = PosixNanos(1_793_496_600_000_000_000);
        assert!(calendar.map_local(local, None).is_err());
        for (fold, utc) in [
            (DstFold::First, 1_793_511_000_000_000_000),
            (DstFold::Second, 1_793_514_600_000_000_000),
        ] {
            let mapped = calendar.map_local(local, Some(fold)).unwrap();
            assert_eq!(mapped.utc, PosixNanos(utc));
            assert_eq!(mapped.fold, Some(fold));
            let mut data = fields();
            data.valid_at = mapped.utc;
            data.calendar = mapped.calendar.clone();
            let cut = EvidenceCut::new(data).unwrap();
            let mut observation = stamp();
            observation.valid = interval(utc, utc + 1);
            for _ in 0..2 {
                let replay_mapping = calendar.map_local(local, Some(fold)).unwrap();
                let mut replay_fields = fields();
                replay_fields.valid_at = replay_mapping.utc;
                replay_fields.calendar = replay_mapping.calendar;
                let replay = EvidenceCut::new(replay_fields).unwrap();
                assert_eq!(replay.id(), cut.id());
                assert_eq!(
                    replay.eligibility(&observation, &membership()).unwrap(),
                    Eligibility::Included
                );
            }
        }
    }
    #[test]
    fn spring_gap_unwitnessed_and_invalid_calendar_mappings_refuse() {
        let mut data = fallback_calendar().fields().clone();
        data.offsets = vec![
            OffsetPeriod {
                utc: interval(1_772_928_000_000_000_000, 1_772_953_200_000_000_000),
                offset_seconds: -18_000,
            },
            OffsetPeriod {
                utc: interval(1_772_953_200_000_000_000, 1_773_014_400_000_000_000),
                offset_seconds: -14_400,
            },
        ];
        let spring = SiteCalendar::new(data).unwrap();
        let gap = PosixNanos(1_772_937_000_000_000_000);
        for fold in [None, Some(DstFold::First), Some(DstFold::Second)] {
            assert_eq!(
                spring.map_local(gap, fold).unwrap_err().code(),
                FQUARRY_REF_205
            );
        }
        let mut unwitnessed = fallback_calendar().fields().clone();
        unwitnessed.witness = None;
        assert!(
            SiteCalendar::new(unwitnessed)
                .unwrap()
                .map_local(PosixNanos(1_793_496_600_000_000_000), Some(DstFold::First))
                .is_err()
        );
        let mut overlap = fallback_calendar().fields().clone();
        overlap.offsets[1].utc = overlap.offsets[0].utc;
        assert!(SiteCalendar::new(overlap.clone()).is_err());
        assert!(
            serde_json::from_value::<SiteCalendar>(serde_json::to_value(overlap).unwrap()).is_err()
        );
        let mut excessive = fallback_calendar().fields().clone();
        excessive.offsets[0].offset_seconds = 86_401;
        assert!(
            serde_json::from_value::<SiteCalendar>(serde_json::to_value(excessive).unwrap())
                .is_err()
        );
        let raw = serde_json::to_string(&spring).unwrap();
        assert_eq!(serde_json::from_str::<SiteCalendar>(&raw).unwrap(), spring);
    }
    #[test]
    fn event_order_is_logical_and_canonical_not_a_host_timeout() {
        let phases = [
            EventPhase::Matured,
            EventPhase::Observation,
            EventPhase::EvidenceCut,
            EventPhase::Admission,
            EventPhase::Commit,
        ];
        let times: Vec<_> = phases
            .iter()
            .map(|&phase| AggTime {
                tick: ExactU128(1),
                phase,
                sequence: ExactU128(0),
            })
            .collect();
        assert!(times.windows(2).all(|pair| pair[0] < pair[1]));
        let raw = serde_json::to_string(&times[2]).unwrap();
        assert!(raw.contains("\"tick\":\"1\""));
        assert_eq!(serde_json::from_str::<AggTime>(&raw).unwrap(), times[2]);
        assert!(
            serde_json::from_str::<AggTime>(r#"{"tick":1,"phase":"Matured","sequence":"0"}"#)
                .is_err()
        );
    }
    proptest! {
        /// One instant, read off the clocks of two display zones, selects the same cut and the same records.
        #[test]
        fn display_zone_shift_preserves_the_utc_selection(
            here in -43_200i32..50_400,
            there in -43_200i32..50_400,
            seconds in -1_000_000i64..1_000_000,
            start in -12i128..4,
        ) {
            let utc = i128::from(seconds) * NANOS_PER_SECOND;
            let selected = |offset_seconds: i32| {
                let mut data = fallback_calendar().fields().clone();
                data.offsets = vec![OffsetPeriod {
                    utc: interval(-10_000_000_000_000_000, 10_000_000_000_000_000),
                    offset_seconds,
                }];
                let local = PosixNanos(utc + i128::from(offset_seconds) * NANOS_PER_SECOND);
                let mapped = SiteCalendar::new(data).unwrap().map_local(local, None).unwrap();
                let mut cut = fields();
                cut.valid_at = mapped.utc;
                EvidenceCut::new(cut).unwrap()
            };
            let cuts = [selected(here), selected(there)];
            prop_assert_eq!(cuts[0].fields().valid_at, PosixNanos(utc));
            prop_assert_eq!(&cuts[0], &cuts[1]);
            // Valid for ten nanoseconds from `start`, relative to the instant.
            let mut record = stamp();
            record.valid = interval(utc + start, utc + start + 10);
            for cut in &cuts {
                let eligibility = cut.eligibility(&record, &membership()).unwrap();
                prop_assert_eq!(eligibility == Eligibility::Included, (-9..=0).contains(&start));
            }
        }
    }
}
