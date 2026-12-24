#![forbid(unsafe_code)]
//! The readers behind GATE-DATA-03 M0 (BD-019.04, .05, .06, .07 and .09), on made-up files. `readers` describes the
//! options and runs the cases of `gate-data-03-readers/cases.toml`.

#[allow(dead_code, reason = "this gate has no pinned sibling program")]
mod pins;
mod readers;
#[allow(dead_code, reason = "this gate has no ledger to damage")]
mod shipped;

struct ReaderFiles;

impl readers::Stage for ReaderFiles {
    const MODE: &'static str = "gate-data-03-readers-m0-v1";
    const GIVEN: &'static str =
        "crates/fquarry-verify/fixtures/known_answers/gate-data-03-readers/cases.toml";
}

fn main() -> std::process::ExitCode {
    readers::run::<ReaderFiles>()
}
