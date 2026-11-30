//! Standalone JSON example over project-authored synthetic ticket bytes.
//! This is not a registered command, authority receipt or durability qualification.

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;

use fquarry_core::ids::EvidenceCutId;
use fquarry_ledger::{CasError, CasStore, ExchangeExpectation, StoreLimits};
use fquarry_wire::exchange::{BodyEncoding, ExpectedParent};
use serde_json::{Value, json};

const SCHEMA: &str = "fquarry.example.exchange-round-trip.v1";
const SURFACE: &str = "standalone-example-not-a-registered-command";

fn run(root: &Path) -> Result<Value, CasError> {
    let cut = EvidenceCutId::new("synthetic-cut-001")
        .map_err(|_| CasError::InvalidConfiguration("invalid synthetic cut identifier"))?;
    let expected = ExchangeExpectation::new(
        "synthetic_ticket_v1",
        &cut,
        ExpectedParent::Genesis,
        "project-authored-example-v1",
        "project-authored-fixture-access-v1",
        BodyEncoding::CanonicalJson,
    )?;
    let body = br#"{"mass_short_tons":"25","ticket":"fixture-001"}"#;
    let manifest = expected.manifest_for(body)?;
    let store = CasStore::open(root, StoreLimits::default())?;
    let reference = store.put_exchange(body, &manifest, &expected)?;
    drop(store);

    let reopened = CasStore::open(root, StoreLimits::default())?;
    let loaded = reopened.get_exchange(&reference, &expected)?;
    if loaded.body != body || loaded.manifest != manifest {
        return Err(CasError::Integrity("persisted synthetic exchange changed"));
    }
    let retried = reopened.put_exchange(body, &manifest, &expected)?;
    let retry_matched = reference == retried;
    if !retry_matched {
        return Err(CasError::Integrity(
            "exact retry changed the manifest reference",
        ));
    }
    Ok(json!({
        "schema": SCHEMA,
        "surface": SURFACE,
        "synthetic": true,
        "status": "ok",
        "exit_code": 0,
        "refusal_code": null,
        "body_bytes": loaded.manifest.bytes.value().to_string(),
        "body_digest": loaded.manifest.body.as_str(),
        "manifest_digest": reference.digest().as_str(),
        "reopened": true,
        "exact_retry_matched": retry_matched
    }))
}

fn emit(value: Value, exit_code: u8) -> ExitCode {
    let mut output = io::stdout().lock();
    if writeln!(output, "{value}").is_err() {
        return ExitCode::from(5);
    }
    ExitCode::from(exit_code)
}

fn main() -> ExitCode {
    let mut arguments = std::env::args_os().skip(1);
    let (Some(root), None) = (arguments.next(), arguments.next()) else {
        return emit(
            json!({
                "schema": SCHEMA,
                "surface": SURFACE,
                "synthetic": true,
                "status": "error",
                "exit_code": 2,
                "refusal_code": null,
                "message": "usage: exchange_round_trip <dedicated-store-directory>"
            }),
            2,
        );
    };
    match run(Path::new(&root)) {
        Ok(value) => emit(value, 0),
        Err(error) => {
            let exit_code = error.exit_code();
            emit(
                json!({
                    "schema": SCHEMA,
                    "surface": SURFACE,
                    "synthetic": true,
                    "status": "refused",
                    "exit_code": exit_code,
                    "refusal_code": error.code(),
                    "message": error.to_string()
                }),
                exit_code,
            )
        }
    }
}
