//! Command-line face of the intake lab for `tests/e2e/bd-010.01.sh` and `tests/e2e/bd-010.sh`: one JSON object
//! per call.
//!
//! Exit 0: the statement in the output holds. 2: usage. 5: a file could not be read or written.
//! 8 (FQUARRY-REF-530): a schedule failed its check, a saved schedule did not replay, or a report is incomplete.

use std::fs;
use std::process::ExitCode;

use fquarry_runtime::lab_harness::{
    AdverseSchedulePoint, LabFaultInjection, check_lab_trace, run_lab_intake_schedule_with_fault,
    run_registered_seed_determinism_protocol,
};
use fquarry_runtime::lab_search::{
    PointSearch, ScheduleSearchLimits, ScheduleSearchReport, replay_schedule,
    search_fault_with_seeds, search_point,
};
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

const USAGE: &str = "usage: intake_schedules limits | search POINT LIMITS | planted LIMITS SCHEDULE_OUT \
| replay SCHEDULE planted|healthy | seeds COUNT | adverse FAULT SEEDS | report LIMITS POINT_SEARCH...";
const PLANTED: LabFaultInjection = LabFaultInjection::PlantedReleaseBeforeReap;
const PLANTED_POINT: AdverseSchedulePoint = AdverseSchedulePoint::NormalCommit;

/// An output and its exit code, or an exit code with a message.
type Outcome = Result<(Value, u8), (u8, String)>;

fn value(found: impl Serialize) -> Value {
    serde_json::to_value(found).expect("reports always serialize")
}

fn read<T: DeserializeOwned>(path: &str) -> Result<T, (u8, String)> {
    let bytes = fs::read(path).map_err(|e| (5, format!("{path}: {e}")))?;
    serde_json::from_slice(&bytes).map_err(|e| (8, format!("{path}: {e}")))
}

fn failed(mut output: Value, why: &str) -> (Value, u8) {
    output["refusal_code"] = json!("FQUARRY-REF-530");
    output["violated"] = json!(why);
    (output, 8)
}

fn run(args: &[&str]) -> Outcome {
    let refuse = |why| (8, why);
    match args {
        ["limits"] => {
            let limits = ScheduleSearchLimits::REGISTERED;
            Ok((
                json!({"limits": limits, "limits_digest": limits.digest()}),
                0,
            ))
        }
        ["search", point, limits] => {
            let point = serde_json::from_value(json!(point))
                .map_err(|_| (2, format!("unknown point {point}")))?;
            let (found, failing) =
                search_point(read(limits)?, point, LabFaultInjection::None).map_err(refuse)?;
            Ok(match failing {
                None => (value(found), 0),
                Some(failing) => failed(value(found), &failing.message),
            })
        }
        ["planted", limits, saved] => {
            let (found, failing) =
                search_point(read(limits)?, PLANTED_POINT, PLANTED).map_err(refuse)?;
            let Some(failing) = failing else {
                return Ok((value(found), 0));
            };
            let bytes = failing
                .schedule
                .to_canonical_bytes()
                .map_err(|e| (8, format!("the failing schedule could not be saved: {e:?}")))?;
            fs::write(saved, bytes).map_err(|e| (5, format!("{saved}: {e}")))?;
            let mut output = value(found);
            output["decisions"] = json!(failing.prefix.decisions().len());
            Ok(failed(output, &failing.message))
        }
        ["replay", saved, program @ ("planted" | "healthy")] => {
            let bytes = fs::read(saved).map_err(|e| (5, format!("{saved}: {e}")))?;
            let fault = if *program == "planted" {
                PLANTED
            } else {
                LabFaultInjection::None
            };
            let output = json!({"point": PLANTED_POINT, "fault_injection": fault});
            Ok(
                match replay_schedule(&bytes, PLANTED_POINT, fault).map_err(refuse)? {
                    Ok(()) => (output, 0),
                    Err(violated) => failed(output, &violated),
                },
            )
        }
        ["seeds", count] => {
            let count = count.parse().map_err(|_| (2, USAGE.to_owned()))?;
            let report = run_registered_seed_determinism_protocol(count);
            // The step log admits no fractional JSON number, so the bound travels as a decimal string.
            let bound = format!("{:.7}", report.one_sided_95_zero_miss_bound);
            let mut protocol = value(report);
            protocol["one_sided_95_zero_miss_bound"] = json!(bound);
            Ok((
                json!({
                    "protocol": protocol,
                    "planted": search_fault_with_seeds(count, PLANTED_POINT, PLANTED),
                }),
                0,
            ))
        }
        // Every adverse point under seeds `0..SEEDS`, with the first seed whose trace fails a requirement.
        ["adverse", fault, seeds] => {
            let fault: LabFaultInjection = serde_json::from_value(json!(fault))
                .map_err(|_| (2, format!("unknown fault {fault}")))?;
            let seeds: u64 = seeds.parse().map_err(|_| (2, USAGE.to_owned()))?;
            let mut violated = None;
            let points: Vec<_> = AdverseSchedulePoint::ALL
                .iter()
                .map(|&point| {
                    let failing = (0..seeds).find_map(|seed| {
                        let trace = run_lab_intake_schedule_with_fault(seed, point, 250, fault);
                        let why = check_lab_trace(&trace).err()?;
                        Some(json!({"seed": seed, "violated": why, "steps": trace.interleaving_steps}))
                    });
                    if let (None, Some(first)) = (&violated, &failing) {
                        violated = first["violated"].as_str().map(str::to_owned);
                    }
                    json!({"point": point, "first_failing": failing})
                })
                .collect();
            let output = json!({"fault_injection": fault, "seeds": seeds, "points": points});
            Ok(match violated {
                None => (output, 0),
                Some(violated) => failed(output, &violated),
            })
        }
        ["report", limits, points @ ..] => {
            let points = points
                .iter()
                .map(|path| read::<PointSearch>(path))
                .collect::<Result<Vec<_>, _>>()?;
            let report = ScheduleSearchReport::new(read(limits)?, points);
            let output = json!({"report_digest": report.digest(), "report": report});
            Ok(match report.check() {
                Ok(()) => (output, 0),
                Err(why) => failed(output, &why),
            })
        }
        _ => Err((2, USAGE.to_owned())),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match run(&args) {
        Ok((output, code)) => {
            println!("{output}");
            ExitCode::from(code)
        }
        Err((code, message)) => {
            eprintln!("{message}");
            ExitCode::from(code)
        }
    }
}
