#![forbid(unsafe_code)]

use std::io::Write;
use std::process::ExitCode;

use fquarry_ingest::worker::{parse_args, quarantine_file};
use fquarry_wire::canonical::to_jcs_bytes;
use fquarry_wire::corpus::quarantine_worker::WORKER_REPLY_BUDGET;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (path, request) = match parse_args(&args) {
        Ok(value) => value,
        Err(_) => {
            eprintln!("FQUARRY-REF-492: invalid quarantine worker arguments");
            return ExitCode::from(2);
        }
    };
    let reply = quarantine_file(&path, request);
    let bytes = match to_jcs_bytes(&reply, WORKER_REPLY_BUDGET) {
        Ok(bytes) => bytes,
        Err(_) => return ExitCode::from(8),
    };
    let mut stdout = std::io::stdout().lock();
    if stdout
        .write_all(&bytes)
        .and_then(|_| stdout.write_all(b"\n"))
        .and_then(|_| stdout.flush())
        .is_err()
    {
        return ExitCode::from(5);
    }
    ExitCode::from(reply.exit_code())
}
