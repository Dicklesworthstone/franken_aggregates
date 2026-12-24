//! Unit, known-answer, negative-control, producer-registration, and property tests
//! for BD-014 (`GATE-VERIFY-02` stage designs, `registries/power_register.toml`,
//! `tools/oc/oc_suite.py`, and `tools/oc/plan_lint.py`).

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use fquarry_verify::gates::stage_design::{
    PowerRegisterRow, Section45StageRow, StageDesignEntry, StageDesignKind, compute_stage_key,
    lint_fact_anchors, lint_plan_stages, parse_mor_case_ids, parse_power_register_toml,
    parse_section_45_3_rows, parse_stage_designs_toml,
};
use fquarry_verify::known_answers::blake3_wire_digest;
use fquarry_wire::WireDigest;
use proptest::prelude::*;
use serde_json::{Value, json};
use tempfile::tempdir;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_path_buf()
}

/// What `tools/oc/oc_suite.py` prints for one number.
fn oc_suite(option: &str, number: i32) -> Value {
    let ran = Command::new("python3")
        .arg("-I")
        .arg(repo_root().join("tools/oc/oc_suite.py"))
        .args([option, &number.to_string()])
        .output()
        .expect("run oc_suite.py");
    assert!(ran.status.success(), "{option} {number}");
    serde_json::from_slice(&ran.stdout).expect("one JSON answer")
}

#[test]
fn real_plan_stage_rows_and_python_blake3_parity() {
    let root = repo_root();
    let plan = fs::read_to_string(root.join("COMPREHENSIVE_PLAN_FOR_FRANKEN_AGGREGATES.md"))
        .expect("read plan");
    let rows = parse_section_45_3_rows(&plan);
    assert_eq!(rows.len(), 161, "§45.3 has exactly 161 7-column stage rows");
    let m0_exits: Vec<&Section45StageRow> = rows
        .iter()
        .filter(|r| r.milestone == "M0" && r.treatment == "exit")
        .collect();
    assert_eq!(m0_exits.len(), 40, "M0 has exactly 40 exit stage rows");

    // Verify registries/stage_designs.toml & registries/power_register.toml pass Rust lint.
    let designs = parse_stage_designs_toml(
        &fs::read_to_string(root.join("registries/stage_designs.toml")).unwrap(),
    )
    .unwrap();
    let power = parse_power_register_toml(
        &fs::read_to_string(root.join("registries/power_register.toml")).unwrap(),
    )
    .unwrap();
    assert_eq!(designs.len(), 161);
    assert!(power.len() >= 6);

    let summary = lint_plan_stages(&rows, &designs, &power, &root, "M0", None);
    assert!(
        summary.passed,
        "real M0 stage lint failed: {:?}",
        summary.issues
    );
    assert_eq!(summary.exit_code, 0);

    // Every FACT of the real plan has an anchor, by this lint as by tools/oc/plan_lint.py.
    let mor_case = fs::read_to_string(root.join("MOR_CASE.md")).expect("read MOR_CASE.md");
    let unanchored = lint_fact_anchors(&plan, &parse_mor_case_ids(&mor_case));
    assert!(unanchored.is_empty(), "{unanchored:?}");

    // Byte-for-byte BLAKE3 parity check between Rust `blake3_wire_digest` and Python `tools/oc/plan_lint.py`!
    let oc_bytes = fs::read(root.join("tools/oc/oc_suite.py")).unwrap();
    let rust_digest = blake3_wire_digest(&oc_bytes);
    let out = Command::new("python3")
        .args([
            "-I",
            root.join("tools/oc/plan_lint.py").to_str().unwrap(),
            "--plan",
            "x",
            "--designs",
            "x",
            "--power",
            "x",
            "--mor-case",
            "x",
            "--blake3-file",
            root.join("tools/oc/oc_suite.py").to_str().unwrap(),
        ])
        .output()
        .expect("run plan_lint --blake3-file");
    assert!(out.status.success());
    let py_digest = String::from_utf8(out.stdout).unwrap().trim().to_owned();
    assert_eq!(py_digest, rust_digest.as_str());
}

#[test]
fn tools_oc_suite_reproduces_all_12_known_answer_rows_under_python3_isolated() {
    let root = repo_root();
    let out = Command::new("python3")
        .args([
            "-I",
            root.join("tools/oc/oc_suite.py").to_str().unwrap(),
            "--check",
        ])
        .output()
        .expect("run tools/oc/oc_suite.py --check");
    assert!(
        out.status.success(),
        "oc_suite.py failed: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let val: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(val["passed"], true);
    assert_eq!(val["mismatches"].as_array().unwrap().len(), 0);
    assert_eq!(val["property_failures"].as_array().unwrap().len(), 0);

    // Explicitly assert every printed value from the BD-014 §40.7/§41.3 table:
    let c = &val["computed"];
    assert_eq!(c["zero_failure_px_pct"]["20"], 13.91);
    assert_eq!(c["zero_failure_px_pct"]["59"], 4.95);
    assert_eq!(c["zero_failure_px_pct"]["72"], 4.08);
    assert_eq!(c["zero_failure_px_pct"]["100"], 2.95);
    assert_eq!(c["zero_failure_px_pct"]["299"], 1.0);
    assert_eq!(c["plant_promotion_single"]["0.005"], 0.91);
    assert_eq!(c["plant_promotion_single"]["0.01"], 0.736);
    assert_eq!(c["plant_promotion_single"]["0.02"], 0.403);
    assert_eq!(c["plant_promotion_single"]["0.05"], 0.037);
    assert_eq!(c["plant_promotion_two_panels"]["0.005"], 0.828);
    assert_eq!(c["plant_promotion_two_panels"]["0.01"], 0.541);
    assert_eq!(c["plant_promotion_two_panels"]["0.02"], 0.163);
    assert_eq!(c["plant_promotion_two_panels"]["0.05"], 0.0014);
    assert_eq!(c["rejected_0_of_72_x_2"]["0.005"], 0.486);
    assert_eq!(c["rejected_0_of_72_x_2"]["0.01"], 0.235);
    assert_eq!(c["request_alpha_sequence"]["1"], 0.025);
    assert_eq!(c["request_alpha_sequence"]["10"], 0.000455);
    assert_eq!(c["dot_contract_lane"]["m_47_effective_items"], 341.8);
    assert_eq!(c["dot_contract_lane"]["m_46_effective_items"], 339.7);
    assert_eq!(c["lifetime_alpha_px22"]["naive_100"], 0.92048);
    assert_eq!(c["lifetime_alpha_px22"]["spent_100"], 0.049505);
    assert_eq!(c["joint_coverage_ka31"], 0.0059205);
    assert_eq!(c["rare_regime_ka34"]["pooled_p"], 0.0278);
    assert_eq!(c["rare_regime_ka34"]["p_pass_x_le_80_n_2000"], 0.999309);
    assert_eq!(c["ever_alarm_repeated_looks"], 0.95245);
    assert_eq!(c["fa1_dispatch_pilot"]["two_sided_238_icc_005_days"], 12.8);
    assert_eq!(c["fa1_dispatch_pilot"]["two_sided_238_icc_020_days"], 48.36);
    assert_eq!(c["fa1_dispatch_pilot"]["one_sided_197_icc_005_days"], 10.6);
    assert_eq!(c["fa1_dispatch_pilot"]["one_sided_197_icc_020_days"], 40.03);
    assert_eq!(c["kat_agg_16_feed_sizing"]["r_111_bytes"], 8168);
    assert_eq!(c["kat_agg_16_feed_sizing"]["r_112_bytes"], 8241);
}

#[test]
fn power_register_loader_rejects_any_missing_required_field() {
    let base = [
        "stage_key = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"",
        "gate = \"GATE-FCST-03\"",
        "milestone = \"M0\"",
        "n_req = \"342\"",
        "mde = \"0.02\"",
        "rho = \"0.05\"",
        "tail = \"upper\"",
        "projected_date = \"2028-11-30\"",
        "script_path = \"tools/oc/oc_suite.py\"",
        "script_digest = \"bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb\"",
    ];
    for drop_field in ["n_req", "mde", "rho", "tail", "projected_date"] {
        let mut lines = vec!["[[rows]]"];
        for l in &base {
            if !l.starts_with(drop_field) {
                lines.push(l);
            }
        }
        let err = parse_power_register_toml(&lines.join("\n")).unwrap_err();
        assert!(
            err.contains(drop_field),
            "expected error naming `{drop_field}`, got `{err}`"
        );
    }
}

#[test]
fn negative_controls_producer_slots_and_m0_lint_scope() {
    let root = repo_root();
    let mor_ids = parse_mor_case_ids(&fs::read_to_string(root.join("MOR_CASE.md")).unwrap());
    assert!(mor_ids.len() >= 900);
    assert!(mor_ids.contains("E001"));
    assert!(!mor_ids.contains("E000"));

    // All 4 valid FACT anchor forms pass!
    let valid_facts = "\
FACT. Short ton conversion verified (E001).\n\n\
FACT. Pin checked at crates/fquarry-wire/src/lib.rs:12@397a6ce.\n\n\
FACT. Build checked with `cargo test -p fquarry-verify`.\n\n\
FACT. Public USGS report https://www.usgs.gov/aggregates accessed 2026-11-28.\n";
    assert!(lint_fact_anchors(valid_facts, &mor_ids).is_empty());

    // Negative control: FACT without anchor fails!
    let no_anchor = "FACT. Crushed stone is heavy and has no anchor at all.\n";
    assert_eq!(
        lint_fact_anchors(no_anchor, &mor_ids)[0].category,
        "unanchored_fact"
    );

    // Negative control: FACT with nonexistent E### in MOR_CASE.md fails!
    let bad_e = "FACT. Claim cites missing row (E000).\n";
    assert_eq!(
        lint_fact_anchors(bad_e, &mor_ids)[0].category,
        "invalid_mor_case_anchor"
    );

    // Negative control: URL without access date (or impossible month 99) fails; named English date passes!
    let undated_url = "FACT. See https://example.gov/data without any access date.\n";
    assert_eq!(
        lint_fact_anchors(undated_url, &mor_ids)[0].category,
        "undated_url_anchor"
    );
    let bogus_iso = "FACT. See https://example.gov/data accessed 2026-99-99.\n";
    assert_eq!(
        lint_fact_anchors(bogus_iso, &mor_ids)[0].category,
        "undated_url_anchor"
    );
    let named_date = "FACT. See https://example.gov/data accessed November 28, 2026.\n";
    assert!(lint_fact_anchors(named_date, &mor_ids).is_empty());

    // Frozen fixture plan testing M0 lint scope, removed stage, producer slot, and script digest mismatch.
    let tmp = tempdir().unwrap();
    let script_rel = "tools/oc/mock_oc.py";
    fs::create_dir_all(tmp.path().join("tools/oc")).unwrap();
    fs::write(tmp.path().join(script_rel), b"print(1)\n").unwrap();
    let good_script_dig = blake3_wire_digest(b"print(1)\n");
    let core_roster = json!({"steps": [{"step": "units"}, {"step": "neg-units"}]});
    fs::write(tmp.path().join("core.json"), core_roster.to_string()).unwrap();
    let wall_registration = json!({
        "gate": "GATE-WALL-01",
        "expected_roster": {"steps": [{"step": "w01"}, {"step": "neg-w01"}]},
        "operating_characteristic": {"Deterministic": {"mutated_controls": "digest-of-the-controls"}},
    });
    let wall_stage = json!({"registration": wall_registration});
    fs::write(tmp.path().join("wall.json"), wall_stage.to_string()).unwrap();

    let fixture_plan = "\
### 45.3 Stage register\n\
| M0 | GATE-CORE-01 | core units | exit | WP-02 | BD-004 | date moves |\n\
| M0 | GATE-FCST-03 | DOT monitor | monitor | WP-09 | BD-020 | monitor only |\n\
| M0 | GATE-WALL-01 | W01-W16 wall | exit | WP-11 | BD-022 | date moves |\n\
| M1 | GATE-PLANT-02 | plant promo | exit | WP-14 | BD-033 | date moves |\n\
### 45.4 End\n";
    let rows = parse_section_45_3_rows(fixture_plan);
    assert_eq!(rows.len(), 4);

    let designs = vec![
        StageDesignEntry {
            stage_key: rows[0].stage_key.clone(),
            milestone: "M0".into(),
            gate: "GATE-CORE-01".into(),
            treatment: "exit".into(),
            wp: "WP-02".into(),
            bead: "BD-004".into(),
            fallback: "date moves".into(),
            design: StageDesignKind::Deterministic {
                expected_roster: "core.json".into(),
                mutated_controls: "neg-units".into(),
            },
        },
        StageDesignEntry {
            stage_key: rows[1].stage_key.clone(),
            milestone: "M0".into(),
            gate: "GATE-FCST-03".into(),
            treatment: "monitor".into(),
            wp: "WP-09".into(),
            bead: "BD-020".into(),
            fallback: "monitor only".into(),
            design: StageDesignKind::Statistical {
                sampling_unit: "month".into(),
                dependence: "icc=0.05".into(),
                hypotheses: "H0<=0.05".into(),
                tail: "upper".into(),
                threshold: "341.8".into(),
                allocated_error: "0.05".into(),
                p_pass_at_good: "0.95".into(),
                p_pass_at_bad: "0.05".into(),
                script_path: script_rel.into(),
                script_digest: good_script_dig.clone(),
            },
        },
        StageDesignEntry {
            stage_key: rows[2].stage_key.clone(),
            milestone: "M0".into(),
            gate: "GATE-WALL-01".into(),
            treatment: "exit".into(),
            wp: "WP-11".into(),
            bead: "BD-022".into(),
            fallback: "date moves".into(),
            design: StageDesignKind::ProducerRegistered {
                producer: "BD-022".into(),
                expected_roster: "wall.json".into(),
                mutated_controls: "digest-of-the-controls".into(),
            },
        },
        StageDesignEntry {
            stage_key: rows[3].stage_key.clone(),
            milestone: "M1".into(),
            gate: "GATE-PLANT-02".into(),
            treatment: "exit".into(),
            wp: "WP-14".into(),
            bead: "BD-033".into(),
            fallback: "date moves".into(),
            design: StageDesignKind::ProducerSlot {
                producer: "BD-033".into(),
                design_milestone: "M1".into(),
            },
        },
    ];
    let power = vec![PowerRegisterRow {
        stage_key: rows[1].stage_key.clone(),
        gate: "GATE-FCST-03".into(),
        milestone: "M0".into(),
        n_req: "342".into(),
        mde: "0.02".into(),
        rho: "0.05".into(),
        tail: "upper".into(),
        projected_date: "2028-11-30".into(),
        script_path: script_rel.into(),
        script_digest: good_script_dig,
    }];

    // The trust root holds BD-022's registration plus the fields of its measured runner -> PASS!
    let mut registered = wall_registration.clone();
    registered["runner_digest"] = json!("measured");
    let tr_with = [registered.clone()];
    assert!(lint_plan_stages(&rows, &designs, &power, tmp.path(), "M0", Some(&tr_with)).passed);

    // No registration in the trust root, or one with another roster -> FAIL naming GATE-WALL-01's stage key!
    registered["expected_roster"]["steps"] = json!([{"step": "w01"}]);
    let without: [&[Value]; 2] = [&[], &[registered]];
    for trust_root in without {
        let res_prod =
            lint_plan_stages(&rows, &designs, &power, tmp.path(), "M0", Some(trust_root));
        assert!(!res_prod.passed);
        assert_eq!(res_prod.exit_code, 8);
        assert_eq!(res_prod.issues.len(), 1);
        assert_eq!(res_prod.issues[0].category, "missing_producer_registration");
        assert_eq!(res_prod.issues[0].target, rows[2].stage_key.as_str());
    }

    // A row that two beads share names the stage of each, and the trust root needs both.
    let mut second = wall_registration.clone();
    second["expected_roster"]["steps"] = json!([{"step": "w02"}, {"step": "neg-w02"}]);
    second["operating_characteristic"]["Deterministic"]["mutated_controls"] = json!("other-digest");
    let second_stage = json!({"registration": second});
    fs::write(tmp.path().join("wall-2.json"), second_stage.to_string()).unwrap();
    let mut shared = designs.clone();
    shared[2].design = StageDesignKind::ProducerRegistered {
        producer: "BD-022".into(),
        expected_roster: "wall.json, wall-2.json".into(),
        mutated_controls: "digest-of-the-controls, other-digest".into(),
    };
    let both = [tr_with[0].clone(), second];
    let lint = |stages| lint_plan_stages(&rows, &shared, &power, tmp.path(), "M0", Some(stages));
    assert!(lint(&both).passed);
    for one in [&both[..1], &both[1..]] {
        let short = lint(one);
        assert_eq!(short.issues.len(), 1, "{:?}", short.issues);
        assert_eq!(short.issues[0].category, "missing_producer_registration");
        assert_eq!(short.issues[0].target, rows[2].stage_key.as_str());
    }

    // A roster that is absent, belongs to another gate or repeats itself, and controls it does not list -> FAIL!
    for (row, roster, controls, why) in [
        (0, "roster:core", "neg-units", "cannot read roster"),
        (0, "", "neg-units", "cannot read roster"),
        (0, "core.json, core.json", "neg-units", "adds no step"),
        (
            0,
            "core.json",
            "neg-units, neg-mass",
            "`neg-mass` is no step",
        ),
        (0, "core.json", "", "is no step"),
        (0, "wall.json", "digest-of-the-controls", "registers"),
        (2, "wall.json", "neg-w01", "not the digest"),
        (
            2,
            "wall.json, wall-2.json",
            "digest-of-the-controls",
            "not the digest",
        ),
        (
            2,
            "wall.json, wall-2.json",
            "other-digest, digest-of-the-controls",
            "not the digest",
        ),
    ] {
        let mut bad_roster = designs.clone();
        match &mut bad_roster[row].design {
            StageDesignKind::Deterministic {
                expected_roster,
                mutated_controls,
            }
            | StageDesignKind::ProducerRegistered {
                expected_roster,
                mutated_controls,
                ..
            } => {
                *expected_roster = roster.into();
                *mutated_controls = controls.into();
            }
            other => panic!("no roster in {other:?}"),
        }
        let result = lint_plan_stages(&rows, &bad_roster, &power, tmp.path(), "M0", None);
        assert_eq!(
            result.issues.len(),
            1,
            "{roster} / {controls}: {:?}",
            result.issues
        );
        assert_eq!(result.issues[0].category, "invalid_roster");
        assert_eq!(result.issues[0].target, rows[row].stage_key.as_str());
        assert!(
            result.issues[0].detail.contains(why),
            "{}",
            result.issues[0].detail
        );
    }

    // Removed stage design -> FAIL naming uncovered key!
    let res_uncov = lint_plan_stages(
        &rows,
        &designs[1..],
        &power,
        tmp.path(),
        "M0",
        Some(&tr_with),
    );
    assert!(!res_uncov.passed);
    assert_eq!(res_uncov.issues[0].category, "uncovered_stage_key");
    assert_eq!(res_uncov.issues[0].target, rows[0].stage_key.as_str());

    // Later stage without producer -> FAIL!
    let mut bad_later_prod = designs.clone();
    bad_later_prod[3].design = StageDesignKind::ProducerSlot {
        producer: String::new(),
        design_milestone: "M1".into(),
    };
    let res_lp = lint_plan_stages(
        &rows,
        &bad_later_prod,
        &power,
        tmp.path(),
        "M0",
        Some(&tr_with),
    );
    assert!(!res_lp.passed);
    assert_eq!(res_lp.issues[0].category, "missing_later_producer");

    // Later stage without design_milestone -> FAIL!
    let mut bad_later_ms = designs.clone();
    bad_later_ms[3].design = StageDesignKind::ProducerSlot {
        producer: "BD-033".into(),
        design_milestone: String::new(),
    };
    let res_lm = lint_plan_stages(
        &rows,
        &bad_later_ms,
        &power,
        tmp.path(),
        "M0",
        Some(&tr_with),
    );
    assert!(!res_lm.passed);
    assert_eq!(res_lm.issues[0].category, "missing_design_milestone");

    // Script digest mismatch -> FAIL!
    let mut bad_dig = designs.clone();
    if let StageDesignKind::Statistical {
        ref mut script_digest,
        ..
    } = bad_dig[1].design
    {
        *script_digest = WireDigest::parse_hex(&"00".repeat(32)).unwrap();
    }
    let res_sd = lint_plan_stages(&rows, &bad_dig, &power, tmp.path(), "M0", Some(&tr_with));
    assert!(!res_sd.passed);
    assert_eq!(res_sd.issues[0].category, "script_digest_mismatch");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(32))]

    // Property (a): the lint passes iff every M0 stage key has exactly one design (deterministic, statistical, or the
    // producer's registration) and every later one its producer slot. Otherwise it names each other key, and only those.
    #[test]
    fn prop_stage_coverage_passes_iff_all_covered(
        now in prop::collection::vec(prop_oneof![9 => 0u8..3, 1 => 3u8..6], 1..=8),
        later in prop::collection::vec(prop_oneof![9 => 0u8..1, 1 => 1u8..4], 1..=6),
    ) {
        let root = repo_root();
        let script = "tools/oc/oc_suite.py";
        let script_digest = blake3_wire_digest(&fs::read(root.join(script)).unwrap());
        let wall = "crates/fquarry-verify/fixtures/known_answers/gate-wall-01/stage.json";
        let wall_stage: Value = serde_json::from_slice(&fs::read(root.join(wall)).unwrap()).unwrap();
        let registered = &wall_stage["registration"];
        let wall_controls = &registered["operating_characteristic"]["Deterministic"]["mutated_controls"];

        let (mut rows, mut designs, mut power) = (Vec::new(), Vec::new(), Vec::new());
        let mut uncovered = BTreeSet::new();
        let states = now.iter().map(|state| ("M0", *state)).chain(later.iter().map(|state| ("M1", *state)));
        for (at, (milestone, state)) in states.enumerate() {
            let (gate, bead) = ("GATE-WALL-01", format!("BD-{at:03}"));
            let key = compute_stage_key(milestone, gate, "scope", "exit", &bead);
            let slot = |producer: &str| StageDesignKind::ProducerSlot {
                producer: producer.into(),
                design_milestone: "M1".into(),
            };
            let deterministic = StageDesignKind::Deterministic {
                expected_roster: "crates/fquarry-verify/tests/fixtures/bd014_roster.json".into(),
                mutated_controls: "neg-undated-url".into(),
            };
            let (kinds, covered) = match (milestone, state) {
                ("M0", 0) => (vec![deterministic], true),
                ("M0", 1) => (vec![StageDesignKind::Statistical {
                    sampling_unit: "month".into(),
                    dependence: "icc=0.05".into(),
                    hypotheses: "H0<=0.05".into(),
                    tail: "upper".into(),
                    threshold: "341.8".into(),
                    allocated_error: "0.05".into(),
                    p_pass_at_good: "0.95".into(),
                    p_pass_at_bad: "0.05".into(),
                    script_path: script.into(),
                    script_digest: script_digest.clone(),
                }], true),
                ("M0", 2) => (vec![StageDesignKind::ProducerRegistered {
                    producer: bead.clone(),
                    expected_roster: wall.into(),
                    mutated_controls: wall_controls.as_str().unwrap().into(),
                }], true),
                ("M0", 3) => (vec![slot(&bead)], false),
                ("M0", 4) => (vec![deterministic.clone(), deterministic], false),
                ("M1", 0) => (vec![slot(&bead)], true),
                ("M1", 1) => (vec![slot("")], false),
                ("M1", 2) => (vec![slot(&bead), slot(&bead)], false),
                _ => (vec![], false),
            };
            if !covered {
                uncovered.insert(key.as_str().to_owned());
            }
            if (milestone, state) == ("M0", 1) {
                power.push(PowerRegisterRow {
                    stage_key: key.clone(),
                    gate: gate.into(),
                    milestone: milestone.into(),
                    n_req: "342".into(),
                    mde: "0.02".into(),
                    rho: "0.05".into(),
                    tail: "upper".into(),
                    projected_date: "2028-11-30".into(),
                    script_path: script.into(),
                    script_digest: script_digest.clone(),
                });
            }
            designs.extend(kinds.into_iter().map(|design| StageDesignEntry {
                stage_key: key.clone(),
                milestone: milestone.into(),
                gate: gate.into(),
                treatment: "exit".into(),
                wp: "WP-01".into(),
                bead: bead.clone(),
                fallback: "date moves".into(),
                design,
            }));
            rows.push(Section45StageRow {
                stage_key: key,
                milestone: milestone.into(),
                gate: gate.into(),
                scope: "scope".into(),
                treatment: "exit".into(),
                wp: "WP-01".into(),
                bead,
                fallback: "date moves".into(),
            });
        }

        let trust_root = std::slice::from_ref(registered);
        let summary = lint_plan_stages(&rows, &designs, &power, &root, "M0", Some(trust_root));
        prop_assert_eq!(summary.passed, uncovered.is_empty());
        let named: BTreeSet<String> = summary.issues.iter().map(|issue| issue.target.clone()).collect();
        prop_assert_eq!(named, uncovered);
    }

    // Property (b): FACT paragraph passes iff it contains at least one valid anchor of the 4 forms.
    #[test]
    fn prop_fact_paragraph_passes_iff_anchored(anchor_kind in 0u8..5, body in "[a-z ]{5,40}") {
        let mut mor_ids = BTreeSet::new();
        mor_ids.insert("E123".to_owned());
        let para = match anchor_kind {
            0 => format!("FACT. {body} (E123)."),
            1 => format!("FACT. {body} at src/lib.rs:42@deadbee."),
            2 => format!("FACT. {body} via `cargo test -p fquarry-verify`."),
            3 => format!("FACT. {body} https://example.gov/doc accessed 2026-11-28."),
            _ => format!("FACT. {body} without any citation."),
        };
        let issues = lint_fact_anchors(&para, &mor_ids);
        if anchor_kind < 4 {
            prop_assert!(issues.is_empty(), "expected pass for anchor_kind={anchor_kind}: {issues:?}");
        } else {
            prop_assert!(!issues.is_empty());
        }
    }

    // Property (c): the script's bound for n is the chance p at which n tries without a failure still have a chance of
    // 5 %, that is (1 - p)^n = 0.05, and it falls with every further try.
    #[test]
    fn prop_zero_failure_bound_strictly_decreasing(n in 1i32..1000) {
        let bound = |n: i32| oc_suite("--zero-failure", n)["bound"].as_f64().expect("a bound");
        let (p, next) = (bound(n), bound(n + 1));
        prop_assert!(((1.0 - p).powi(n) / 0.05 - 1.0).abs() < 1e-9, "n = {n}: {p}");
        prop_assert!(next < p, "n = {n}: {p}, then {next}");
    }

    // Property (d): the script's exact sum of 1/(20 j (j + 1)) over j = 1..k is k/(20 (k + 1)).
    #[test]
    fn prop_alpha_telescoping_sum_exact_rational(k in 1i32..=1000) {
        let sum = oc_suite("--alpha-sum", k);
        let part = |name: &str| sum[name].as_i64().expect("a whole number");
        prop_assert_eq!(part("sum_num") * 20 * i64::from(k + 1), part("sum_den") * i64::from(k));
    }
}
