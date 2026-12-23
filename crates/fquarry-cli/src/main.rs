#![forbid(unsafe_code)]
use std::io::{self, Write};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Result<Vec<String>, _> = std::env::args_os()
        .skip(1)
        .map(|arg| arg.into_string())
        .collect();
    let envelope = match args {
        Ok(args) => fquarry_cli::run(&args),
        Err(_) => fquarry_cli::usage("arguments must be valid UTF-8"),
    };
    let (exit, mut bytes) = match fquarry_cli::encode(&envelope) {
        Ok(bytes) => (envelope.exit.as_u8(), bytes),
        Err(_) => {
            let fallback = fquarry_cli::encoding_failure_for(&envelope);
            match fquarry_cli::encode(&fallback) {
                Ok(bytes) => (fallback.exit.as_u8(), bytes),
                Err(_) => return ExitCode::from(fallback.exit.as_u8()),
            }
        }
    };
    bytes.push(b'\n');
    if io::stdout().lock().write_all(&bytes).is_err() {
        // A broken response channel cannot carry a second error envelope.
        return ExitCode::from(fquarry_cli::response_failure_exit(&envelope).as_u8());
    }
    ExitCode::from(exit)
}
