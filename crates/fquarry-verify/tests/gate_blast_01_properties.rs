#![forbid(unsafe_code)]
//! Property tests for every `GATE-BLAST-01` M0 invariant (`BD-021.04`, fq-t1u AC #7):
//! (a) INV-BLAST-1: random extraction events (1..=4 source domains, 0..=10^6 dry quanta per role,
//!     0..=10^5 water quanta) balance per component and water, and any 1-quantum perturbation refuses
//!     FQUARRY-REF-117 (exit 3) without mutating the ledger;
//! (b) Rolling-window maximum is monotone in each charge and invariant under reordering of charges
//!     (including charges with identical timestamps);
//! (c) Widening timing uncertainty never lowers the certified rolling-window maximum;
//! (d) Exact unit rescaling (ft <-> m, lb <-> kg) leaves every disposition unchanged;
//! (e) Replaying any accepted extraction event under its `effect_key` yields zero additional debit.

use std::collections::BTreeMap;

use fquarry_verify::known_answers::blast::{
    BlastRatio, ChargeMassQty, ChargeMassUnit, CustodyMass, DistanceQty, DistanceUnit,
    DomainStockState, ExtractionDestination, ExtractionEventInput, ExtractionLedger,
    ExtractionMaterialRole, ExtractionParcelCredit, ExtractionSourceDebit, FQUARRY_REF_117,
    FQUARRY_REF_117_EXIT, FlyrockGeometryInput, StrippingPhaseTag, TimedCharge,
    TimingUncertaintySpec, WaterMovementCredit, WaterQuanta, compute_upper_window_max,
    evaluate_flyrock, evaluate_rolling_charge_window, evaluate_scaled_distance_limit,
};
use fquarry_wire::noclaim::NoClaimFlags;
use proptest::prelude::*;

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// (a) & (e): INV-BLAST-1 conservation across 1..=4 domains, 1-quantum perturbation refusal,
    /// and exact `effect_key` replay yielding zero additional debit.
    #[test]
    fn prop_inv_blast_1_conservation_one_quantum_refusal_and_idempotent_retry(
        n_domains in 1usize..=4,
        dry_host in prop::collection::vec(0u128..=1_000_000, 4),
        dry_clay in prop::collection::vec(0u128..=1_000_000, 4),
        water_src in prop::collection::vec(0u128..=100_000, 4),
        rom_pct in 0u128..=100,
        sump_pct in 0u128..=100,
        perturb_water in any::<bool>(),
    ) {
        let q = "fquarry.mass-quantum.v1/1e-3-dry-st".to_string();
        let mut init_domains = Vec::with_capacity(n_domains);
        let mut debits = Vec::with_capacity(n_domains);
        let mut total_host = 0u128;
        let mut total_clay = 0u128;
        let mut total_water = 0u128;

        for i in 0..n_domains {
            let h = dry_host[i];
            let c = dry_clay[i];
            let w = water_src[i];
            total_host += h;
            total_clay += c;
            total_water += w;
            let did = format!("dom-{i}");
            let rev = format!("rev-{i}-0");
            init_domains.push(DomainStockState {
                domain_id: did.clone(),
                current_revision: rev.clone(),
                remaining_dry: BTreeMap::from([
                    ("host_rock".to_string(), h + 1_000_000),
                    ("clay".to_string(), c + 1_000_000),
                ]),
                remaining_water: w + 100_000,
            });
            debits.push(ExtractionSourceDebit {
                domain_id: did,
                expected_revision: rev,
                exact_debit: CustodyMass {
                    quantum: q.clone(),
                    dry_by_component: vec![
                        ("host_rock".to_string(), h),
                        ("clay".to_string(), c),
                    ],
                    water: w,
                },
                material_role: if i % 2 == 0 {
                    ExtractionMaterialRole::HostRock
                } else {
                    ExtractionMaterialRole::ClayDilution
                },
            });
        }

        let rom_h = (total_host * rom_pct) / 100;
        let ovs_h = (total_host - rom_h) / 2;
        let spl_h = total_host - rom_h - ovs_h;
        let rom_c = (total_clay * rom_pct) / 100;
        let spl_c = total_clay - rom_c;

        let sump_w = (total_water * sump_pct) / 100;
        let parcel_w = total_water - sump_w;
        let rom_w = parcel_w / 2;
        let ovs_w = parcel_w - rom_w;

        let ev = ExtractionEventInput {
            event_id: "ev-prop".to_string(),
            effect_key: "eff-prop".to_string(),
            expected_site_head: "head-init".to_string(),
            quantum: q.clone(),
            stripping_phase_tag: StrippingPhaseTag::ProductionStripping,
            source_debits: debits,
            parcel_credits: vec![
                ExtractionParcelCredit {
                    parcel_id: "p-rom".to_string(),
                    destination: ExtractionDestination::Rom,
                    exact_credit: CustodyMass {
                        quantum: q.clone(),
                        dry_by_component: vec![
                            ("host_rock".to_string(), rom_h),
                            ("clay".to_string(), rom_c),
                        ],
                        water: rom_w,
                    },
                },
                ExtractionParcelCredit {
                    parcel_id: "p-ovs".to_string(),
                    destination: ExtractionDestination::Oversize,
                    exact_credit: CustodyMass {
                        quantum: q.clone(),
                        dry_by_component: vec![("host_rock".to_string(), ovs_h)],
                        water: ovs_w,
                    },
                },
                ExtractionParcelCredit {
                    parcel_id: "p-spl".to_string(),
                    destination: ExtractionDestination::WasteSpoil,
                    exact_credit: CustodyMass {
                        quantum: q.clone(),
                        dry_by_component: vec![
                            ("host_rock".to_string(), spl_h),
                            ("clay".to_string(), spl_c),
                        ],
                        water: 0,
                    },
                },
            ],
            water_movements: vec![WaterMovementCredit {
                movement: "wm-prop".to_string(),
                sink_or_node: "node:sump".to_string(),
                exact_water: WaterQuanta {
                    quantum: q,
                    water: sump_w,
                },
            }],
            no_claim: NoClaimFlags::FALSE,
        };

        // Any 1-quantum perturbation (dry or water) refuses FQUARRY-REF-117 exit 3 without writes.
        let mut perturbed = ev.clone();
        if perturb_water {
            perturbed.water_movements[0].exact_water.water += 1;
        } else {
            perturbed.parcel_credits[0].exact_credit.dry_by_component[0].1 += 1;
        }
        let mut l_bad = ExtractionLedger::new("head-init", init_domains.clone());
        let snapshot_before = l_bad.clone();
        let err = l_bad.commit(&perturbed).unwrap_err();
        prop_assert_eq!(err.code, FQUARRY_REF_117);
        prop_assert_eq!(err.exit_code, FQUARRY_REF_117_EXIT);
        prop_assert_eq!(l_bad, snapshot_before);

        // Balanced event commits cleanly and exact retry adds zero debits.
        let mut ledger = ExtractionLedger::new("head-init", init_domains);
        let r1 = ledger.commit(&ev).unwrap();
        prop_assert_eq!(r1.total_dry_debited, total_host + total_clay);
        prop_assert_eq!(r1.total_dry_credited, total_host + total_clay);
        prop_assert_eq!(r1.total_water_debited, total_water);
        prop_assert_eq!(r1.total_water_credited, total_water);
        prop_assert!(!r1.replayed);

        let after_first = ledger.clone();
        let r2 = ledger.commit(&ev).unwrap();
        prop_assert!(r2.replayed);
        prop_assert_eq!(r2.debits_applied, 0);
        prop_assert_eq!(ledger, after_first);
    }

    /// (b) & (c): Rolling 8 ms window maximum is monotone in each charge, invariant under
    /// reordering (including identical timestamps), and non-decreasing when uncertainty widens.
    #[test]
    fn prop_rolling_window_monotone_permutation_invariant_and_uncertainty_monotone(
        t_vals in prop::collection::vec(0i64..=24, 1..=6),
        w_vals in prop::collection::vec(1i64..=500, 1..=6),
        bump_idx in 0usize..6,
        bump_w in 0i64..=200,
        u1_half_tenths in 0i64..=30,
        u_extra_tenths in 0i64..=30,
    ) {
        let len = t_vals.len().min(w_vals.len());
        let win8 = BlastRatio::from_int(8);
        let u1 = BlastRatio::new(i128::from(u1_half_tenths), 10).unwrap();
        let u2 = u1
            .checked_add(BlastRatio::new(i128::from(u_extra_tenths), 10).unwrap())
            .unwrap();

        let mut iv1 = Vec::with_capacity(len);
        let mut iv2 = Vec::with_capacity(len);
        for i in 0..len {
            let t = BlastRatio::from_int(i128::from(t_vals[i]));
            let w = BlastRatio::from_int(i128::from(w_vals[i]));
            iv1.push((t.checked_sub(u1).unwrap(), t.checked_add(u1).unwrap(), w));
            iv2.push((t.checked_sub(u2).unwrap(), t.checked_add(u2).unwrap(), w));
        }

        let (m1, _) = compute_upper_window_max(&iv1, win8).unwrap();
        let (m2, _) = compute_upper_window_max(&iv2, win8).unwrap();
        // (c) Widening uncertainty never lowers the certified window max.
        prop_assert!(m2 >= m1);

        // (b) Reversing order (incl. identical timestamps) preserves exact max.
        let mut rev = iv1.clone();
        rev.reverse();
        let (m_rev, _) = compute_upper_window_max(&rev, win8).unwrap();
        prop_assert_eq!(m_rev, m1);

        // (b) Monotone in any single charge weight.
        let mut bumped = iv1;
        let idx = bump_idx % len;
        bumped[idx].2 = bumped[idx]
            .2
            .checked_add(BlastRatio::from_int(i128::from(bump_w)))
            .unwrap();
        let (m_bump, _) = compute_upper_window_max(&bumped, win8).unwrap();
        prop_assert!(m_bump >= m1);
    }

    /// (d): Exact NIST unit rescaling (ft <-> m, lb <-> kg) leaves scaled-distance, rolling-window,
    /// and flyrock dispositions completely unchanged.
    #[test]
    fn prop_exact_unit_rescaling_preserves_all_dispositions(
        dist_ft in 50i64..=10_000,
        charge_tenths_lb in 1i64..=150_000,
        t2_ms in 0i64..=20,
        unc_tenths_ms in 0i64..=20,
        throw_rec_ft in 0i64..=6_000,
        permit_ft in 100i64..=5_000,
        throw_perm_ft in 0i64..=5_500,
        ctrl_ft in 100i64..=4_000,
        throw_ctrl_ft in 0i64..=4_500,
    ) {
        let d_ft = DistanceQty::feet(BlastRatio::from_int(i128::from(dist_ft)));
        let d_m = d_ft.convert_to(DistanceUnit::Meter).unwrap();
        let w_lb = ChargeMassQty::pounds(BlastRatio::new(i128::from(charge_tenths_lb), 10).unwrap());
        let w_kg = w_lb.convert_to(ChargeMassUnit::Kilogram).unwrap();

        let sd_imp = evaluate_scaled_distance_limit(d_ft, w_lb);
        let sd_met = evaluate_scaled_distance_limit(d_m, w_kg);
        prop_assert_eq!(sd_imp.is_ok(), sd_met.is_ok());
        if let (Err(e1), Err(e2)) = (&sd_imp, &sd_met) {
            prop_assert_eq!(&e1.code, &e2.code);
            prop_assert_eq!(e1.exit_code, e2.exit_code);
        }

        // Rolling 8 ms window check in lb vs kg.
        let win8 = BlastRatio::from_int(8);
        let unc = TimingUncertaintySpec {
            half_width_ms: BlastRatio::new(i128::from(unc_tenths_ms), 10).unwrap(),
        };
        let lim_lb = ChargeMassQty::pounds(BlastRatio::from_int(500));
        let lim_kg = lim_lb.convert_to(ChargeMassUnit::Kilogram).unwrap();
        let c_lb = vec![
            TimedCharge {
                hole_id: "A".into(),
                nominal_time_ms: BlastRatio::zero(),
                charge: w_lb,
            },
            TimedCharge {
                hole_id: "B".into(),
                nominal_time_ms: BlastRatio::from_int(i128::from(t2_ms)),
                charge: w_lb,
            },
        ];
        let c_kg = vec![
            TimedCharge {
                hole_id: "A".into(),
                nominal_time_ms: BlastRatio::zero(),
                charge: w_kg,
            },
            TimedCharge {
                hole_id: "B".into(),
                nominal_time_ms: BlastRatio::from_int(i128::from(t2_ms)),
                charge: w_kg,
            },
        ];
        let rw_imp = evaluate_rolling_charge_window(Some(&c_lb), Some(&unc), win8, lim_lb);
        let rw_met = evaluate_rolling_charge_window(Some(&c_kg), Some(&unc), win8, lim_kg);
        prop_assert_eq!(rw_imp.is_ok(), rw_met.is_ok());

        // Flyrock three-geometry check in ft vs m.
        let fly_ft = FlyrockGeometryInput {
            footprint: "fp-prop".into(),
            receptor_distance: d_ft,
            throw_to_receptor: DistanceQty::feet(BlastRatio::from_int(i128::from(throw_rec_ft))),
            permit_distance: DistanceQty::feet(BlastRatio::from_int(i128::from(permit_ft))),
            throw_to_permit: DistanceQty::feet(BlastRatio::from_int(i128::from(throw_perm_ft))),
            controlled_distance: DistanceQty::feet(BlastRatio::from_int(i128::from(ctrl_ft))),
            throw_to_controlled: DistanceQty::feet(BlastRatio::from_int(i128::from(throw_ctrl_ft))),
        };
        let fly_m = FlyrockGeometryInput {
            footprint: "fp-prop".into(),
            receptor_distance: fly_ft.receptor_distance.convert_to(DistanceUnit::Meter).unwrap(),
            throw_to_receptor: fly_ft.throw_to_receptor.convert_to(DistanceUnit::Meter).unwrap(),
            permit_distance: fly_ft.permit_distance.convert_to(DistanceUnit::Meter).unwrap(),
            throw_to_permit: fly_ft.throw_to_permit.convert_to(DistanceUnit::Meter).unwrap(),
            controlled_distance: fly_ft.controlled_distance.convert_to(DistanceUnit::Meter).unwrap(),
            throw_to_controlled: fly_ft.throw_to_controlled.convert_to(DistanceUnit::Meter).unwrap(),
        };
        prop_assert_eq!(evaluate_flyrock(&fly_ft).is_ok(), evaluate_flyrock(&fly_m).is_ok());
    }
}
