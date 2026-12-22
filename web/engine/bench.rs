//! The repository's known answers and planted mistakes, run whole in the browser. A second small
//! program beside `engine.rs`: it carries every fixture, so the page loads it only when asked.

use std::collections::BTreeMap;
use std::io::Read;

use fquarry_verify::known_answers::{
    acct, blast, cap, dep, disp, haul, int_num, logi, logi_int, mkt, plant, qual, tally, twin, wall,
};
use fquarry_wire::WireDigest;
use serde_json::{Value, json};

fn text(e: impl std::fmt::Display) -> String {
    e.to_string()
}

struct Cell {
    id: String,
    title: String,
    result: Result<String, String>,
}
fn plain(s: &str) -> String {
    s.replace(['_', '-'], " ")
}
fn short(d: &WireDigest) -> String {
    d.as_str().chars().take(12).collect()
}
fn cell(id: &str, title: &str, result: Result<String, String>) -> Cell {
    Cell { id: id.into(), title: title.into(), result }
}
/// A planted mistake counts as caught only when the refusal it should raise is the one raised.
fn caught<E: std::fmt::Display>(id: &str, r: Result<(bool, String), E>) -> Cell {
    let result = match r {
        Ok((true, code)) => Ok(code),
        Ok((false, code)) => Err(format!("slipped through: {code}")),
        Err(e) => Err(e.to_string()),
    };
    cell(id, &plain(id), result)
}
/// A battery that runs all its planted mistakes in one call and names those it caught.
fn together<E: std::fmt::Display>(ids: &[&str], r: Result<Vec<String>, E>) -> Vec<Cell> {
    let done = r.map_err(|e| e.to_string());
    ids.iter()
        .map(|id| {
            let hit = match &done {
                Ok(names) if names.iter().any(|n| n == id) => Ok("caught".to_string()),
                Ok(_) => Err("not run".to_string()),
                Err(e) => Err(e.clone()),
            };
            cell(id, &plain(id), hit)
        })
        .collect()
}
macro_rules! ran {
    ($run:expr) => {
        $run.map(|r| short(&r.output_digest)).map_err(|e| e.detail)
    };
}
macro_rules! by_step {
    ($all:expr) => {
        $all.iter().map(|f| (f.step_id.clone(), f.clone())).collect::<BTreeMap<_, _>>()
    };
}
/// A fixture with the last digit of its first expected number changed, for a visitor who wants to
/// see the bench fail.
fn spoiled(text: &str) -> String {
    let Some(from) = text.find("[expected") else { return text.to_string() };
    let end = text[from..].lines().find_map(|line| {
        let value = line.split_once("= \"")?.1.strip_suffix('"')?;
        value.bytes().all(|b| b.is_ascii_digit()).then_some(line)
    });
    let Some(line) = end.filter(|l| l.len() > 2) else { return text.to_string() };
    let (head, last) = line[..line.len() - 1].split_at(line.len() - 2);
    let digit = (last.parse::<u8>().unwrap_or(0) + 1) % 10;
    text.replacen(line, &format!("{head}{digit}\""), 1)
}
/// Batteries whose fixtures are evaluated straight from their text, and whose controls report
/// for themselves whether the right refusal came back.
macro_rules! from_text {
    ($m:ident, $fixtures:ident, $controls:ident, $spoil:expr) => {{
        let raw: BTreeMap<&str, &str> = $m::$fixtures.into_iter().collect();
        let cases = $m::$fixtures
            .iter()
            .map(|(id, text)| {
                let text = if $spoil == Some(*id) { spoiled(text) } else { text.to_string() };
                let r = $m::evaluate_fixture_str(&text).map(|r| short(&r.fixture_digest));
                cell(id, &plain(id), r.map_err(|e| e.detail))
            })
            .collect();
        let faults = $m::$controls
            .iter()
            .map(|id| {
                let r = $m::run_control_from_map(&raw, id);
                caught(id, r.map(|r| (r.passed_as_expected, r.refusal())))
            })
            .collect();
        (cases, faults)
    }};
}
trait Observed {
    fn refusal(&self) -> String;
}
macro_rules! observed {
    ($($t:ty),+) => {$(
        impl Observed for $t {
            fn refusal(&self) -> String {
                self.observed_refusal_code.clone().unwrap_or_default()
            }
        }
    )+};
}
observed!(disp::DispControlReport, tally::TallyControlReport, int_num::IntNumControlReport);

fn bench(q: &Value) -> Result<Value, String> {
    let suite = q.get("suite").and_then(Value::as_str).unwrap_or("");
    let spoil = q.get("spoil").and_then(Value::as_str);
    let (cases, faults): (Vec<Cell>, Vec<Cell>) = match suite {
        "acct" => {
            let (all, cut) = (acct::load_pinned_roster().map_err(text)?, acct::GATE_ACCT_01_CUT);
            let by = by_step!(all);
            let faults = acct::GATE_ACCT_01_NEGATIVE_CONTROLS.iter().map(|id| {
                let same = |r: acct::NegativeControlResult| {
                    let ok = r.expected_refusal == r.actual_refusal && r.expected_exit == r.actual_exit;
                    (ok, r.actual_refusal)
                };
                caught(id, acct::run_negative_control(id, &by, cut).map(same))
            });
            (all.iter().map(|f| cell(&f.step_id, &f.title, ran!(acct::run_case(f, cut)))).collect(), faults.collect())
        }
        "blast" => {
            let (all, cut) = (blast::load_pinned_roster().map_err(text)?, blast::GATE_BLAST_01_CUT);
            let faults = blast::run_mutated_controls(&by_step!(all), cut).map(|r| r.control_step_ids);
            (
                all.iter().map(|f| cell(&f.step_id, &plain(&f.kind), ran!(blast::run_case(f, cut)))).collect(),
                together(&blast::GATE_BLAST_01_MUTATED_CONTROL_IDS, faults),
            )
        }
        "cap" => {
            let (all, cut) = (cap::load_pinned_fixtures().map_err(text)?, cap::GATE_CAP_01_CUT);
            let cases = cap::GATE_CAP_01_STEP_IDS.iter().filter_map(|id| all.get(*id));
            let faults = cap::GATE_CAP_01_MUTATED_CONTROLS.iter();
            (
                cases.map(|f| cell(&f.step_id, &f.title, ran!(cap::run_case(f, cut)))).collect(),
                faults.map(|id| cell(id, &plain(id), ran!(cap::run_control(id, &all, cut)))).collect(),
            )
        }
        "dep" => {
            let (all, cut) = (dep::load_pinned_roster().map_err(text)?, dep::GATE_DEP_01_CUT);
            let faults = dep::GATE_DEP_01_NEGATIVE_CONTROL_IDS.iter();
            (
                all.iter().map(|f| cell(&f.step_id, &f.title, ran!(dep::run_case(f, cut)))).collect(),
                faults.map(|id| cell(id, &plain(id), ran!(dep::run_negative_control(&all, id, cut)))).collect(),
            )
        }
        "haul" => {
            let (all, cut) = (haul::load_pinned_roster().map_err(text)?, haul::GATE_HAUL_01_CUT);
            let faults = haul::run_mutated_controls(&by_step!(all), cut).map(|r| r.control_step_ids);
            (
                all.iter().map(|f| cell(&f.step_id, &f.title, ran!(haul::run_case(f, cut)))).collect(),
                together(&haul::GATE_HAUL_01_MUTATED_CONTROLS, faults),
            )
        }
        "logi" => {
            let (all, cut) = (logi::load_pinned_fixtures().map_err(text)?, logi::GATE_LOGI_01_CUT);
            let cases = logi::GATE_LOGI_01_STEP_IDS.iter().filter_map(|id| all.get(*id));
            let faults = logi::GATE_LOGI_01_MUTATED_CONTROLS.iter().map(|id| {
                let same = |r: logi::LogiControlResult| {
                    let ok = r.expected_refusal == r.actual_refusal && r.expected_exit == r.actual_exit;
                    (ok, r.actual_refusal)
                };
                caught(id, logi::run_control(id, &all, cut).map(same))
            });
            (cases.map(|f| cell(&f.step_id, &f.title, ran!(logi::run_case(f, cut)))).collect(), faults.collect())
        }
        "logi_int" => {
            let (all, cut) = (logi_int::load_pinned_roster().map_err(text)?, logi_int::GATE_LOGI_02_CUT);
            let foe = logi_int::load_pinned_rounding_adversary().map_err(text)?;
            let faults = logi_int::run_mutated_controls(&by_step!(all), &foe, cut).map(|r| r.control_ids);
            (
                all.iter().map(|f| cell(&f.step_id, &f.plan_name, ran!(logi_int::run_case(f, cut)))).collect(),
                together(&logi_int::GATE_LOGI_02_MUTATED_CONTROL_IDS, faults),
            )
        }
        "mkt" => {
            let (all, cut) = (mkt::load_pinned_roster().map_err(text)?, mkt::GATE_MKT_02_CUT);
            let by = by_step!(all);
            let faults = mkt::run_mutated_controls(&by, cut).map(|r| r.control_step_ids);
            (
                all.iter().map(|f| cell(&f.step_id, &plain(&f.kind), ran!(mkt::run_case(f, cut, Some(&by))))).collect(),
                together(&mkt::GATE_MKT_02_MUTATED_CONTROL_IDS, faults),
            )
        }
        "plant" => {
            let (all, cut) = (plant::load_pinned_roster().map_err(text)?, plant::GATE_PLANT_01_CUT);
            let faults = plant::GATE_PLANT_01_NEGATIVE_CONTROL_IDS.iter();
            (
                all.iter().map(|f| cell(&f.step_id, &f.title, ran!(plant::run_case(f, cut)))).collect(),
                faults.map(|id| cell(id, &plain(id), ran!(plant::run_negative_control(&all, id, cut)))).collect(),
            )
        }
        "qual" => {
            let (all, cut) = (qual::load_pinned_roster().map_err(text)?, qual::GATE_QUAL_01_CUT);
            let faults = qual::run_mutated_controls(&by_step!(all), cut).map(|r| r.control_step_ids);
            (
                all.iter().map(|f| cell(&f.step_id, &plain(&f.kind), ran!(qual::run_case(f, cut)))).collect(),
                together(&qual::GATE_QUAL_01_MUTATED_CONTROL_IDS, faults),
            )
        }
        "twin" => {
            let (all, cut) = (twin::load_pinned_roster().map_err(text)?, twin::GATE_TWIN_01_CUT);
            let faults = twin::GATE_TWIN_01_MUTATED_CONTROL_IDS.iter();
            (
                all.iter().map(|f| cell(&f.step_id, &f.title, ran!(twin::run_case(f, cut)))).collect(),
                faults.map(|id| cell(id, &plain(id), ran!(twin::run_mutated_control(&all, id, cut)))).collect(),
            )
        }
        "wall" => {
            let cases = wall::FROZEN_WALL_FIXTURE_FILES.iter().map(|(id, _, _)| {
                let Some((f, _)) = wall::frozen_wall_fixture_by_id(id) else {
                    return cell(id, "", Err("missing".into()));
                };
                let r = wall::classify_wall_fixture(&f);
                let seal = if r.matched_expectation { Ok(short(&r.record_hash)) } else { Err("no match".into()) };
                cell(id, &plain(&serde_json::to_string(&f.case_kind).unwrap_or_default().replace("\"", "")), seal)
            });
            let faults = wall::GATE_WALL_01_MUTATED_CONTROL_IDS.iter().map(|id| match wall::run_mutated_control(id) {
                Ok(r) if r.passed_as_expected => cell(id, &r.description, Ok(short(&r.inputs_digest))),
                Ok(r) => cell(id, &r.description, Err(r.observed_behavior)),
                Err(e) => cell(id, "", Err(e)),
            });
            (cases.collect(), faults.collect())
        }
        "disp" => from_text!(disp, PINNED_GATE_DISP_01_FIXTURES, GATE_DISP_01_CONTROLS, spoil),
        "tally" => from_text!(tally, PINNED_GATE_TALLY_01_FIXTURES, GATE_TALLY_01_CONTROLS, spoil),
        "int_num" => from_text!(int_num, PINNED_INT_NUM_001_FIXTURES, INT_NUM_001_CONTROLS, spoil),
        other => return Err(format!("unknown suite {other}")),
    };
    let rows = |v: Vec<Cell>| -> Vec<Value> {
        v.into_iter()
            .map(|c| match c.result {
                Ok(seal) => json!({"id": c.id, "title": c.title, "ok": true, "seal": seal}),
                Err(why) => json!({"id": c.id, "title": c.title, "ok": false, "seal": why}),
            })
            .collect()
    };
    Ok(json!({"cases": rows(cases), "faults": rows(faults)}))
}

fn main() {
    let mut raw = String::new();
    let reply = std::io::stdin()
        .read_to_string(&mut raw)
        .map_err(text)
        .and_then(|_| serde_json::from_str::<Value>(&raw).map_err(text))
        .and_then(|q| bench(&q));
    println!(
        "{}",
        match reply {
            Ok(data) => json!({"ok": true, "synthetic": true, "data": data}),
            Err(why) => json!({"ok": false, "error": why}),
        }
    );
}
