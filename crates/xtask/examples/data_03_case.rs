#![forbid(unsafe_code)]
//! The exit of GATE-DATA-03 M0 (BD-019.03): splits by lineage, quarantine, and the corpus from its store to its audit.
//! `readers` describes the options and runs the cases of `gate-data-03/cases.toml`.

#[allow(dead_code, reason = "this gate has no pinned sibling program")]
mod pins;
mod readers;
#[allow(dead_code, reason = "this gate has no ledger to damage")]
mod shipped;

struct CorpusExit;

impl readers::Stage for CorpusExit {
    const MODE: &'static str = "gate-data-03-m0-v1";
    const GIVEN: &'static str =
        "crates/fquarry-verify/fixtures/known_answers/gate-data-03/cases.toml";
}

fn main() -> std::process::ExitCode {
    readers::run::<CorpusExit>()
}
