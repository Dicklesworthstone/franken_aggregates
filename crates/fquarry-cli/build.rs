//! Fingerprint the source inputs and compiler; this is not a verifier admission.
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn collect(directory: &Path, paths: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(directory).expect("read source directory") {
        let path = entry.expect("source entry").path();
        if path.is_dir() {
            collect(&path, paths);
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            paths.push(path);
        }
    }
}

fn main() {
    let manifest = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").expect("manifest directory"));
    let root = manifest
        .parent()
        .and_then(Path::parent)
        .expect("workspace root");
    let mut paths = vec![
        root.join("Cargo.toml"),
        root.join("Cargo.lock"),
        root.join("rust-toolchain.toml"),
        manifest.join("build.rs"),
    ];
    for package in [
        "fquarry-cli",
        "fquarry-core",
        "fquarry-ledger",
        "fquarry-runtime",
        "fquarry-wire",
    ] {
        let directory = root.join("crates").join(package);
        paths.push(directory.join("Cargo.toml"));
        let source = directory.join("src");
        println!("cargo:rerun-if-changed={}", source.display());
        collect(&source, &mut paths);
    }
    for registry in [
        "verbs.toml",
        "scope.toml",
        "refusals.toml",
        "refusal_docs.toml",
        "forecast_lanes.toml",
        "rider_dispositions.toml",
        "rider_trust.json",
        "sources.toml",
        "m0_week1_mirror_r2.toml",
        "dialects.toml",
    ] {
        paths.push(root.join("registries").join(registry));
    }
    paths.sort();
    paths.dedup();
    let mut hash = blake3::Hasher::new();
    hash.update(b"fquarry.source-build.v1\0");
    for path in paths {
        println!("cargo:rerun-if-changed={}", path.display());
        let name = path
            .strip_prefix(root)
            .expect("workspace source")
            .to_string_lossy();
        let bytes = fs::read(&path).expect("read build input");
        hash.update(&(name.len() as u64).to_be_bytes());
        hash.update(name.as_bytes());
        hash.update(&(bytes.len() as u64).to_be_bytes());
        hash.update(&bytes);
    }
    let compiler = Command::new(env::var_os("RUSTC").expect("Rust compiler"))
        .arg("-vV")
        .output()
        .expect("compiler identity");
    assert!(compiler.status.success(), "compiler identity unavailable");
    hash.update(&compiler.stdout);
    for name in [
        "TARGET",
        "PROFILE",
        "OPT_LEVEL",
        "DEBUG",
        "CARGO_ENCODED_RUSTFLAGS",
    ] {
        println!("cargo:rerun-if-env-changed={name}");
        hash.update(name.as_bytes());
        hash.update(env::var(name).unwrap_or_default().as_bytes());
        hash.update(b"\0");
    }
    println!(
        "cargo:rustc-env=FQUARRY_BUILD_DIGEST={}",
        hash.finalize().to_hex()
    );
    println!(
        "cargo:rustc-env=FQUARRY_BUILD_TARGET={}",
        env::var("TARGET").expect("target")
    );
}
