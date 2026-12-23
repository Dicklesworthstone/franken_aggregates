//! Check of a witnessed forecast panel (BD-009, GATE-AUTH-04, §33.5, §33.9).
//!
//! The reporter supplies a journal of forecasts and a scorecard. Everything that judges them comes from
//! elsewhere: the panel frozen before the first forecast, the intake witness's roster and signed
//! checkpoint, and the archive of what was published. The first check that fails names its §33.5
//! outcome, and then no score is returned.
//!
//! Every event is binary, "the first release is above the threshold", and a forecast `p` of it scores
//! `(p - o)^2` with `o` 1 or 0 (Brier).

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::exact::{ExactRatio, ExactU128, PosixNanos};
use serde::{Deserialize, Serialize, de::DeserializeOwned};

use crate::gates::trust_root::TrustRoot;
use crate::journal_replay::{
    JournalReplayError, JournalReplayExpectation, JournalReplayReport, JournalTerminal, Phase,
    REPLAY_BUDGET, ReplayContext, WitnessCheckpoint, authenticate_checkpoint, claimed_terminal,
    identifier, strict, verify_with_record_checks,
};
use crate::known_answers::blake3_wire_digest;

pub const FORECAST_PANEL_SCHEMA: &str = "fquarry.forecast-panel.v1";
pub const RELEASE_ARCHIVE_SCHEMA: &str = "fquarry.release-archive.v1";
pub const SCORECARD_SCHEMA: &str = "fquarry.forecast-scorecard.v1";
pub const FORECAST_RECORD_SCHEMA: &str = "fquarry.forecast-record.v1";
const REPORT_SCHEMA: &str = "fquarry.forecast-replay-report.v1";
const MAX_ENTRIES: usize = 4096;

/// Who owes which forecast, frozen outside the reporter before the first one is entered.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ForecastPanel {
    pub schema: String,
    pub context: ReplayContext,
    pub opportunities: Vec<Opportunity>,
}

/// One event, and everyone who owes a forecast of it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opportunity {
    pub id: String,
    pub authors: Vec<String>,
    pub unit: String,
    pub threshold: ExactRatio,
    /// The chance that the registered comparator gives the event.
    pub baseline: ExactRatio,
    /// The witness must have the forecast before this instant.
    pub deadline: PosixNanos,
}

/// What was published, from sources that neither the authors nor the reporter control.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseArchive {
    pub schema: String,
    pub releases: Vec<Release>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Release {
    pub opportunity: String,
    /// 1 is the first publication, and every revision counts one further.
    pub vintage: ExactU128,
    pub unit: String,
    pub value: ExactRatio,
    /// Nobody can have known the value before this instant, as `source` shows.
    pub known_from: PosixNanos,
    pub source: String,
}

/// The reporter's own scores, which this check has to reproduce.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Scorecard {
    pub schema: String,
    pub scores: Vec<ScoreClaim>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScoreClaim {
    pub author: String,
    pub opportunity: String,
    pub vintage: ExactU128,
    pub unit: String,
    pub value: ExactRatio,
    pub brier: ExactRatio,
    /// The comparator's score minus the author's. A positive gain beats the comparator.
    pub gain: ExactRatio,
}

/// The semantics of one journal record.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct ForecastRecord {
    schema: String,
    author: String,
    opportunity: String,
    probability: ExactRatio,
    /// The author's own clock. No check relies on it.
    claimed_at: PosixNanos,
}

/// One score that this check computed and the reporter's scorecard agrees with.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ForecastScore {
    pub author: String,
    pub opportunity: String,
    pub probability: ExactRatio,
    /// The first release and where it comes from.
    pub value: ExactRatio,
    pub unit: String,
    pub source: String,
    pub occurred: bool,
    pub brier: ExactRatio,
    pub gain: ExactRatio,
}

/// A complete, witnessed and scored panel. Private fields keep anybody else from making one.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ForecastReplayReport {
    schema: String,
    outcome: &'static str,
    journal: JournalReplayReport,
    panel_digest: WireDigest,
    archive_digest: WireDigest,
    intake_upper: PosixNanos,
    scores: Vec<ForecastScore>,
    /// Forecasts that the journal records as refused. They count and have no score.
    refused: ExactU128,
}

impl ForecastReplayReport {
    pub const OUTCOME: &str = "VerifiedWithinScope";

    pub fn journal(&self) -> &JournalReplayReport {
        &self.journal
    }
    pub fn scores(&self) -> &[ForecastScore] {
        &self.scores
    }
    pub fn refused(&self) -> u128 {
        self.refused.value()
    }
}

/// Why a panel has no verified scores, as the outcomes of §33.5.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForecastReplayError {
    /// No witness signed an end of this journal, or only an earlier one.
    MissingTrustedTerminal(String),
    /// The witness did not have the forecast before its deadline and the first disclosure.
    UnwitnessedTime(String),
    /// A due outcome has no first release in the archive.
    SourceUnavailable(String),
    /// The bytes contradict an identity that was signed or frozen elsewhere.
    LineageMismatch(String),
    /// The journal does not cover what the signed terminal, the roster or the panel says there was.
    UnverifiableScope(String),
    /// The scorecard uses another edition than the first release.
    VintageDiscrepancy {
        forecast: String,
        first: u128,
        scored: u128,
    },
    /// The panel, the release and the scorecard disagree on the unit or the value.
    BasisDiscrepancy(String),
    /// The scorecard's arithmetic does not reproduce.
    ScoreDiscrepancy(String),
    /// An input is over its budget or not canonical.
    Input(JournalReplayError),
}

impl ForecastReplayError {
    /// The name of the outcome, or `None` when an input could not be read at all.
    pub const fn outcome(&self) -> Option<&'static str> {
        Some(match self {
            Self::MissingTrustedTerminal(_) => "MissingTrustedTerminal",
            Self::UnwitnessedTime(_) => "UnwitnessedTime",
            Self::SourceUnavailable(_) => "SourceUnavailable",
            Self::LineageMismatch(_) => "LineageMismatch",
            Self::UnverifiableScope(_) => "UnverifiableScope",
            Self::VintageDiscrepancy { .. } => "VintageDiscrepancy",
            Self::BasisDiscrepancy(_) => "BasisDiscrepancy",
            Self::ScoreDiscrepancy(_) => "ScoreDiscrepancy",
            Self::Input(_) => return None,
        })
    }

    pub const fn code(&self) -> &'static str {
        match self {
            Self::VintageDiscrepancy { .. } | Self::BasisDiscrepancy(_) => "FQUARRY-REF-222",
            Self::LineageMismatch(_) => "FQUARRY-REF-232",
            Self::MissingTrustedTerminal(_)
            | Self::UnverifiableScope(_)
            | Self::ScoreDiscrepancy(_) => "FQUARRY-REF-233",
            Self::UnwitnessedTime(_) => "FQUARRY-REF-308",
            Self::SourceUnavailable(_) => "FQUARRY-REF-309",
            Self::Input(error) => error.code(),
        }
    }

    pub const fn exit_code(&self) -> u8 {
        match self {
            Self::SourceUnavailable(_) => 4,
            _ => 8,
        }
    }
}

impl fmt::Display for ForecastReplayError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: ", self.code())?;
        if let Some(outcome) = self.outcome() {
            write!(f, "{outcome}: ")?;
        }
        match self {
            Self::MissingTrustedTerminal(why)
            | Self::UnwitnessedTime(why)
            | Self::SourceUnavailable(why)
            | Self::LineageMismatch(why)
            | Self::UnverifiableScope(why)
            | Self::BasisDiscrepancy(why)
            | Self::ScoreDiscrepancy(why) => f.write_str(why),
            Self::VintageDiscrepancy {
                forecast,
                first,
                scored,
            } => write!(
                f,
                "{forecast} is scored with edition {scored}, and edition {first} is the first"
            ),
            Self::Input(error) => f.write_str(error.reason()),
        }
    }
}

impl std::error::Error for ForecastReplayError {}

impl From<JournalReplayError> for ForecastReplayError {
    fn from(error: JournalReplayError) -> Self {
        let why = error.reason().to_owned();
        match error {
            JournalReplayError::Integrity(_) => Self::LineageMismatch(why),
            JournalReplayError::Coverage(_) => Self::UnverifiableScope(why),
            JournalReplayError::Chronology(_) => Self::UnwitnessedTime(why),
            JournalReplayError::Budget | JournalReplayError::Wire => Self::Input(error),
        }
    }
}

/// Decode a panel, an archive or a scorecard from its canonical bytes.
pub fn decode_forecast_input<T: DeserializeOwned + Serialize>(
    raw: &[u8],
) -> Result<T, JournalReplayError> {
    strict(raw)
}

fn is_chance(p: ExactRatio) -> bool {
    p.num() >= 0 && p.num().unsigned_abs() <= p.den()
}

fn well_formed(sound: bool) -> Result<(), JournalReplayError> {
    sound.then_some(()).ok_or(JournalReplayError::Wire)
}

/// At most `MAX_ENTRIES` items, no two alike.
fn distinct<T: Ord>(items: impl ExactSizeIterator<Item = T>) -> Result<(), JournalReplayError> {
    let count = items.len();
    if count > MAX_ENTRIES {
        return Err(JournalReplayError::Budget);
    }
    well_formed(items.collect::<BTreeSet<_>>().len() == count)
}

fn digest(value: &impl Serialize) -> Result<WireDigest, JournalReplayError> {
    Ok(blake3_wire_digest(&to_jcs_bytes(value, REPLAY_BUDGET)?))
}

impl ForecastPanel {
    fn validate(&self) -> Result<(), JournalReplayError> {
        distinct(self.opportunities.iter().map(|o| &o.id))?;
        well_formed(self.schema == FORECAST_PANEL_SCHEMA && !self.opportunities.is_empty())?;
        for opportunity in &self.opportunities {
            distinct(opportunity.authors.iter())?;
            well_formed(
                !opportunity.authors.is_empty()
                    && opportunity.authors.iter().all(|author| identifier(author))
                    && identifier(&opportunity.id)
                    && identifier(&opportunity.unit)
                    && is_chance(opportunity.baseline),
            )?;
        }
        Ok(())
    }
}

impl ReleaseArchive {
    fn validate(&self) -> Result<(), JournalReplayError> {
        distinct(
            self.releases
                .iter()
                .map(|r| (&r.opportunity, r.vintage.value())),
        )?;
        well_formed(
            self.schema == RELEASE_ARCHIVE_SCHEMA
                && self.releases.iter().all(|release| {
                    release.vintage.value() > 0
                        && [&release.opportunity, &release.unit, &release.source]
                            .into_iter()
                            .all(|text| identifier(text))
                }),
        )
    }

    /// The first publication. A revision never stands in for one that is missing.
    fn first(&self, opportunity: &str) -> Option<&Release> {
        self.releases
            .iter()
            .find(|r| r.opportunity == opportunity && r.vintage.value() == 1)
    }
}

/// Check a journal of forecasts against its witness, its panel and the first releases, and reproduce
/// the reporter's scores. The caller vouches that the expectation, the trust root, the panel and the
/// archive do not come from the reporter. No file is opened and no record is appended.
pub fn verify_forecast_replay(
    raw_bundle: &[u8],
    expected: &JournalReplayExpectation,
    trust: &TrustRoot,
    checkpoint: Option<&WitnessCheckpoint>,
    panel: &ForecastPanel,
    archive: &ReleaseArchive,
    scorecard: &Scorecard,
) -> Result<ForecastReplayReport, ForecastReplayError> {
    use ForecastReplayError::{
        LineageMismatch, MissingTrustedTerminal, ScoreDiscrepancy, SourceUnavailable,
        UnverifiableScope, UnwitnessedTime,
    };
    panel.validate()?;
    archive.validate()?;
    distinct(scorecard.scores.iter().map(|s| (&s.opportunity, &s.author)))?;
    well_formed(scorecard.schema == SCORECARD_SCHEMA)?;
    if panel.context != expected.context {
        return Err(UnverifiableScope(
            "the panel belongs to another cell, world or cut".into(),
        ));
    }

    let checkpoint = checkpoint
        .ok_or_else(|| MissingTrustedTerminal("no witness signed the end of the journal".into()))?;
    authenticate_checkpoint(checkpoint, expected, trust)
        .map_err(|error| MissingTrustedTerminal(error.reason().into()))?;
    same_end(
        claimed_terminal(raw_bundle)?.as_ref(),
        checkpoint.terminal.as_ref(),
    )?;

    let mut forecasts = Vec::new();
    let mut admitted = BTreeSet::new();
    let journal =
        verify_with_record_checks(raw_bundle, expected, trust, Some(checkpoint), |record| {
            if !record.applies_effect && admitted.contains(record.transition) {
                return Ok(()); // The same request again, which the journal answered with the original.
            }
            if record.phase != Phase::Reserved || record.predecessor.is_some() {
                return Err(JournalReplayError::Integrity(
                    "a forecast is entered once and never amended",
                ));
            }
            let forecast: ForecastRecord = strict(record.semantics)?;
            well_formed(
                forecast.schema == FORECAST_RECORD_SCHEMA && is_chance(forecast.probability),
            )?;
            if record.applies_effect {
                admitted.insert(record.transition.to_owned());
            }
            forecasts.push((forecast, record.applies_effect));
            Ok(())
        })?;

    let mut answers = BTreeMap::new();
    for (forecast, admitted) in &forecasts {
        let (author, id) = (forecast.author.as_str(), forecast.opportunity.as_str());
        let opportunity = panel
            .opportunities
            .iter()
            .find(|o| o.id == id)
            .ok_or_else(|| UnverifiableScope(format!("the panel has no opportunity `{id}`")))?;
        if !opportunity.authors.iter().any(|owing| owing == author) {
            return Err(LineageMismatch(format!(
                "`{author}` owes no forecast of `{id}`"
            )));
        }
        if answers
            .insert((id, author), (forecast, *admitted))
            .is_some()
        {
            return Err(LineageMismatch(format!("`{author}` forecast `{id}` twice")));
        }
    }
    for opportunity in &panel.opportunities {
        for author in &opportunity.authors {
            if !answers.contains_key(&(opportunity.id.as_str(), author.as_str())) {
                return Err(UnverifiableScope(format!(
                    "the journal has no forecast of `{}` by `{author}`",
                    opportunity.id
                )));
            }
        }
    }

    let intake = checkpoint
        .intake_upper
        .ok_or_else(|| UnwitnessedTime("the witness signed no intake time".into()))?;
    let mut claims: BTreeMap<_, _> = scorecard
        .scores
        .iter()
        .map(|claim| ((claim.opportunity.as_str(), claim.author.as_str()), claim))
        .collect();
    let mut scores = Vec::new();
    let mut refused = 0;
    for opportunity in &panel.opportunities {
        let id = opportunity.id.as_str();
        let first = archive.first(id);
        let bounds = [Some(opportunity.deadline), first.map(|r| r.known_from)];
        if let Some(bound) = bounds.into_iter().flatten().find(|bound| intake >= *bound) {
            return Err(UnwitnessedTime(format!(
                "the witness had the forecasts of `{id}` by {}, not before {}",
                intake.as_nanos(),
                bound.as_nanos()
            )));
        }
        for author in &opportunity.authors {
            let key = (id, author.as_str());
            let (forecast, admitted) = answers[&key];
            let claim = claims.remove(&key);
            if !admitted {
                if claim.is_some() {
                    return Err(ScoreDiscrepancy(format!(
                        "the forecast of `{id}` by `{author}` was refused and still has a score"
                    )));
                }
                refused += 1;
                continue;
            }
            let claim = claim.ok_or_else(|| {
                UnverifiableScope(format!("the scorecard leaves out `{author}` on `{id}`"))
            })?;
            let first =
                first.ok_or_else(|| SourceUnavailable(format!("`{id}` has no first release")))?;
            scores.push(score(opportunity, forecast, first, claim)?);
        }
    }
    if let Some((id, author)) = claims.keys().next() {
        return Err(ScoreDiscrepancy(format!(
            "`{author}` has a score on `{id}` and owes no forecast of it"
        )));
    }

    Ok(ForecastReplayReport {
        schema: REPORT_SCHEMA.into(),
        outcome: ForecastReplayReport::OUTCOME,
        journal,
        panel_digest: digest(panel)?,
        archive_digest: digest(archive)?,
        intake_upper: intake,
        scores,
        refused: ExactU128(refused),
    })
}

/// Compare the end that the reporter claims with the one that the witness signed.
fn same_end(
    claimed: Option<&JournalTerminal>,
    signed: Option<&JournalTerminal>,
) -> Result<(), ForecastReplayError> {
    let place = |end: Option<&JournalTerminal>| end.map(|end| end.sequence.value());
    match place(claimed).cmp(&place(signed)) {
        Ordering::Less => Err(ForecastReplayError::UnverifiableScope(
            "the journal stops before the end that the witness signed".into(),
        )),
        Ordering::Greater => Err(ForecastReplayError::MissingTrustedTerminal(
            "the witness signed an earlier end than the journal has".into(),
        )),
        Ordering::Equal if claimed != signed => Err(ForecastReplayError::LineageMismatch(
            "the witness signed another history of the same length".into(),
        )),
        Ordering::Equal => Ok(()),
    }
}

fn score(
    opportunity: &Opportunity,
    forecast: &ForecastRecord,
    first: &Release,
    claim: &ScoreClaim,
) -> Result<ForecastScore, ForecastReplayError> {
    use ForecastReplayError::{BasisDiscrepancy, Input, ScoreDiscrepancy, VintageDiscrepancy};
    let name = format!("`{}` on `{}`", forecast.author, opportunity.id);
    if claim.vintage != first.vintage {
        return Err(VintageDiscrepancy {
            forecast: name,
            first: first.vintage.value(),
            scored: claim.vintage.value(),
        });
    }
    if first.unit != opportunity.unit || claim.unit != opportunity.unit {
        return Err(BasisDiscrepancy(format!(
            "{name} is due in `{}`, published in `{}` and scored in `{}`",
            opportunity.unit, first.unit, claim.unit
        )));
    }
    if claim.value != first.value {
        return Err(BasisDiscrepancy(format!(
            "{name} is scored with {}, and {} was published",
            claim.value, first.value
        )));
    }
    let (occurred, own, gain) = brier_and_gain(opportunity, forecast.probability, first.value)
        .ok_or(Input(JournalReplayError::Budget))?;
    if (claim.brier, claim.gain) != (own, gain) {
        return Err(ScoreDiscrepancy(format!(
            "{name} scores {own} with a gain of {gain}, not {} and {}",
            claim.brier, claim.gain
        )));
    }
    Ok(ForecastScore {
        author: forecast.author.clone(),
        opportunity: opportunity.id.clone(),
        probability: forecast.probability,
        value: first.value,
        unit: first.unit.clone(),
        source: first.source.clone(),
        occurred,
        brier: own,
        gain,
    })
}

/// Whether the event occurred, the forecast's score and its gain on the comparator's score.
fn brier_and_gain(
    opportunity: &Opportunity,
    probability: ExactRatio,
    value: ExactRatio,
) -> Option<(bool, ExactRatio, ExactRatio)> {
    let occurred = minus(value, opportunity.threshold)?.num() > 0;
    let own = brier(probability, occurred)?;
    let gain = minus(brier(opportunity.baseline, occurred)?, own)?;
    Some((occurred, own, gain))
}

/// `a - b`, or `None` beyond 128 bits.
fn minus(a: ExactRatio, b: ExactRatio) -> Option<ExactRatio> {
    let across = |x: ExactRatio, y: ExactRatio| x.num().checked_mul(i128::try_from(y.den()).ok()?);
    let num = across(a, b)?.checked_sub(across(b, a)?)?;
    ExactRatio::reduced(num, a.den().checked_mul(b.den())?).ok()
}

fn brier(p: ExactRatio, occurred: bool) -> Option<ExactRatio> {
    let miss = minus(p, ExactRatio::reduced(i128::from(occurred), 1).ok()?)?;
    let (num, den) = (miss.num(), miss.den());
    ExactRatio::reduced(num.checked_mul(num)?, den.checked_mul(den)?).ok()
}
