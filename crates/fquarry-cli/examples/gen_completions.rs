#![forbid(unsafe_code)]
//! Deterministic shell completion generator for `fquarry` (ADR-SURF-11, BD-024.03).

use fquarry_cli::registry::Registry;
use fquarry_cli::remedy::{CompletionShell, generate_completions};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let shell = match args.first().map(String::as_str) {
        Some("bash") => CompletionShell::Bash,
        Some("zsh") => CompletionShell::Zsh,
        _ => {
            eprintln!("usage: gen_completions <bash|zsh>");
            std::process::exit(2);
        }
    };
    let registry = Registry::embedded().expect("embedded M0 verb registry");
    print!("{}", generate_completions(&registry, shell));
}
