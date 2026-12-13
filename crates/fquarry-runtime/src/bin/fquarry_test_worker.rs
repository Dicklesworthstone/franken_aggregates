#![forbid(unsafe_code)]
//! Registered M0 fixture worker for BD-011 native timeout/reap, process-group reaping,
//! env scoping, permitted-file enforcement, output-budget overflow, OS rlimit enforcement,
//! and pre-effect I/O failure tests (§35.7).

use std::collections::BTreeSet;
use std::env;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};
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
    let matches_entry = |cand: &Path| {
        permitted
            .iter()
            .any(|p| p == cand || (p.is_dir() && cand.starts_with(p)))
    };
    if matches_entry(path) {
        return true;
    }
    if let Ok(canon) = fs::canonicalize(path) {
        return matches_entry(&canon);
    }
    false
}

fn write_repeated<W: Write>(mut writer: W, byte: u8, total_bytes: usize) -> io::Result<()> {
    let chunk = [byte; 8192];
    let mut remaining = total_bytes;
    while remaining > 0 {
        let n = remaining.min(chunk.len());
        writer.write_all(&chunk[..n])?;
        remaining -= n;
    }
    writer.flush()
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut mode = String::from("ok");
    let mut sleep_ms: u64 = 0;
    let mut read_file: Option<PathBuf> = None;
    let mut write_file: Option<PathBuf> = None;
    let mut pid_file: Option<PathBuf> = None;
    let mut bytes_count: usize = 0;
    let mut exit_leader = false;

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
            "--write-file" if i + 1 < args.len() => {
                write_file = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--pid-file" if i + 1 < args.len() => {
                pid_file = Some(PathBuf::from(&args[i + 1]));
                i += 2;
            }
            "--bytes" if i + 1 < args.len() => {
                bytes_count = args[i + 1].parse().unwrap_or(0);
                i += 2;
            }
            "--exit-leader" => {
                exit_leader = true;
                i += 1;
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
            // An optional pid file tells a test the child is running, so a live cancel can
            // wait for the spawn instead of guessing how long it takes.
            if let Some(path) = &pid_file
                && let Err(err) = fs::write(path, format!("{}\n", std::process::id()))
            {
                eprintln!("failed writing pid file: {err}");
                return ExitCode::from(66);
            }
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
        "spawn-grandchild" => {
            let Some(pid_path) = pid_file else {
                eprintln!("spawn-grandchild requires --pid-file");
                return ExitCode::from(2);
            };
            // Spawn a SIGTERM-ignoring grandchild in the SAME process group that
            // intentionally inherits stdout and stderr to test whole-group SIGKILL
            // reaping and bounded pipe draining.
            let script = concat!(
                "trap '' TERM; ",
                "printf '%s\\n' \"$$\" > \"$1\"; ",
                "if [ -x /bin/sleep ]; then exec /bin/sleep 30; else exec /usr/bin/sleep 30; fi"
            );
            let child = match Command::new("/bin/sh")
                .args(["-c", script, "_", &pid_path.to_string_lossy()])
                .stdin(Stdio::null())
                .stdout(Stdio::inherit())
                .stderr(Stdio::inherit())
                .spawn()
            {
                Ok(c) => c,
                Err(err) => {
                    eprintln!("failed spawning grandchild: {err}");
                    return ExitCode::from(66);
                }
            };
            let grandchild_pid = child.id();
            // Wait up to 1s for the grandchild to install trap '' TERM and write its pid file.
            let wait_start = Instant::now();
            while wait_start.elapsed() < Duration::from_secs(1) {
                if let Ok(raw) = fs::read_to_string(&pid_path)
                    && !raw.trim().is_empty()
                {
                    break;
                }
                thread::sleep(Duration::from_millis(5));
            }
            println!(
                "{{\"mode\":\"spawn-grandchild\",\"pid\":{},\"grandchild_pid\":{grandchild_pid}}}",
                std::process::id()
            );
            let _ = io::stdout().flush();
            if exit_leader {
                // Intentionally leave the grandchild running in the process group while the
                // leader exits cleanly.
                return ExitCode::SUCCESS;
            }
            let total = Duration::from_millis(sleep_ms.max(5_000));
            let start = Instant::now();
            while start.elapsed() < total {
                thread::sleep(Duration::from_millis(20));
            }
            ExitCode::SUCCESS
        }
        "flood-stdout" => {
            if let Err(err) = write_repeated(io::stdout().lock(), b'A', bytes_count) {
                eprintln!("flood-stdout write error: {err}");
                return ExitCode::from(66);
            }
            ExitCode::SUCCESS
        }
        "flood-stderr" => {
            if write_repeated(io::stderr().lock(), b'E', bytes_count).is_err() {
                return ExitCode::from(66);
            }
            ExitCode::SUCCESS
        }
        "cpu-burn" => {
            // Tight CPU loop designed to trigger kernel RLIMIT_CPU before a longer wall timeout.
            let mut acc: u64 = 1;
            loop {
                acc = acc.wrapping_mul(6364136223846793005).wrapping_add(1);
                std::hint::black_box(acc);
            }
        }
        "write-file" => {
            let Some(path) = write_file else {
                eprintln!("write-file requires --write-file");
                return ExitCode::from(2);
            };
            let mut file = match File::create(&path) {
                Ok(f) => f,
                Err(err) => {
                    eprintln!("failed creating file: {err}");
                    return ExitCode::from(66);
                }
            };
            if let Err(err) = write_repeated(&mut file, b'W', bytes_count) {
                eprintln!("write-file failed: {err}");
                return ExitCode::from(66);
            }
            println!(
                "{{\"mode\":\"write-file\",\"pid\":{},\"bytes_written\":{bytes_count}}}",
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
