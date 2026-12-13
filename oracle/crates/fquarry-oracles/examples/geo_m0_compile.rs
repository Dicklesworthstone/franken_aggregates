#![forbid(unsafe_code)]
//! Prebuilt `BD-052` (`GATE-GEO-04` M0) dev-only oracle compiler executable.
//!
//! Compiles P1 and N1..N4 `FMT-GEO-1` exchange files from pinned synthetic `EPSG:2276`
//! (US Survey Foot) + `NAVD88` coordinates and writes canonical JCS `support_mapping.json`,
//! `<case>.manifest.json`, and `<case>.body.jcs.json` files to `--out-dir <DIR>`.

use std::path::PathBuf;
use std::process::ExitCode;

use fquarry_oracles::geo_m0::{
    M0_GEO_CUT_ID, M0_GEO_PRODUCER_ID, M0_GEO_SOFTWARE_VERSION, write_all_m0_cases_to_dir,
};
use fquarry_wire::canonical::DecodeBudget;
use fquarry_wire::exchange::geo::{CompiledGeoArtifact, blake3_bytes};
use serde_json::{Value, json};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.len() != 2 || args[0] != "--out-dir" {
        eprintln!("usage: geo_m0_compile --out-dir <DIR>");
        return ExitCode::from(2);
    }
    let out_dir = PathBuf::from(&args[1]);
    match write_all_m0_cases_to_dir(&out_dir) {
        Ok(cases) => {
            let mut case_rows: Vec<Value> = Vec::with_capacity(cases.len());
            for c in &cases {
                let art =
                    CompiledGeoArtifact::decode_strict(&c.body_bytes, DecodeBudget::standard())
                        .expect("compiled artifact decodes strictly");
                case_rows.push(json!({
                    "case_id": c.case_id,
                    "purpose": c.manifest.purpose,
                    "body_digest": c.manifest.body.as_str(),
                    "body_bytes": c.body_bytes.len(),
                    "manifest_ctx_digest": art.manifest.as_str(),
                    "horizontal_tol_mm": art.error_budget.horizontal_tol_mm.value().to_string(),
                    "vertical_tol_mm": art.error_budget.vertical_tol_mm.value().to_string(),
                    "lane_distances_m": art
                        .lanes
                        .iter()
                        .map(|l| json!({
                            "lane_id": l.id,
                            "from": l.from,
                            "to": l.to,
                            "distance_m": l.metrics.distance_m.value().to_string(),
                            "elevation_delta_mm": l.metrics.elevation_delta_mm.value().to_string(),
                        }))
                        .collect::<Vec<_>>(),
                }));
            }
            let pack_digest = {
                let mut combined = Vec::new();
                for c in &cases {
                    combined.extend_from_slice(c.case_id.as_bytes());
                    combined.push(b':');
                    combined.extend_from_slice(&c.body_bytes);
                }
                blake3_bytes(&combined)
            };
            let out = json!({
                "cut": M0_GEO_CUT_ID,
                "producer_id": M0_GEO_PRODUCER_ID,
                "software_version": M0_GEO_SOFTWARE_VERSION,
                "out_dir": out_dir.to_string_lossy(),
                "exchange_pack_digest": pack_digest.as_str(),
                "cases": case_rows,
            });
            println!("{out}");
            ExitCode::SUCCESS
        }
        Err(msg) => {
            eprintln!("geo_m0_compile failed: {msg}");
            ExitCode::from(8)
        }
    }
}
