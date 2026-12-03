#![forbid(unsafe_code)]
//! Registered M0 fixture worker for BD-011 native timeout/reap, env scoping,
//! permitted-file enforcement, and pre-effect I/O failure tests (§35.7).

use std::collections::BTreeSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::thread;
use std::time::{Duration, Instant};

fn canonical_permitted_set() -> BTreeSet<PathBuf> {
    let mut set = BTreeSet::new();
    if let Ok(raw) = env::var("FQUARRY_PERMITTED_FILES") {
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let p = PathBuf::from(trimmed);
            if let Ok(canon) = fs::canonicalize(&p) {
                set.insert(canon);
            }
            set.insert(p);
        }
    }
    set
}

fn check_permitted(path: &Path, permitted: &BTreeSet<PathBuf>) -> bool {
    if permitted.contains(path) {
        return true;
    }
    if let Ok(canon) = fs::canonicalize(path) {
        return permitted.contains(&canon);
    }
    false
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut mode = String::from("ok");
    let mut sleep_ms: u64 = 0;
    let mut read_file: Option<PathBuf> = None;

    let mut i = 0usize;
    while i < args.len() {
        match args[i].as_str() {
            "--mode" if i + 1 < args.len() => {
                mode = args[i + 1].clone();
                i += 2;
            }
            "--sleep-ms" if i + 1 < args.len() => {
                sleep_ms = args[i + 1].parse().unwrap_or(5_000);
                i += 2;
            }
            "--read-file" if i + 1 < args.len() => {
                read_file = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            _ => {
                i += 1;
            }
        }
    }

    match mode.as_str() {
        "ok" => {
            let mut bytes_read = 0usize;
            if let Some(path) = read_file {
                let permitted = canonical_permitted_set();
                if !check_permitted(&path, &permitted) {
                    eprintln!(
                        "permitted-file violation: `{}` is outside FQUARRY_PERMITTED_FILES",
                        path.display()
                    );
                    return ExitCode::from(77);
                }
                match fs::read(&path) {
                    Ok(bytes) => bytes_read = bytes.len(),
                    Err(err) => {
                        eprintln!("failed reading permitted file: {err}");
                        return ExitCode::from(66);
                    }
                }
            }
            println!(
                "{{\"mode\":\"ok\",\"pid\":{},\"bytes_read\":{bytes_read}}}",
                std::process::id()
            );
            ExitCode::SUCCESS
        }
        "sleep" => {
            let start = Instant::now();
            let total = Duration::from_millis(sleep_ms.max(100));
            while start.elapsed() < total {
                thread::sleep(Duration::from_millis(20));
            }
            println!(
                "{{\"mode\":\"sleep\",\"pid\":{},\"slept_ms\":{sleep_ms}}}",
                std::process::id()
            );
            ExitCode::SUCCESS
        }
        "io-fail" => {
            eprintln!("simulated worker pre-publication I/O failure");
            ExitCode::from(66)
        }
        "echo-env" => {
            let mut keys: Vec<String> = env::vars().map(|(k, _)| k).collect();
            keys.sort();
            let quoted = keys
                .iter()
                .map(|k| format!("\"{}\"", k.replace('\"', "\\\"")))
                .collect::<Vec<_>>()
                .join(",");
            println!(
                "{{\"mode\":\"echo-env\",\"pid\":{},\"env_keys\":[{quoted}]}}",
                std::process::id()
            );
            ExitCode::SUCCESS
        }
        other => {
            eprintln!("unsupported worker mode `{other}`");
            ExitCode::from(2)
        }
    }
}
