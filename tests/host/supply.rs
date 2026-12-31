// This fixture is compiled only by cargo test in the isolated supply worktree.
#[test]
#[ignore = "requires a local SCARLET_MODULE path"]
fn scarlet_m3_supply_pressure() {
    use super::super::snapshot_view::capture_standard_snapshot;
    use crate::map::waypoints::Waypoint;
    use crate::sim::ext_state::{PendingOrder, order_types::OrderCommand};
    use crate::sim::world::{FrameEffects, intern_rule_type_ids};
    let bytes = std::fs::read(std::env::var_os("SCARLET_MODULE").expect("path")).unwrap();
    let drive = "Locomotor={4A582741-9839-11d1-B709-00A024DDAFD1}\nMovementZone=Normal\n";
    let rules = crate::rules::ruleset::RuleSet::from_ini(&clear_ground_ini(&format!(
        "[Countries]\n0=Russians\n1=Americans\n[VehicleTypes]\n0=HTNK\n1=HARV\n\
         [InfantryTypes]\n0=E2\n[BuildingTypes]\n0=NACNST\n1=NAPOWR\n2=NAHAND\n3=NAREFN\n4=NALASR\n\
         [HTNK]\nStrength=400\nSpeed=5\n{drive}\
         [HARV]\nStrength=500\nSpeed=4\nHarvester=yes\n{drive}\
         [E2]\nStrength=125\nSpeed=4\nCost=100\nTechLevel=1\nOwner=Russians,Americans\n\
         [NACNST]\nStrength=1000\nConstructionYard=yes\nFactory=BuildingType\nFoundation=1x1\n\
         [NAPOWR]\nStrength=600\nPower=200\nFoundation=1x1\n\
         [NAHAND]\nStrength=500\nFactory=InfantryType\nFoundation=1x1\n\
         [NAREFN]\nStrength=750\nFoundation=1x1\n\
         [NALASR]\nStrength=400\nFoundation=1x1\n"
    )))
    .unwrap();
    let sample = |case: u32, commit: u32| {
        let mut sim = crate::sim::arena_fixture::rival_arena(&rules, 13);
        intern_rule_type_ids(sim.interner_mut_for_test(), &rules);
        sim.session_mut_for_test()
            .install_waypoints(&std::collections::HashMap::from([
                (
                    0,
                    Waypoint {
                        index: 0,
                        rx: 4,
                        ry: 4,
                    },
                ),
                (
                    1,
                    Waypoint {
                        index: 1,
                        rx: 26,
                        ry: 26,
                    },
                ),
            ]));
        let own = sim.houses().order()[0];
        let enemy = sim.houses().order()[1];
        sim.houses_mut_for_test()
            .get_mut(&own)
            .unwrap()
            .economy_mut_for_test()
            .set_credits_for_test(if case == 4 { 5000 } else { 600 });
        if case == 1 {
            sim.houses_mut_for_test()
                .get_mut(&enemy)
                .unwrap()
                .economy_mut_for_test()
                .set_credits_for_test(8901);
        }
        let mut controlled = Vec::new();
        let buildings = ["NACNST", "NAPOWR", "NAHAND", "NAHAND", "NAREFN", "HARV"];
        for (i, kind) in buildings.into_iter().enumerate() {
            controlled.push(
                sim.spawn_object(kind, "Russians", 4 + i as u16, 4, 0, &rules)
                    .unwrap(),
            );
        }
        let yard = controlled[0];
        for i in 0..90 {
            controlled.push(
                sim.spawn_object("E2", "Russians", 5 + i % 10, 7 + i / 10, 0, &rules)
                    .unwrap(),
            );
        }
        let mut rivals = Vec::new();
        for i in 0..64 {
            let kind = match i {
                0 | 1 => "HTNK",
                2 | 10 => "HARV",
                3 => "NAREFN",
                4..=9 => "E2",
                _ => "NALASR",
            };
            rivals.push(
                sim.spawn_object(kind, "Americans", 21 + i % 8, 15 + i / 8, 0, &rules)
                    .unwrap(),
            );
        }
        if case == 1 {
            for x in 2..10 {
                sim.spawn_object("HTNK", "Americans", x, 26, 0, &rules)
                    .unwrap();
            }
        }
        sim.resolve_type_handles(&rules);
        assert!(
            sim.ext_modules_mut()
                .claims_mut_for_test()
                .seat_bot_with_policy_for_test(0, 0, BotSeatPolicy::StandardPlayer)
        );
        let source = ModuleSource::Bot(0);
        sim.install_ext_module(&rules, source, &bytes).unwrap();
        let mut peak = 0;
        let mut sales = Vec::new();
        let mut trace: Vec<(Vec<u8>, Vec<PendingOrder>, Vec<String>)> = Vec::new();
        let mut active = false;
        // Normal callback order. The synthetic host records commands without
        // executing them, so a repeated sell would be independently detectable.
        for tick in (0..=192).step_by(2) {
            let mut fog = FogState::new(32, 32);
            fog.mark_visible_for_owner(own, 4, 4);
            let mut shown = Vec::new();
            for i in 0..64 {
                if (i == 1 && (case == 2 && tick == commit || case == 3 && tick >= commit))
                    || (matches!(i, 2 | 10) && case == 5)
                {
                    continue;
                }
                fog.mark_visible_for_owner(own, 21 + i % 8, 15 + i / 8);
                shown.push(rivals[i as usize]);
            }
            *sim.fog_mut_for_test() = fog;
            sim.session_mut_for_test().set_binary_frame_for_test(tick);
            let view = capture_standard_snapshot(&sim, &rules, 0)
                .unwrap()
                .unwrap()
                .encode()
                .to_vec();
            sim.run_ext_module_phase_impl(&rules, None, &mut FrameEffects::default());
            assert_eq!(
                sim.ext_modules().status()[0].1,
                None,
                "supply case {case} tick {tick}"
            );
            peak = peak.max(sim.ext_modules().last_frame_ops()[0]);
            let orders = sim.with_module_host(&rules, source, |host| std::mem::take(host.orders));
            for o in &orders {
                assert_eq!(o.house, 0);
                assert!(o.units.iter().all(|id| controlled.contains(id)));
                match o.command {
                    OrderCommand::SellBuilding => {
                        assert_eq!(o.units.as_slice(), &[yard]);
                        sales.push(tick);
                    }
                    OrderCommand::Attack(id) => assert!(shown.contains(&id)),
                    _ => {}
                }
            }
            let log = sim.ext_modules_mut().take_log();
            active |= log.iter().any(|v| v.contains("SK armored_wave "));
            trace.push((view, orders, log));
        }
        eprintln!(
            "M3 supply {case} samples {} peak {peak} sales {sales:?} pressure {active}",
            trace.len()
        );
        assert_eq!(active, case != 5);
        assert!(peak > 0 && peak <= 500000);
        if case <= 2 {
            assert_eq!(
                sales.len(),
                1,
                "supply case {case}, events {:?}",
                trace.iter().flat_map(|x| &x.2).collect::<Vec<_>>()
            );
        } else {
            assert!(sales.is_empty());
        }
        (sales, trace)
    };
    let (sales, control) = sample(0, 0);
    let issued = sales[0];
    assert!(issued >= 48);
    let (_, private) = sample(1, issued);
    for (i, (a, b)) in control.iter().zip(private.iter()).enumerate() {
        assert!(a.0 == b.0, "private observation leak at {i}");
        assert_eq!(a.1, b.1, "private order leak at {i}");
        assert_eq!(a.2, b.2, "private event leak at {i}");
    }
    let (again, _) = sample(2, issued);
    assert!(
        again[0] >= issued + 48,
        "interrupted observation was not reset"
    );
    for case in 3..=5 {
        sample(case, issued);
    }
}
