//! `G-DATA-CIRC`: Typed `LineageRole` measurement-lineage closure proof and `KA-AGG-33`'s
//! seven dispositions (`BD-019.03`, `ADR-DATA-04`, `INV-DATA-5`, `ADJ-E1-21`).
//!
//! Evaluates a proposed `(calibration_nodes, holdout_nodes)` validation split against a
//! declared `SplitEvaluationPurpose` and returns either a cryptographically hashed
//! `LineageProofReport` or `FQUARRY-REF-270` (exit 3) naming the exact unresolved node
//! or overlapping circular path.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::fs::File;
use std::io::Read;
use std::path::Path;

use fquarry_wire::WireDigest;
use fquarry_wire::canonical::{from_strict_json, to_jcs_bytes};
use fquarry_wire::corpus::{
    CORPUS_WIRE_BUDGET, LineageRoleWire, MeasurementLineageWire, ResidualWitnessWire,
    is_zero_digest,
};
use serde::{Deserialize, Serialize};

use crate::{FQUARRY_REF_270, IngestError, sha256_wire_digest};

/// Whole numbers travel as canonical decimal strings (§12.4).
macro_rules! exact_field {
    ($name:ident, $number:ty, $wire:ident) => {
        mod $name {
            use fquarry_wire::exact::$wire;
            use serde::{Deserialize, Deserializer, Serialize, Serializer};

            pub fn serialize<S: Serializer>(value: &$number, to: S) -> Result<S::Ok, S::Error> {
                $wire(*value).serialize(to)
            }

            pub fn deserialize<'de, D: Deserializer<'de>>(from: D) -> Result<$number, D::Error> {
                $wire::deserialize(from).map(|exact| exact.0)
            }
        }
    };
}
exact_field!(exact_i128, i128, ExactI128);
exact_field!(exact_u128, u128, ExactU128);

/// A proposed split with the lineage of its fields and with what it is meant to show, as
/// `fquarry-ingest split` reads it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SplitRequest {
    pub split_id: String,
    pub purpose: SplitEvaluationPurpose,
    pub calibration_nodes: Vec<String>,
    pub holdout_nodes: Vec<String>,
    pub lineage_graph: Vec<MeasurementLineageWire>,
}

/// Proves the split that `file` proposes.
pub fn prove_split_file(file: &Path) -> Result<LineageProofReport, IngestError> {
    let refusal = |code, exit, reason, message: String| {
        IngestError::new(
            code,
            exit,
            "G-DATA-CIRC",
            reason,
            message,
            format!("fquarry robot-docs refusal {code}"),
        )
    };
    let mut raw = Vec::new();
    // One byte more than the decoder accepts, so that it refuses a larger file.
    let limit = CORPUS_WIRE_BUDGET.max_encoded_bytes as u64 + 1;
    File::open(file)
        .and_then(|input| input.take(limit).read_to_end(&mut raw))
        .map_err(|e| {
            let message = format!("{}: {e}", file.display());
            refusal("FQUARRY-REF-235", 5, "split_unreadable", message)
        })?;
    let (request, _): (SplitRequest, _) = from_strict_json(&raw, CORPUS_WIRE_BUDGET)
        .map_err(|e| refusal("FQUARRY-REF-491", 8, "split_malformed", e.to_string()))?;
    prove_lineage_split(
        &request.split_id,
        &request.lineage_graph,
        &request.calibration_nodes,
        &request.holdout_nodes,
        &request.purpose,
    )
}

/// Declared evaluation contract for a promoted validation split (`ADR-DATA-04`, `KA-AGG-33`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "purpose", rename_all = "snake_case", deny_unknown_fields)]
pub enum SplitEvaluationPurpose {
    /// Independent physical-output validation (e.g. VA development vs PA/OK state returns).
    IndependentPhysicalValidation,
    /// Same-site physical process comparison (`CommonPhysicalDriver`) with an explicit contract
    /// acknowledging shared physical driver while verifying separate measurement instruments.
    CommonPhysicalDriverContract { contract_id: String },
    /// Narrowed witnessed-residual contract `Y = X + Z` scored strictly on `Y - X = Z` vs `Z_hat`
    /// (`KA-AGG-33` disposition (5), `ADJ-E1-21`).
    WitnessedResidual {
        witness_id: String,
        #[serde(with = "exact_i128")]
        x_observed: i128,
        #[serde(with = "exact_i128")]
        z_actual: i128,
        #[serde(with = "exact_i128")]
        z_hat: i128,
    },
    /// Blocked validation split respecting `SharedSamplingUnit` `measurement_group` boundaries
    /// (`KA-AGG-33` disposition (6), e.g. PA Gettysburg Quarry / Gettysburg Quarry North).
    BlockedSamplingGroup { group_blocked_verified: bool },
    /// Correlated-error validation carrying shared measurement-group covariance (`KA-AGG-33` (7)).
    SharedErrorCovarianceCarried { covariance_carried: bool },
}

/// Exact rational residual score computed for `KA-AGG-33` disposition (5).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ExactResidualScore {
    #[serde(with = "exact_u128")]
    pub abs_error_num: u128,
    #[serde(with = "exact_u128")]
    pub residual_den: u128,
    #[serde(with = "exact_u128")]
    pub full_y_den: u128,
    /// Residual error in basis points (e.g. 20/100 = 2000 bps = 20.0%).
    pub residual_error_bps: u64,
    /// Would-be circular full-Y error in basis points (e.g. 20/1000 = 200 bps = 2.0%).
    pub full_y_understated_bps: u64,
}

/// Outcome returned by `prove_lineage_split` when a promoted split passes `G-DATA-CIRC`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LineageProofReport {
    pub split_id: String,
    pub promoted: bool,
    pub proof_digest: WireDigest,
    pub checked_calibration_nodes: usize,
    pub checked_holdout_nodes: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub residual_score: Option<ExactResidualScore>,
    pub notes: Vec<String>,
}

/// Verify complete `LineageRole`-typed ancestor & measurement-group closure for a promoted split.
///
/// Enforces all seven `KA-AGG-33` dispositions + unknown-ancestry & cycle rejection (`INV-DATA-5`):
/// 1. `EstimatorInput` (USGS annual/base ↔ MSHA hours) → refuses `FQUARRY-REF-270` (exit 3).
/// 2. `CommonPhysicalDriver` (same-quarry belt & truck scales) → refuses `270` for
///    `IndependentPhysicalValidation` unless an explicit `CommonPhysicalDriverContract` is declared.
/// 3. `ExactArithmeticDependency` (copied reports across agencies) → refuses `270`.
/// 4. `MetadataOnly` (coordinate/ID join) → permitted for independent physical scores.
/// 5. Witnessed residual `Y = X + Z`: full-`Y` validation refuses `270`; `WitnessedResidual`
///    verifies subtraction + independence witnesses and admits exact `|Z - Z_hat| / Z`.
/// 6. `SharedSamplingUnit` (Gettysburg Quarry vs Gettysburg Quarry North): unblocked split refuses
///    `270`; `BlockedSamplingGroup { group_blocked_verified: true }` with disjoint groups passes.
/// 7. `SharedMeasurementError` (same scale-ticket stream): independent replicates refuse `270`;
///    `SharedErrorCovarianceCarried { covariance_carried: true }` in one measurement group passes.
///
/// Plus: any missing node, `ancestry_complete == false`, or circular dependency cycle refuses `270`
/// naming the exact unresolved node or overlapping path.
pub fn prove_lineage_split(
    split_id: &str,
    graph: &[MeasurementLineageWire],
    calibration_nodes: &[String],
    holdout_nodes: &[String],
    purpose: &SplitEvaluationPurpose,
) -> Result<LineageProofReport, IngestError> {
    if calibration_nodes.is_empty() || holdout_nodes.is_empty() {
        return Err(ref270(
            "empty_split",
            format!("split `{split_id}` requires non-empty calibration and holdout node sets"),
        ));
    }

    let mut nodes: BTreeMap<&str, &MeasurementLineageWire> = BTreeMap::new();
    for node in graph {
        if nodes.insert(node.field.as_str(), node).is_some() {
            return Err(ref270(
                "duplicate_lineage_node",
                format!("duplicate lineage node `{}` in graph", node.field),
            ));
        }
    }

    let cal_set: BTreeSet<&str> = calibration_nodes.iter().map(String::as_str).collect();
    let hold_set: BTreeSet<&str> = holdout_nodes.iter().map(String::as_str).collect();

    // 1. Direct node overlap between calibration and holdout (except when covariance-carried
    //    shared-error comparison explicitly keeps both nodes in one measurement group).
    if let Some(overlap) = cal_set.intersection(&hold_set).next() {
        return Err(ref270(
            "direct_node_overlap",
            format!("node `{overlap}` appears in both calibration and holdout splits"),
        ));
    }

    // 2. Every calibration & holdout node and every transitively reachable ancestor MUST exist
    //    in the graph and declare `ancestry_complete == true` (catches unknown quarterly ancestry!).
    let mut visited_all = BTreeSet::new();
    let mut queue: VecDeque<&str> = cal_set.iter().chain(hold_set.iter()).copied().collect();
    while let Some(curr) = queue.pop_front() {
        if !visited_all.insert(curr) {
            continue;
        }
        let Some(node) = nodes.get(curr) else {
            return Err(ref270(
                "unresolved_lineage_node",
                format!("unresolved lineage node `{curr}` referenced by split `{split_id}`"),
            ));
        };
        if !node.ancestry_complete {
            return Err(ref270(
                "unproved_ancestry",
                format!(
                    "node `{curr}` has ancestry_complete=false (unproved/unknown quarterly or source ancestry); keep exploratory"
                ),
            ));
        }
        for edge in &node.edges {
            if !nodes.contains_key(edge.target.as_str()) {
                return Err(ref270(
                    "unresolved_edge_target",
                    format!(
                        "node `{curr}` references unresolved ancestor `{}` via {:?}",
                        edge.target, edge.role
                    ),
                ));
            }
            queue.push_back(edge.target.as_str());
        }
    }

    // 3. Reject cycles on strict dependency edges (`ExactArithmeticDependency` / `EstimatorInput`).
    if let Some(cycle_path) = find_dependency_cycle(&nodes, &visited_all) {
        return Err(ref270(
            "dependency_cycle",
            format!(
                "circular dependency cycle detected in split `{split_id}`: {}",
                cycle_path.join(" -> ")
            ),
        ));
    }

    // 4. Witnessed residual evaluation (`KA-AGG-33` disposition 5, Y = X + Z).
    let mut residual_score: Option<ExactResidualScore> = None;
    let mut witness_binding: Option<&ResidualWitnessWire> = None;
    let mut notes = Vec::new();
    if let SplitEvaluationPurpose::WitnessedResidual {
        witness_id,
        x_observed,
        z_actual,
        z_hat,
    } = purpose
    {
        if witness_id.trim().is_empty() {
            return Err(ref270(
                "empty_witness_id",
                "WitnessedResidual contract requires a non-empty witness_id",
            ));
        }
        // Locate a holdout node carrying a matching `ResidualWitnessWire`.
        let (witness_hold_node, witness) = hold_set
            .iter()
            .filter_map(|id| {
                nodes
                    .get(id)
                    .and_then(|n| n.residual_witness.as_ref().map(|w| (*id, w)))
            })
            .find(|(_, w)| w.witness_id == *witness_id)
            .ok_or_else(|| {
                ref270(
                    "missing_residual_witness",
                    format!(
                        "WitnessedResidual contract `{witness_id}` lacks a signed ResidualWitnessWire on the holdout node"
                    ),
                )
            })?;
        // Verify witness residual & observed component nodes exist in the graph with complete ancestry.
        for req_node in [
            witness.independent_residual_node.as_str(),
            witness.observed_component_node.as_str(),
            witness.total_node.as_str(),
        ] {
            verify_node_and_ancestors_complete(split_id, &nodes, req_node)?;
        }
        if witness.total_node != witness_hold_node {
            return Err(ref270(
                "residual_witness_total_mismatch",
                format!(
                    "ResidualWitnessWire `{witness_id}` total_node `{}` disagrees with holdout node `{witness_hold_node}`",
                    witness.total_node
                ),
            ));
        }
        // Any OTHER holdout node not covered by this witness must still pass full strict checks.
        let other_holdout: BTreeSet<&str> = hold_set
            .iter()
            .copied()
            .filter(|&id| id != witness_hold_node)
            .collect();
        if !other_holdout.is_empty() {
            check_strict_separation(&nodes, &cal_set, &other_holdout)?;
            check_cross_split_roles(&nodes, &cal_set, &other_holdout, purpose, &mut notes)?;
        }
        residual_score = Some(verify_witnessed_residual(
            witness,
            &nodes,
            &cal_set,
            *x_observed,
            *z_actual,
            *z_hat,
        )?);
        witness_binding = Some(witness);
        notes.push(format!(
            "admitted under narrowed WitnessedResidual contract `{witness_id}` (scoring Y-X=Z vs Z_hat; full-Y scoring remains forbidden)"
        ));
    } else {
        // Not a WitnessedResidual contract: check full circular dependency paths!
        check_strict_separation(&nodes, &cal_set, &hold_set)?;

        // Also check direct & ancestor-closure edges between calibration and holdout for the
        // other 4 LineageRoles: CommonPhysicalDriver, SharedSamplingUnit, SharedMeasurementError,
        // MetadataOnly.
        check_cross_split_roles(&nodes, &cal_set, &hold_set, purpose, &mut notes)?;
    }

    let sorted_cal: Vec<&str> = cal_set.iter().copied().collect();
    let sorted_hold: Vec<&str> = hold_set.iter().copied().collect();
    #[derive(Serialize)]
    struct ProofPreimage<'a> {
        split_id: &'a str,
        calibration_nodes: &'a [&'a str],
        holdout_nodes: &'a [&'a str],
        purpose: &'a SplitEvaluationPurpose,
        residual_score: &'a Option<ExactResidualScore>,
        #[serde(skip_serializing_if = "Option::is_none")]
        residual_witness: Option<&'a ResidualWitnessWire>,
    }
    let bytes = to_jcs_bytes(
        &ProofPreimage {
            split_id,
            calibration_nodes: &sorted_cal,
            holdout_nodes: &sorted_hold,
            purpose,
            residual_score: &residual_score,
            residual_witness: witness_binding,
        },
        CORPUS_WIRE_BUDGET,
    )
    .map_err(|e| ref270("proof_encode_failed", format!("cannot encode proof: {e}")))?;
    let proof_digest = sha256_wire_digest(&bytes);

    Ok(LineageProofReport {
        split_id: split_id.to_owned(),
        promoted: true,
        proof_digest,
        checked_calibration_nodes: cal_set.len(),
        checked_holdout_nodes: hold_set.len(),
        residual_score,
        notes,
    })
}

fn verify_node_and_ancestors_complete<'a>(
    split_id: &str,
    nodes: &BTreeMap<&'a str, &'a MeasurementLineageWire>,
    start: &'a str,
) -> Result<(), IngestError> {
    let mut visited = BTreeSet::new();
    let mut queue = VecDeque::new();
    queue.push_back(start);
    while let Some(curr) = queue.pop_front() {
        if !visited.insert(curr) {
            continue;
        }
        let Some(node) = nodes.get(curr) else {
            return Err(ref270(
                "unresolved_lineage_node",
                format!("unresolved lineage node `{curr}` referenced by split `{split_id}`"),
            ));
        };
        if !node.ancestry_complete {
            return Err(ref270(
                "unproved_ancestry",
                format!(
                    "node `{curr}` has ancestry_complete=false (unproved/unknown quarterly or source ancestry); keep exploratory"
                ),
            ));
        }
        for edge in &node.edges {
            if !nodes.contains_key(edge.target.as_str()) {
                return Err(ref270(
                    "unresolved_edge_target",
                    format!(
                        "node `{curr}` references unresolved ancestor `{}` via {:?}",
                        edge.target, edge.role
                    ),
                ));
            }
            queue.push_back(edge.target.as_str());
        }
    }
    Ok(())
}

fn check_strict_separation<'a>(
    nodes: &BTreeMap<&'a str, &'a MeasurementLineageWire>,
    cal_set: &BTreeSet<&'a str>,
    hold_set: &BTreeSet<&'a str>,
) -> Result<(), IngestError> {
    let cal_ancestors = collect_strict_ancestors(nodes, cal_set);
    let hold_ancestors = collect_strict_ancestors(nodes, hold_set);
    for h in hold_set {
        if let Some(path) = find_strict_path(nodes, h, cal_set) {
            return Err(ref270(
                "circular_dependency_path",
                format!(
                    "holdout node `{h}` has strict circular dependency on calibration split: {}",
                    path.join(" -> ")
                ),
            ));
        }
    }
    for c in cal_set {
        if let Some(path) = find_strict_path(nodes, c, hold_set) {
            return Err(ref270(
                "circular_dependency_path",
                format!(
                    "calibration node `{c}` has strict circular dependency on holdout split: {}",
                    path.join(" -> ")
                ),
            ));
        }
    }
    if let Some(shared_src) = cal_ancestors.intersection(&hold_ancestors).next() {
        return Err(ref270(
            "shared_estimator_or_arithmetic_ancestor",
            format!(
                "calibration and holdout splits share strict dependency ancestor `{shared_src}` (ExactArithmeticDependency/EstimatorInput)"
            ),
        ));
    }
    Ok(())
}

fn verify_witnessed_residual(
    witness: &ResidualWitnessWire,
    nodes: &BTreeMap<&str, &MeasurementLineageWire>,
    cal_set: &BTreeSet<&str>,
    x_observed: i128,
    z_actual: i128,
    z_hat: i128,
) -> Result<ExactResidualScore, IngestError> {
    if z_actual <= 0 || x_observed < 0 || z_hat < 0 {
        return Err(ref270(
            "invalid_residual_domain",
            "witnessed residual requires x_observed >= 0, z_actual > 0, z_hat >= 0",
        ));
    }
    if is_zero_digest(&witness.subtraction_witness_digest)
        || is_zero_digest(&witness.residual_independence_digest)
    {
        return Err(ref270(
            "zero_residual_witness_digest",
            format!(
                "ResidualWitnessWire `{}` carries an all-zero subtraction or independence witness digest",
                witness.witness_id
            ),
        ));
    }
    if witness.total_node == witness.observed_component_node
        || witness.total_node == witness.independent_residual_node
        || witness.observed_component_node == witness.independent_residual_node
    {
        return Err(ref270(
            "degenerate_residual_witness_nodes",
            format!(
                "ResidualWitnessWire `{}` must reference three distinct nodes (total, observed_component, independent_residual)",
                witness.witness_id
            ),
        ));
    }

    // Bind `total_node` edges: `Y` MUST declare `ExactArithmeticDependency` edges to BOTH `X`
    // (`observed_component_node`) and `Z` (`independent_residual_node`).
    let total_meta = nodes.get(witness.total_node.as_str()).ok_or_else(|| {
        ref270(
            "unresolved_lineage_node",
            format!("missing total_node `{}`", witness.total_node),
        )
    })?;
    let has_exact_x = total_meta.edges.iter().any(|e| {
        e.target == witness.observed_component_node
            && e.role == LineageRoleWire::ExactArithmeticDependency
    });
    let has_exact_z = total_meta.edges.iter().any(|e| {
        e.target == witness.independent_residual_node
            && e.role == LineageRoleWire::ExactArithmeticDependency
    });
    if !has_exact_x || !has_exact_z {
        return Err(ref270(
            "missing_residual_decomposition_edges",
            format!(
                "ResidualWitnessWire `{}` total_node `{}` must declare ExactArithmeticDependency edges to both observed_component `{}` and independent_residual `{}`",
                witness.witness_id,
                witness.total_node,
                witness.observed_component_node,
                witness.independent_residual_node
            ),
        ));
    }

    // `observed_component_node` (X) must belong to `cal_set` or its strict-ancestor closure.
    let cal_closure = collect_strict_ancestors(nodes, cal_set);
    if !cal_closure.contains(witness.observed_component_node.as_str()) {
        return Err(ref270(
            "observed_component_not_in_calibration",
            format!(
                "ResidualWitnessWire `{}` observed_component_node `{}` is not in the calibration split or its strict ancestry",
                witness.witness_id, witness.observed_component_node
            ),
        ));
    }

    // Every OTHER strict dependency edge of `total_node` (besides `observed_component_node`)
    // must remain strictly separated from `cal_set` so `total_node` cannot smuggle a third
    // calibration-tainted input alongside `X` and `Z`.
    let other_strict_targets: BTreeSet<&str> = total_meta
        .edges
        .iter()
        .filter(|e| is_strict_circular_role(e.role) && e.target != witness.observed_component_node)
        .map(|e| e.target.as_str())
        .collect();
    if !other_strict_targets.is_empty() {
        check_strict_separation(nodes, cal_set, &other_strict_targets).map_err(|err| {
            ref270(
                "total_node_extra_circular_dependency",
                format!(
                    "total_node `{}` carries non-witnessed calibration dependency: {}",
                    witness.total_node, err.message
                ),
            )
        })?;
    }

    // Verify the residual node `Z` itself has NO circular `EstimatorInput`/`ExactArithmeticDependency`
    // path into the calibration split (`X`) AND passes all cross-split non-strict role checks
    // (measurement_group, SharedMeasurementError, SharedSamplingUnit, CommonPhysicalDriver)!
    let mut z_set = BTreeSet::new();
    z_set.insert(witness.independent_residual_node.as_str());
    if cal_set.contains(witness.independent_residual_node.as_str()) {
        return Err(ref270(
            "residual_component_not_independent",
            format!(
                "residual component `{}` appears directly in calibration split",
                witness.independent_residual_node
            ),
        ));
    }
    check_strict_separation(nodes, cal_set, &z_set).map_err(|err| {
        ref270(
            "residual_component_not_independent",
            format!(
                "residual component `{}` is not independent of calibration split: {}",
                witness.independent_residual_node, err.message
            ),
        )
    })?;
    let mut z_notes = Vec::new();
    check_cross_split_roles(
        nodes,
        cal_set,
        &z_set,
        &SplitEvaluationPurpose::IndependentPhysicalValidation,
        &mut z_notes,
    )
    .map_err(|err| {
        ref270(
            "residual_component_cross_split_taint",
            format!(
                "residual component `{}` fails independence role checks against calibration split: {}",
                witness.independent_residual_node, err.message
            ),
        )
    })?;

    let y_total = x_observed
        .checked_add(z_actual)
        .ok_or_else(|| ref270("residual_overflow", "Y = X + Z overflowed i128"))?;
    let abs_err = z_actual.abs_diff(z_hat);
    let z_den = z_actual as u128;
    let y_den = y_total as u128;
    let residual_error_bps =
        u64::try_from((abs_err.saturating_mul(10_000)) / z_den).unwrap_or(u64::MAX);
    let full_y_understated_bps = (abs_err.saturating_mul(10_000))
        .checked_div(y_den)
        .map_or(0, |v| u64::try_from(v).unwrap_or(u64::MAX));
    Ok(ExactResidualScore {
        abs_error_num: abs_err,
        residual_den: z_den,
        full_y_den: y_den,
        residual_error_bps,
        full_y_understated_bps,
    })
}

fn check_cross_split_roles(
    nodes: &BTreeMap<&str, &MeasurementLineageWire>,
    cal_set: &BTreeSet<&str>,
    hold_set: &BTreeSet<&str>,
    purpose: &SplitEvaluationPurpose,
    notes: &mut Vec<String>,
) -> Result<(), IngestError> {
    // Propagate measurement_groups and non-strict roles across the FULL strict-ancestor
    // closures (`ExactArithmeticDependency` / `EstimatorInput`) so wrapping a tainted node
    // behind a derived node (`A -> A0`, `B -> B0`) can never evade `KA-AGG-33`.
    let cal_closure = collect_strict_ancestors(nodes, cal_set);
    let hold_closure = collect_strict_ancestors(nodes, hold_set);

    // Each group with one of its nodes, which a refusal names.
    let mut cal_groups: BTreeMap<&str, &str> = BTreeMap::new();
    let mut hold_groups: BTreeMap<&str, &str> = BTreeMap::new();
    for c in &cal_closure {
        if let Some(g) = nodes.get(c).and_then(|n| n.measurement_group.as_deref()) {
            cal_groups.insert(g, c);
        }
    }
    for h in &hold_closure {
        if let Some(g) = nodes.get(h).and_then(|n| n.measurement_group.as_deref()) {
            hold_groups.insert(g, h);
        }
    }

    // Inspect all directed edges crossing between `cal_closure` and `hold_closure` in either
    // direction, PLUS shared non-strict targets reached from both closures (2-hop diamonds).
    // The first that is found of each role is kept, for the refusal to name it.
    let mut common_driver: Option<String> = None;
    let mut shared_sampling: Option<String> = None;
    let mut shared_error: Option<String> = None;
    let mut saw_metadata_only = false;

    let mut cal_common_targets: BTreeSet<&str> = BTreeSet::new();
    let mut hold_common_targets: BTreeSet<&str> = BTreeSet::new();
    let mut cal_sampling_targets: BTreeSet<&str> = BTreeSet::new();
    let mut hold_sampling_targets: BTreeSet<&str> = BTreeSet::new();
    let mut cal_error_targets: BTreeSet<&str> = BTreeSet::new();
    let mut hold_error_targets: BTreeSet<&str> = BTreeSet::new();

    for (is_cal_src, src_closure, dst_closure) in [
        (true, &cal_closure, &hold_closure),
        (false, &hold_closure, &cal_closure),
    ] {
        for &src in src_closure {
            if let Some(node) = nodes.get(src) {
                for edge in &node.edges {
                    let target = edge.target.as_str();
                    match edge.role {
                        LineageRoleWire::CommonPhysicalDriver => {
                            if is_cal_src {
                                cal_common_targets.insert(target);
                            } else {
                                hold_common_targets.insert(target);
                            }
                        }
                        LineageRoleWire::SharedSamplingUnit => {
                            if is_cal_src {
                                cal_sampling_targets.insert(target);
                            } else {
                                hold_sampling_targets.insert(target);
                            }
                        }
                        LineageRoleWire::SharedMeasurementError => {
                            if is_cal_src {
                                cal_error_targets.insert(target);
                            } else {
                                hold_error_targets.insert(target);
                            }
                        }
                        _ => {}
                    }
                    if !dst_closure.contains(target) {
                        continue;
                    }
                    let crossing = || format!("`{src}` -> `{target}`");
                    match edge.role {
                        LineageRoleWire::ExactArithmeticDependency
                        | LineageRoleWire::EstimatorInput => {
                            return Err(ref270(
                                "direct_circular_edge",
                                format!(
                                    "circular {:?} edge between `{src}` and `{target}`",
                                    edge.role
                                ),
                            ));
                        }
                        LineageRoleWire::CommonPhysicalDriver => {
                            common_driver.get_or_insert_with(crossing);
                        }
                        LineageRoleWire::SharedSamplingUnit => {
                            shared_sampling.get_or_insert_with(crossing);
                        }
                        LineageRoleWire::SharedMeasurementError => {
                            shared_error.get_or_insert_with(crossing);
                        }
                        LineageRoleWire::MetadataOnly => {
                            saw_metadata_only = true;
                        }
                    }
                }
            }
        }
    }

    for (found, cal_targets, hold_targets) in [
        (
            &mut common_driver,
            &cal_common_targets,
            &hold_common_targets,
        ),
        (
            &mut shared_sampling,
            &cal_sampling_targets,
            &hold_sampling_targets,
        ),
        (&mut shared_error, &cal_error_targets, &hold_error_targets),
    ] {
        if let Some(target) = cal_targets.intersection(hold_targets).next() {
            found.get_or_insert_with(|| format!("both sides -> `{target}`"));
        }
    }

    let shared_group = cal_groups.iter().find_map(|(group, c)| {
        hold_groups
            .get(group)
            .map(|h| (group, format!("`{c}` and `{h}`")))
    });

    // KA-AGG-33 (2): CommonPhysicalDriver never auto-certifies independence without explicit contract.
    if let Some(path) = common_driver {
        match purpose {
            SplitEvaluationPurpose::CommonPhysicalDriverContract { contract_id }
                if !contract_id.trim().is_empty() =>
            {
                notes.push(format!(
                    "CommonPhysicalDriver acknowledged under explicit evaluation contract `{contract_id}`"
                ));
            }
            _ => {
                return Err(ref270(
                    "common_physical_driver_requires_contract",
                    format!(
                        "CommonPhysicalDriver edges (e.g. same-quarry belt and truck scales) certify neither circularity nor independence without an explicit CommonPhysicalDriverContract: {path}"
                    ),
                ));
            }
        }
    }

    // KA-AGG-33 (6): SharedSamplingUnit (e.g. PA Gettysburg Quarry / Gettysburg Quarry North)
    // refuses row-level split across the same sampling unit; passes only when blocked on disjoint
    // measurement groups!
    if let Some(path) = shared_sampling {
        return Err(ref270(
            "shared_sampling_unit_unblocked_split",
            format!(
                "SharedSamplingUnit edge crosses calibration and holdout (e.g. Gettysburg Quarry vs Gettysburg Quarry North); block split on site measurement_group: {path}"
            ),
        ));
    }
    if let Some((grp, pair)) = shared_group {
        match purpose {
            SplitEvaluationPurpose::SharedErrorCovarianceCarried {
                covariance_carried: true,
            } if shared_error.is_some() => {
                notes.push(format!(
                    "SharedMeasurementError in measurement_group `{grp}` admitted with explicit covariance carried"
                ));
            }
            _ => {
                return Err(ref270(
                    "shared_measurement_group_unblocked",
                    format!(
                        "calibration and holdout both contain nodes from measurement_group `{grp}` ({pair}); split must be blocked on measurement_group or carry explicit shared-error covariance"
                    ),
                ));
            }
        }
    } else if let Some(path) = shared_error {
        match purpose {
            SplitEvaluationPurpose::SharedErrorCovarianceCarried {
                covariance_carried: true,
            } => {
                return Err(ref270(
                    "shared_error_missing_common_measurement_group",
                    format!(
                        "SharedMeasurementError requires both series in one declared measurement_group with covariance carried: {path}"
                    ),
                ));
            }
            _ => {
                return Err(ref270(
                    "shared_measurement_error_as_independent",
                    format!(
                        "SharedMeasurementError (e.g. shared scale-ticket stream) cannot be scored as independent replicates (KA-AGG-33 (7)): {path}"
                    ),
                ));
            }
        }
    }

    if let SplitEvaluationPurpose::BlockedSamplingGroup {
        group_blocked_verified: true,
    } = purpose
    {
        notes
            .push("verified disjoint measurement_group blocking for SharedSamplingUnit".to_owned());
    }

    if saw_metadata_only {
        notes.push(
            "MetadataOnly join does not disqualify independent physical score (KA-AGG-33 (4))"
                .to_owned(),
        );
    }

    Ok(())
}

fn is_strict_circular_role(role: LineageRoleWire) -> bool {
    matches!(
        role,
        LineageRoleWire::ExactArithmeticDependency | LineageRoleWire::EstimatorInput
    )
}

fn collect_strict_ancestors<'a>(
    nodes: &BTreeMap<&'a str, &'a MeasurementLineageWire>,
    roots: &BTreeSet<&'a str>,
) -> BTreeSet<&'a str> {
    let mut visited = BTreeSet::new();
    let mut queue: VecDeque<&'a str> = roots.iter().copied().collect();
    while let Some(curr) = queue.pop_front() {
        if !visited.insert(curr) {
            continue;
        }
        if let Some(node) = nodes.get(curr) {
            for edge in &node.edges {
                if is_strict_circular_role(edge.role) {
                    queue.push_back(edge.target.as_str());
                }
            }
        }
    }
    visited
}

fn find_strict_path<'a>(
    nodes: &BTreeMap<&'a str, &'a MeasurementLineageWire>,
    start: &'a str,
    targets: &BTreeSet<&'a str>,
) -> Option<Vec<String>> {
    let mut visited = BTreeSet::new();
    let mut queue: VecDeque<(&'a str, Vec<String>)> = VecDeque::new();
    queue.push_back((start, vec![start.to_owned()]));
    visited.insert(start);

    while let Some((curr, path)) = queue.pop_front() {
        if let Some(node) = nodes.get(curr) {
            for edge in &node.edges {
                if !is_strict_circular_role(edge.role) {
                    continue;
                }
                let next = edge.target.as_str();
                let mut next_path = path.clone();
                next_path.push(next.to_owned());
                if targets.contains(next) {
                    return Some(next_path);
                }
                if visited.insert(next) {
                    queue.push_back((next, next_path));
                }
            }
        }
    }
    None
}

fn find_dependency_cycle<'a>(
    nodes: &BTreeMap<&'a str, &'a MeasurementLineageWire>,
    subset: &BTreeSet<&'a str>,
) -> Option<Vec<String>> {
    // Standard 3-color DFS (0=unvisited, 1=visiting, 2=done) over strict dependency edges.
    let mut color: BTreeMap<&'a str, u8> = BTreeMap::new();
    let mut stack: Vec<&'a str> = Vec::new();
    for &start in subset {
        if color.get(start).copied().unwrap_or(0) == 0
            && let Some(cycle) = dfs_cycle(start, nodes, &mut color, &mut stack)
        {
            return Some(cycle);
        }
    }
    None
}

fn dfs_cycle<'a>(
    u: &'a str,
    nodes: &BTreeMap<&'a str, &'a MeasurementLineageWire>,
    color: &mut BTreeMap<&'a str, u8>,
    stack: &mut Vec<&'a str>,
) -> Option<Vec<String>> {
    color.insert(u, 1);
    stack.push(u);
    if let Some(node) = nodes.get(u) {
        for edge in &node.edges {
            if !is_strict_circular_role(edge.role) {
                continue;
            }
            let v = edge.target.as_str();
            match color.get(v).copied().unwrap_or(0) {
                1 => {
                    let pos = stack.iter().position(|&x| x == v).unwrap_or(0);
                    let mut cycle: Vec<String> =
                        stack[pos..].iter().map(|s| (*s).to_owned()).collect();
                    cycle.push(v.to_owned());
                    return Some(cycle);
                }
                0 => {
                    if let Some(cycle) = dfs_cycle(v, nodes, color, stack) {
                        return Some(cycle);
                    }
                }
                _ => {}
            }
        }
    }
    stack.pop();
    color.insert(u, 2);
    None
}

fn ref270(reason: &str, message: impl Into<String>) -> IngestError {
    IngestError::new(
        FQUARRY_REF_270,
        3,
        "G-DATA-CIRC",
        reason,
        message,
        "fquarry corpus audit --manifest <path> --require-noncircular",
    )
}
