//! In-tree `xtask` command allowlist with explicit kill criteria (Lesson L18).
//!
//! Every `xtask` subcommand must be registered here with an owner, consumer,
//! enforcing gate, and retirement/kill criterion. Unregistered subcommands are
//! refused with `FQUARRY-REF-492` (exit 2).

use serde::Serialize;

/// Registered entry in the `xtask` command allowlist.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct XtaskCommandSpec {
    pub name: &'static str,
    pub owner: &'static str,
    pub consumer: &'static str,
    pub gate: &'static str,
    pub kill_criterion: &'static str,
}

/// Canonical allowlist of active `xtask` subcommands at the current tree state.
///
/// Later beads add their own subcommands here when implemented:
/// - `check-rider` (BD-019.01)
/// - `check-lifts`, `check-lift-drift` (BD-026)
pub const ALLOWED_XTASK_COMMANDS: &[XtaskCommandSpec] = &[
    XtaskCommandSpec {
        name: "check-allowlist",
        owner: "WP-01/BD-001.01",
        consumer: "BD-001, BD-067, BD-064, verification-runner",
        gate: "GATE-SCOPE-01",
        kill_criterion: "Retire only if superseded by an admitted verifier-native scope checker with parity receipts.",
    },
    XtaskCommandSpec {
        name: "check-stack-use",
        owner: "WP-01/BD-001.02",
        consumer: "BD-001, BD-066, BD-057, BD-067, verification-runner",
        gate: "GATE-STACK-USE-01",
        kill_criterion: "Retire only if superseded by an admitted verifier-native stack-lock checker with parity receipts.",
    },
    XtaskCommandSpec {
        name: "e2e-log",
        owner: "WP-02/BD-017",
        consumer: "BD-017, non-bootstrap tests/e2e/bd-*.sh, BD-013, BD-068",
        gate: "GATE-VERIFY-01",
        kill_criterion: "Retire only if superseded by a first-class `fquarry` subcommand emitting byte-identical §40.3 hash-linked step logs.",
    },
    XtaskCommandSpec {
        name: "forecast-day1",
        owner: "WP-09/BD-048",
        consumer: "BD-048, BD-020, BD-068",
        gate: "GATE-FCST-01",
        kill_criterion: "Retire once fquarry-ledger::forecast_registry (BD-008/BD-020) supersedes the standalone Day-1 tape writer with a byte-identical parity receipt.",
    },
    XtaskCommandSpec {
        name: "check-rider",
        owner: "WP-08/BD-019.01",
        consumer: "BD-019.01, BD-019, BD-013, BD-068, verification-runner",
        gate: "GATE-LIC-01",
        kill_criterion: "Retire only if superseded by an admitted verifier-native rider checker with parity receipts.",
    },
    XtaskCommandSpec {
        name: "gen-refusals",
        owner: "WP-02/BD-007",
        consumer: "BD-007, BD-009, BD-010, BD-019, BD-024, BD-067",
        gate: "GATE-CORE-01",
        kill_criterion: "Retire only if superseded by a verified registry compiler producing byte-identical `fquarry-core::refusal::generated` tables with parity receipts.",
    },
    XtaskCommandSpec {
        name: "gen-verbs",
        owner: "WP-01/BD-002",
        consumer: "BD-002, BD-024.03, BD-067, the `fquarry` command table",
        gate: "GATE-SCOPE-01",
        kill_criterion: "Retire only if superseded by a verified registry compiler producing a byte-identical `fquarry-cli::registry::generated` table with parity receipts.",
    },
    XtaskCommandSpec {
        name: "registry-check",
        owner: "WP-02/BD-007",
        consumer: "BD-007, BD-024, BD-067, verification-runner",
        gate: "GATE-CORE-01",
        kill_criterion: "Retire only if superseded by an admitted verifier-native registry validator enforcing all App. H.1 / App. I controls with parity receipts.",
    },
    XtaskCommandSpec {
        name: "sign-collection-receipt",
        owner: "WP-06/BD-068.01",
        consumer: "BD-068.01, BD-068, BD-025, tests/e2e/bd-068.01.sh",
        gate: "GATE-VERIFY-01",
        kill_criterion: "Retire only if superseded by a dedicated OS-isolated fquarry-verify-signer binary under its own OS user with byte-identical signature parity receipts.",
    },
    XtaskCommandSpec {
        name: "slices",
        owner: "WP-30/BD-054",
        consumer: "BD-054, BD-055, BD-068, verification-runner",
        gate: "INT-SLICE-001..005",
        kill_criterion: "Retire only if superseded by a verifier-native vertical-slice harness with byte-identical M0/M1 disposition receipts.",
    },
    XtaskCommandSpec {
        name: "time-witness",
        owner: "WP-09/BD-048.01",
        consumer: "BD-048.01, BD-020, BD-037.01, witness service on the mirror host, tests/e2e/bd-048.01.sh",
        gate: "GATE-FCST-01",
        kill_criterion: "Retire only if superseded by a dedicated witness binary under its own OS user that reads the same commitment log and issues byte-identical records.",
    },
    XtaskCommandSpec {
        name: "verify-bundle",
        owner: "WP-06/BD-068.02",
        consumer: "tests/e2e battery scripts, the producer, witness and verifier accounts of the BD-013 run",
        gate: "GATE-VERIFY-01",
        kill_criterion: "Retire only if superseded by a first-class producer that seals byte-identical bundles from observed step logs.",
    },
];

/// Look up a command name in the `xtask` allowlist.
pub fn lookup_command(name: &str) -> Option<&'static XtaskCommandSpec> {
    ALLOWED_XTASK_COMMANDS.iter().find(|spec| spec.name == name)
}

/// Validate that every entry in the static command allowlist is well-formed
/// and unique (non-empty metadata, no duplicate command names).
pub fn validate_command_allowlist() -> Result<(), String> {
    let mut seen = std::collections::BTreeSet::new();
    for spec in ALLOWED_XTASK_COMMANDS {
        if spec.name.trim().is_empty() {
            return Err("xtask command allowlist contains an empty command name".to_string());
        }
        if !seen.insert(spec.name) {
            return Err(format!(
                "xtask command allowlist contains duplicate command `{}`",
                spec.name
            ));
        }
        if spec.owner.trim().is_empty()
            || spec.consumer.trim().is_empty()
            || spec.gate.trim().is_empty()
            || spec.kill_criterion.trim().is_empty()
        {
            return Err(format!(
                "xtask command `{}` is missing required owner/consumer/gate/kill_criterion",
                spec.name
            ));
        }
    }
    Ok(())
}
