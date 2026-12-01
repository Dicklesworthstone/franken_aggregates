#![forbid(unsafe_code)]
//! Minimal `fquarry` CLI binary entry point (WP-01 / BD-002).
//!
//! Emits exactly one strictly validated canonical RFC 8785 JCS `FMT-ENV-1`
//! (`fquarry.envelope.v1`) JSON object to stdout, plus a bounded single-line
//! diagnostic to stderr on non-zero exits (§12.4, §12.5, §34.4, §34.8).
//! Exit code `1` is unrepresentable and never emitted.

use std::env;
use std::process::ExitCode;

use fquarry_cli::dispatch_argv;

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let outcome = dispatch_argv(&args);
    println!("{}", outcome.stdout_jcs);
    if let Some(diag) = outcome.stderr_line {
        eprintln!("{diag}");
    }
    ExitCode::from(outcome.exit_code.as_u8())
}
