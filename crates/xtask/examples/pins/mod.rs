//! The pinned sibling programs that `tests/e2e/lib/build_pin.sh` built, for the case programs that judge or run them.
//!
//! The folder holds `<component>` and `<component>.build.json` for each program. `gate-verify-03/pins.toml` registers
//! what each has to be.

use std::cell::OnceCell;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use fquarry_core::ids::OccurrenceId;
use fquarry_core::kernelctl::ComputeBudget;
use fquarry_runtime::intake::{ExecutionControl, RuntimeError};
use fquarry_runtime::supervise::{
    InterruptionTrigger, SupervisionOutcome, WorkerBudget, WorkerRegion, WorkerSpec,
};
use fquarry_verify::oracles::pin_build::{
    ConformanceEligibility, MeasuredProgram, PinnedBuildRecord, RegisteredBuild, compilers_in,
    evaluate_conformance_eligibility,
};
use fquarry_wire::WireDigest;
use fquarry_wire::hex::encode_hex;
use serde::Deserialize;
use serde::de::DeserializeOwned;
use sha2::{Digest as _, Sha256};

const REGISTERED: &str = "crates/fquarry-verify/fixtures/known_answers/gate-verify-03/pins.toml";

pub struct Pins {
    /// The exported commit under test.
    pub tree: PathBuf,
    /// The folder with the pinned programs.
    pub dir: PathBuf,
    fa: OnceCell<MeasuredProgram>,
    frankensim: OnceCell<MeasuredProgram>,
}

#[derive(Deserialize)]
struct Builds {
    builds: Vec<RegisteredBuild>,
}

pub fn read(path: &Path) -> Result<Vec<u8>, String> {
    std::fs::read(path).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn sha256(bytes: &[u8]) -> Result<WireDigest, String> {
    WireDigest::parse_hex(&encode_hex(&Sha256::digest(bytes))).map_err(|e| e.to_string())
}

/// The exit code and the output of a program that ended by itself. The supervisor calls every exit code but 0 an
/// interruption; here it is an answer too, because the pinned programs refuse that way.
pub fn ended(outcome: SupervisionOutcome) -> Result<(i32, Vec<u8>), String> {
    match outcome {
        SupervisionOutcome::Completed {
            exit_code, stdout, ..
        } => Ok((exit_code, stdout)),
        SupervisionOutcome::Interrupted {
            trigger: InterruptionTrigger::WorkerNonZeroExit,
            stdout,
            witness,
            ..
        } => match witness.wait_exit_code {
            Some(exit_code) => Ok((exit_code, stdout)),
            None => Err("ended without an exit code".into()),
        },
        SupervisionOutcome::Interrupted { trigger, .. } => {
            Err(format!("interrupted by {trigger:?}"))
        }
    }
}

/// The value in `cell`, made on first use. A failure leaves the cell empty.
pub fn once<T>(cell: &OnceCell<T>, make: impl FnOnce() -> Result<T, String>) -> Result<&T, String> {
    if let Some(value) = cell.get() {
        return Ok(value);
    }
    let value = make()?;
    Ok(cell.get_or_init(|| value))
}

impl Pins {
    pub fn new(tree: PathBuf, dir: PathBuf) -> Self {
        Self {
            tree,
            dir,
            fa: OnceCell::new(),
            frankensim: OnceCell::new(),
        }
    }

    /// What `pins.toml` says, as far as `T` asks.
    pub fn registered<T: DeserializeOwned>(&self) -> Result<T, String> {
        let text = String::from_utf8(read(&self.tree.join(REGISTERED))?)
            .map_err(|e| format!("{REGISTERED}: {e}"))?;
        toml::from_str(&text).map_err(|e| format!("{REGISTERED}: {e}"))
    }

    pub fn build(&self, component: &str) -> Result<RegisteredBuild, String> {
        let Builds { mut builds } = self.registered()?;
        builds.retain(|build| build.component == component);
        builds
            .pop()
            .ok_or_else(|| format!("{REGISTERED} has no {component}"))
    }

    pub fn record(&self, component: &str) -> Result<PinnedBuildRecord, String> {
        let path = self.dir.join(format!("{component}.build.json"));
        PinnedBuildRecord::decode(&read(&path)?).map_err(|e| e.message)
    }

    /// The digest and the compilers of a pinned program, read once.
    pub fn program(&self, component: &str) -> Result<&MeasuredProgram, String> {
        let cell = if component == "fa" {
            &self.fa
        } else {
            &self.frankensim
        };
        once(cell, || {
            let program = read(&self.dir.join(component))?;
            Ok(MeasuredProgram {
                sha256: sha256(&program)?,
                compilers: compilers_in(&program),
            })
        })
    }

    /// Whether `program` with `record` is the registered build of `component`.
    pub fn eligibility(
        &self,
        component: &str,
        record: &PinnedBuildRecord,
        program: &MeasuredProgram,
    ) -> Result<ConformanceEligibility, String> {
        Ok(evaluate_conformance_eligibility(
            &self.build(component)?,
            record,
            &record.source_pin(),
            program,
        ))
    }

    /// Start a program of the folder as the runtime starts every worker: no environment, a deadline, and only the
    /// named files. It runs in `folder`.
    pub fn start(
        &self,
        program: &str,
        argv: &[&str],
        folder: &Path,
        control: &ExecutionControl,
    ) -> Result<SupervisionOutcome, RuntimeError> {
        let compute = ComputeBudget::new(1_000_000, 8_192).expect("two positive limits");
        let budget = WorkerBudget::from_verb_row(
            "pinned-program",
            10_000,
            500,
            256 * 1024,
            64 * 1024,
            0,
            Vec::new(),
            vec![self.dir.clone(), folder.to_path_buf()],
            true,
            compute,
        )?;
        WorkerRegion::new(WorkerSpec {
            program: self.dir.join(program),
            argv: argv.iter().map(|&arg| arg.to_owned()).collect(),
            env: BTreeMap::new(),
            working_dir: Some(folder.to_path_buf()),
            budget,
            occurrence: OccurrenceId::new("pinned-program").expect("a valid occurrence id"),
        })?
        .run(control)
    }
}
