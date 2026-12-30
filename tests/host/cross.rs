// Synthetic guest tests only. These functions are never linked into sim-bench.
#[test]
#[ignore = "requires an explicit local SCARLET_MODULE path"]
fn scarlet_m3_cross_observations() {
    use super::super::snapshot_view::capture_standard_snapshot;
    use crate::map::waypoints::Waypoint;
    use crate::sim::cloak_disguise::CloakRuntime;
    use crate::sim::ext_state::{PendingOrder, order_types::OrderCommand};
    use crate::sim::world::{FrameEffects, intern_rule_type_ids};

    let bytes = std::fs::read(std::env::var_os("SCARLET_MODULE").expect("path")).unwrap();
    let rules=crate::rules::ruleset::RuleSet::from_ini(&clear_ground_ini(
        "[Countries]\n0=Russians\n1=Americans\n\
         [VehicleTypes]\n0=MTNK\n1=HTNK\n2=LTNK\n\
         [InfantryTypes]\n0=ADOG\n1=E1\n2=DOG\n3=E2\n4=BRUTE\n5=INIT\n\
         [BuildingTypes]\n0=GACNST\n1=NACNST\n2=YACNST\n3=NAWEAP\n4=NAPOWR\n5=NALASR\n6=CARUS08\n\
         [MTNK]\nStrength=300\nSpeed=5\nLocomotor={4A582741-9839-11d1-B709-00A024DDAFD1}\nMovementZone=Normal\n\
         [HTNK]\nStrength=400\nSpeed=5\nLocomotor={4A582741-9839-11d1-B709-00A024DDAFD1}\nMovementZone=Normal\n\
         [LTNK]\nStrength=300\nSpeed=5\nLocomotor={4A582741-9839-11d1-B709-00A024DDAFD1}\nMovementZone=Normal\n\
         [ADOG]\nStrength=60\nSpeed=7\n[DOG]\nStrength=60\nSpeed=7\n[BRUTE]\nStrength=200\nSpeed=6\n\
         [E1]\nStrength=125\nSpeed=4\n[E2]\nStrength=125\nSpeed=4\n[INIT]\nStrength=100\nSpeed=4\n\
         [GACNST]\nStrength=1000\nConstructionYard=yes\nFactory=BuildingType\nFoundation=1x1\n\
         [NACNST]\nStrength=1000\nConstructionYard=yes\nFactory=BuildingType\nFoundation=1x1\n\
         [YACNST]\nStrength=1000\nConstructionYard=yes\nFactory=BuildingType\nFoundation=1x1\n\
         [NAPOWR]\nStrength=600\nPower=200\nFoundation=1x1\n\
         [NALASR]\nStrength=400\nFoundation=1x1\n\
         [CARUS08]\nStrength=800\nCanBeOccupied=yes\nFoundation=1x1\n\
         [NAWEAP]\nStrength=800\nFactory=UnitType\nFoundation=1x1\n"
    )).unwrap();
    let types = [
        ("GACNST", "ADOG", "E1", "MTNK"),
        ("NACNST", "DOG", "E2", "HTNK"),
        ("YACNST", "BRUTE", "INIT", "LTNK"),
    ];
    for (a, &(yard, scout, rifle, tank)) in types.iter().enumerate() {
        for (b, &(_, _, foreign, _)) in types.iter().enumerate() {
            let sample = |variant: u32| {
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
                                rx: 24,
                                ry: 24,
                            },
                        ),
                    ]));
                sim.spawn_object(yard, "Russians", 4, 4, 0, &rules).unwrap();
                sim.spawn_object(scout, "Russians", 6, 4, 0, &rules)
                    .unwrap();
                for x in 14..20 {
                    // Two tanks remain below the independent armor launch
                    // threshold until the infantry contact actually arrives.
                    if x >= 18 {
                        sim.spawn_object(tank, "Russians", x, 16, 0, &rules)
                            .unwrap();
                    }
                    sim.spawn_object(rifle, "Russians", x, 17, 0, &rules)
                        .unwrap();
                    sim.spawn_object(rifle, "Russians", x, 18, 0, &rules)
                        .unwrap();
                }
                let left = sim
                    .spawn_object(foreign, "Americans", 21, 17, 0, &rules)
                    .unwrap();
                let right = sim
                    .spawn_object(foreign, "Americans", 22, 18, 0, &rules)
                    .unwrap();
                let sentry = sim
                    .spawn_object("NALASR", "Americans", 23, 19, 0, &rules)
                    .unwrap();
                // Spawn any private perturbations after all observable actors.
                sim.spawn_object(
                    "HTNK",
                    "Americans",
                    if variant == 1 { 7 } else { 9 },
                    25,
                    0,
                    &rules,
                )
                .unwrap();
                if variant == 2 {
                    for x in 5..13 {
                        sim.spawn_object("HTNK", "Americans", x, 24, 0, &rules)
                            .unwrap();
                    }
                }
                if variant == 3 {
                    let enemy = sim.houses().order()[1];
                    sim.houses_mut_for_test()
                        .get_mut(&enemy)
                        .unwrap()
                        .economy_mut_for_test()
                        .set_credits_for_test(9917);
                }
                if variant == 4 {
                    sim.spawn_object("NAWEAP", "Americans", 6, 27, 0, &rules)
                        .unwrap();
                    sim.spawn_object("NAPOWR", "Americans", 10, 28, 0, &rules)
                        .unwrap();
                }
                if variant == 5 {
                    let id = sim
                        .spawn_object(foreign, "Americans", 20, 20, 0, &rules)
                        .unwrap();
                    let mut cloak = CloakRuntime::new(0);
                    cloak.set_state_for_test(2);
                    sim.entity_mut_for_test(id)
                        .unwrap()
                        .install_cloak(Some(Box::new(cloak)));
                }
                let disguise = if variant >= 6 {
                    let actual = if variant == 6 { "E1" } else { "E2" };
                    Some(
                        sim.spawn_object(actual, "Americans", 20, 20, 0, &rules)
                            .unwrap(),
                    )
                } else {
                    None
                };
                sim.resolve_type_handles(&rules);
                if let Some(id) = disguise {
                    let own = sim.houses().order()[0];
                    let apparent = sim.interner().get(rifle).unwrap();
                    sim.entity_mut_for_test(id)
                        .unwrap()
                        .disguise_mut_for_test()
                        .acquire(0, Some(apparent), Some(own));
                }
                assert!(
                    sim.ext_modules_mut()
                        .claims_mut_for_test()
                        .seat_bot_with_policy_for_test(0, 0, BotSeatPolicy::StandardPlayer)
                );
                let source = ModuleSource::Bot(0);
                sim.install_ext_module(&rules, source, &bytes).unwrap();
                let own = sim.houses().order()[0];
                let mut trace: Vec<(Vec<u8>, Vec<PendingOrder>, Vec<String>)> = Vec::new();
                let mut hit = false;
                let mut line = false;
                for tick in [
                    0, 2, 4, 16, 28, 40, 52, 76, 124, 148, 244, 304, 604, 1504, 1612,
                ] {
                    let single = matches!(tick, 4 | 148);
                    let pair = matches!(tick, 28 | 40 | 124 | 1504);
                    let gun = matches!(tick, 40 | 1504);
                    let mut fog = FogState::new(32, 32);
                    fog.mark_visible_for_owner(own, 4, 4);
                    fog.mark_visible_for_owner(own, 20, 20);
                    if single || pair {
                        fog.mark_visible_for_owner(own, 21, 17);
                    }
                    if pair {
                        fog.mark_visible_for_owner(own, 22, 18);
                    }
                    if gun {
                        fog.mark_visible_for_owner(own, 23, 19);
                    }
                    *sim.fog_mut_for_test() = fog;
                    sim.session_mut_for_test().set_binary_frame_for_test(tick);
                    let view = capture_standard_snapshot(&sim, &rules, 0)
                        .unwrap()
                        .unwrap()
                        .encode()
                        .to_vec();
                    sim.run_ext_module_phase_impl(&rules, None, &mut FrameEffects::default());
                    assert_eq!(sim.ext_modules().status()[0].1, None);
                    let orders =
                        sim.with_module_host(&rules, source, |host| std::mem::take(host.orders));
                    for o in &orders {
                        assert_eq!(o.house, 0);
                        if let Some(id) = disguise {
                            assert!(
                                !o.units.contains(&id),
                                "disguised stranger received a command"
                            );
                        }
                        if let OrderCommand::Attack(t) = o.command {
                            assert!(
                                (t == left && (single || pair))
                                    || (t == right && pair)
                                    || (t == sentry && gun),
                                "invisible or stale target in {a}/{b} at {tick}"
                            );
                            hit = true;
                        }
                    }
                    let log = sim.ext_modules_mut().take_log();
                    if log.iter().any(|s| s.contains("SK line ")) {
                        assert!(pair && !line, "pressure attributed without a group");
                        line = true;
                    }
                    trace.push((view, orders, log));
                }
                assert!(hit, "no visible target attack for {a}/{b}");
                assert!(line, "no response to formation for {a}/{b}");
                assert!(
                    trace
                        .iter()
                        .flat_map(|(_, _, logs)| logs)
                        .any(|s| s.contains(&format!("SK side {a}")))
                );
                eprintln!(
                    "M3 contact {a}/{b} variant {variant}: {} samples",
                    trace.len()
                );
                trace
            };
            let base = sample(0);
            // A friendly-looking visitor can change the legal view. Compare
            // two true types under the same uniform as their own control pair.
            let dressed = sample(6);
            for variant in [1, 2, 3, 4, 5, 7] {
                let base = if variant == 7 { &dressed } else { &base };
                let changed = sample(variant);
                assert_eq!(base.len(), changed.len());
                for (n, (expected, actual)) in base.iter().zip(changed).enumerate() {
                    assert!(
                        expected.0 == actual.0,
                        "different observation {a}/{b} {variant} at {n}"
                    );
                    assert_eq!(
                        expected.1, actual.1,
                        "order divergence {a}/{b} {variant} at {n}"
                    );
                    assert_eq!(
                        expected.2, actual.2,
                        "log divergence {a}/{b} {variant} at {n}"
                    );
                }
            }
        }
    }
    // This is a separate capacity probe. The simulation creates the two
    // roster shapes, then passes normal StandardPlayer callbacks to the guest.
    for (a, &(yard, scout, rifle, tank)) in types.iter().enumerate() {
        for (b, &(_, _, foreign, vehicle)) in types.iter().enumerate() {
            for town in 0..=1 {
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
                                rx: 24,
                                ry: 24,
                            },
                        ),
                    ]));
                let mut controlled = Vec::new();
                controlled.push(sim.spawn_object(yard, "Russians", 4, 4, 0, &rules).unwrap());
                controlled.push(
                    sim.spawn_object(scout, "Russians", 6, 4, 0, &rules)
                        .unwrap(),
                );
                // Full size of the bot's local roster. Distinct cells.
                for i in 0..94 {
                    let kind = if i < 60 { rifle } else { tank };
                    controlled.push(
                        sim.spawn_object(kind, "Russians", 19 - i % 10, 12 + i / 10, 0, &rules)
                            .unwrap(),
                    );
                }
                let mut fog = FogState::new(32, 32);
                let own = sim.houses().order()[0];
                fog.mark_visible_for_owner(own, 4, 4);
                let mut targets = Vec::new();
                for i in 0..64 {
                    let kind = if i < 4 {
                        foreign
                    } else if town == 1 {
                        "CARUS08"
                    } else if i < 48 {
                        foreign
                    } else {
                        vehicle
                    };
                    let x = 20 + i % 8;
                    let y = 14 + i / 8;
                    targets.push(
                        sim.spawn_object(kind, "Americans", x, y, 0, &rules)
                            .unwrap(),
                    );
                    fog.mark_visible_for_owner(own, x, y);
                }
                sim.resolve_type_handles(&rules);
                assert!(
                    sim.ext_modules_mut()
                        .claims_mut_for_test()
                        .seat_bot_with_policy_for_test(0, 0, BotSeatPolicy::StandardPlayer)
                );
                let source = ModuleSource::Bot(0);
                sim.install_ext_module(&rules, source, &bytes).unwrap();
                *sim.fog_mut_for_test() = fog;
                let mut peak = 0;
                let mut orders = 0;
                for tick in [0, 2, 4, 11, 28, 64, 124, 304, 604, 1204, 1504, 1804] {
                    sim.session_mut_for_test().set_binary_frame_for_test(tick);
                    sim.run_ext_module_phase_impl(&rules, None, &mut FrameEffects::default());
                    let status = sim.ext_modules().status();
                    assert_eq!(
                        status[0].1, None,
                        "capacity profile {a}/{b} town={town} tick={tick}"
                    );
                    peak = peak.max(sim.ext_modules().last_frame_ops()[0]);
                    let issued =
                        sim.with_module_host(&rules, source, |host| std::mem::take(host.orders));
                    for order in issued {
                        assert!(order.units.iter().all(|unit| controlled.contains(unit)));
                        if let OrderCommand::Attack(t) = order.command {
                            assert!(targets.contains(&t));
                        }
                        orders += 1;
                    }
                    let _ = sim.ext_modules_mut().take_log();
                }
                assert!(orders > 0 && peak > 0 && peak <= 500000);
                eprintln!("M3 load {a}/{b} town {town}: 12 samples peak {peak} orders {orders}");
            }
        }
    }
}
