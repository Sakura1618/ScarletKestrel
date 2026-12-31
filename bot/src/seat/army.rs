//! Tactical order cadence, phase transitions and assignment of mobile groups.
use super::*;

impl Player {
    fn march(&mut self, units: &[Techno], at: Point, walk: bool) -> bool {
        self.submit(if walk {
            Order::move_to(units, cell(at))
        } else {
            Order::attack_move(units, cell(at))
        })
    }

    pub(super) fn maneuver(&mut self, now: i32, roster: &Roster, home: Point) {
        let Some(goal) = self.frontier else {
            return;
        };
        let visible = self.view.enemies();
        let mut observations = [Contact::default(); MAX_SEEN];
        for (i, e) in visible.live[..visible.n].iter().enumerate() {
            observations[i] = e.contact;
        }
        let contacts = &observations[..visible.n];
        self.observe_line(now, roster, home, goal, &visible, contacts);
        self.cover_column(now, roster, &visible, goal);
        self.drones(now, roster, goal, &visible);
        self.infiltrate(now, roster, goal, &visible);
        self.watch_sea(now, &visible);
        self.navigate(now, roster, goal, &visible);
        if self.harbor_first(now)
            && roster.base.barracks > 0
            && !self.engaged
            && roster.get(Kind::Heavy).is_none()
        {
            return;
        }
        self.check_line(now, roster);
        let deployable = self.view.side == Faction::Allied;
        let radius = if self.allied_screen() {
            if self.oil.committed() {
                WELL_RADIUS2
            } else {
                SCREEN_RADIUS2
            }
        } else {
            DEPLOY_RADIUS2
        };
        let mut mobile = [Techno(0); 64];
        let mut nmobile = 0;
        let mut toggle = [Techno(0); 64];
        let mut ntoggle = 0;
        let mut crew = 0;
        let mut army = [Techno(0); 64];
        let mut n = 0;
        for o in roster
            .iter()
            .filter(|e| matches!(e.kind, Kind::Tank | Kind::Support | Kind::Rifle))
            .take(64)
        {
            let in_bay = matches!(o.kind, Kind::Tank | Kind::Support)
                && roster
                    .iter()
                    .any(|f| f.kind == Kind::Factory && at_exit(o.at, f.at));
            if in_bay && now % 120 == 4 {
                event("SK in_bay", &[o.at.x, o.at.y, o.mission as i32]);
            }
            if o.kind == Kind::Rifle && !self.infantry_pressure && !self.combined {
                if deployable && now > 3300 && !self.view.deployed(o) && ntoggle < 64 {
                    toggle[ntoggle] = o.actor;
                    ntoggle += 1;
                }
                continue;
            }
            let deployed = deployable && o.kind == Kind::Rifle && self.view.deployed(o);
            if deployed {
                crew += 1;
            }
            let hold = deployable
                && o.kind == Kind::Rifle
                && (!self.route.active()
                    || IGNORE_POST == 0
                    || contacts
                        .iter()
                        .any(|v| !v.structure && v.at.distance2(o.at) <= 16))
                && if self.extra_wave() && SIGHT_RANGE > 0 {
                    visible.live[..visible.n].iter().any(|v| {
                        self.line.reaches(
                            now,
                            o.at,
                            v.contact,
                            v.family.and_then(|f| f.foundation(v.contact.kind)),
                            MARGIN,
                        )
                    })
                } else {
                    self.line.deploy_with_radius(now, o.at, contacts, radius)
                };
            if hold != deployed {
                toggle[ntoggle] = o.actor;
                ntoggle += 1;
            } else if !hold
                && !in_bay
                && !(self.reload_policy() == 2 && self.concentrate() && self.view.rearming(o))
            {
                mobile[nmobile] = o.actor;
                nmobile += 1;
            }
            army[n] = o.actor;
            n += 1;
        }
        if now % DEPLOY_PERIOD == 4 && ntoggle > 0 {
            self.submit(Order::toggle_infantry_deploy(&toggle[..ntoggle]));
        }
        if now % 300 == 4 && self.infantry_orders > 0 {
            event("SK platoon", &[n as i32, crew, ntoggle as i32]);
        }
        let nearby = roster
            .iter()
            .filter(|u| {
                (matches!(u.kind, Kind::Tank | Kind::Support)
                    || ((self.infantry_pressure || self.combined) && u.kind == Kind::Rifle))
                    && u.at.distance2(home) <= 144
            })
            .count();
        let prior = self.phase;
        self.phase = self.phase.step(self.engaged, n, nearby);
        if self.phase == Phase::Returning {
            self.engaged = false;
            if prior != self.phase {
                self.fallbacks += 1;
                event("SK regroup", &[n as i32, nearby as i32]);
                self.last_order = Objective::Wait;
                self.recall = now - 180;
            }
            if !self.intel.imminent {
                if now - self.recall >= 120 && nearby < n && n > 0 {
                    let rally = self.view.rally(home, goal);
                    if self.submit(Order::move_to(&army[..n], cell(rally))) {
                        self.recall = now;
                        event("SK withdraw", &[n as i32, nearby as i32]);
                    }
                }
                return;
            }
        } else if prior == Phase::Returning && n > 0 {
            event("SK assembled", &[n as i32, nearby as i32]);
        }
        if n == 0 {
            self.engaged = false;
            self.last_order = Objective::Wait;
            return;
        }
        if self.response.commit_initiates(
            self.view.side,
            n,
            self.infantry_orders,
            self.industry.is_some(),
        ) {
            event(
                "SK production_read",
                &[
                    n as i32,
                    i32::from(self.industry.is_some()),
                    self.response.squad(self.view.side) as i32,
                    self.response.initiate_fire(),
                ],
            );
        }
        if (self.response.conscripts(self.view.side)
            || (!self.replanned && self.response.facing_psychic_infantry(self.view.side)))
            && self.attacks == 0
        {
            let screen = contacts
                .iter()
                .any(|c| c.structure && (SCREEN_MODE == 1 || c.kind == Kind::Other));
            let power = contacts
                .iter()
                .any(|c| c.structure && c.kind == Kind::Power);
            if self.response.screen(self.view.side, n, screen, power) {
                self.response.note_objective(contacts);
                if self.response.siege_objective {
                    event("SK protected_factory", &[n as i32]);
                }
                event(
                    "SK screened",
                    &[
                        i32::from(screen),
                        i32::from(power),
                        self.response.squad(self.view.side) as i32,
                    ],
                );
            }
        }
        if self.response.assess_cover(
            self.view.side,
            self.urban && !self.oil.committed(),
            n,
            contacts,
        ) {
            event(
                "SK defended_economy",
                &[
                    n as i32,
                    i32::from(self.response.guarded_mine()),
                    self.response.peer_force().unwrap_or(0) as i32,
                ],
            );
        }
        let launch = if self.replanned && self.response.facing_psychic_infantry(self.view.side) {
            // A late cancellation trades the armored route for infantry. Let
            // the larger fallback group form so its replacements are ready.
            PIVOT_GROUP
        } else if self.allied_screen() {
            if self.oil.committed() {
                WELL_SQUAD
            } else {
                SCREEN_SQUAD
            }
        } else if let Some(mass) = self.response.peer_force() {
            mass
        } else if self.response.guarded_mine() {
            HARD_GROUP
        } else if self.urban {
            URBAN_SQUAD
        } else {
            self.response.squad(self.view.side)
        };
        if self.infantry_pressure
            && self.infantry_orders > 0
            && self.infantry_orders < launch as i32 + 4
            && n < launch
            && !self.engaged
            && !self.intel.imminent
        {
            return;
        }
        if !self.infantry_pressure
            && self.attacks == 0
            && n < self.view.side.column()
            && !self.intel.imminent
        {
            return;
        }
        let mut order = self.intel.objective(home, goal, n, self.engaged, contacts);
        if order == Objective::Wait
            && !self.infantry_pressure
            && self.view.side != Faction::Allied
            && n >= self.view.side.column()
        {
            order = Objective::Push(self.intel.clue().unwrap_or(goal));
        }
        if self.infantry_pressure
            && let Objective::Push(p) = order
        {
            order = Objective::Push(self.assault_order(now, roster, home, contacts, n, p));
        }
        let destination = match order {
            Objective::Wait => return,
            Objective::Intercept(p) => p,
            Objective::Push(p) => p,
        };
        let elapsed = now - self.last_move;
        if (elapsed >= REORDER
            || order != self.last_order && elapsed >= REDIRECT
            || self.line.advancing(now) && elapsed >= RESUME)
            && nmobile > 0
            && self.march(
                &mobile[..nmobile],
                destination,
                ((deployable && (!self.extra_wave() || PIN_FIRE == 0))
                    || WALK > 0
                    || self.route.active()
                    || self.muster.active())
                    && self.infantry_pressure
                    && matches!(order, Objective::Push(_)),
            )
        {
            self.last_move = now;
            self.last_order = order;
            if matches!(order, Objective::Intercept(_)) {
                if self.intercepts == 0 {
                    event("SK intercept", &[n as i32, visible.n as i32]);
                }
                self.intercepts += 1;
            }
            if matches!(order, Objective::Push(_)) {
                self.engaged = true;
                self.attacks += 1;
                if self.attacks == 1 || self.attacks % 12 == 0 {
                    event("SK assault", &[n as i32, visible.n as i32, self.attacks]);
                }
            }
        }
        if !self.route.active() || FREE_FIRE > 0 || (deployable && GI_FIRE > 0) {
            self.cover_fire(now, roster, contacts, &visible);
        }
        self.avoid_tracks(now, roster, &visible, home, goal);
        self.home_guard(now, roster, home, contacts, n);
        // Short range fire control. The target token is never kept across frames.
        if now - self.last_focus >= 36 {
            self.last_focus = now;
            let mut group = [Techno(0); 16];
            let lead = roster
                .iter()
                .filter(|o| o.kind == Kind::Tank)
                .min_by_key(|o| o.at.distance2(destination));
            let Some(lead) = lead else { return };
            let enemy = visible.live[..visible.n]
                .iter()
                .filter(|v| v.contact.at.distance2(lead.at) <= 36)
                .min_by_key(|v| {
                    (
                        -armor_priority(v.contact),
                        v.contact.at.distance2(lead.at),
                        v.contact.at,
                    )
                });
            if let Some(v) = enemy
                && self.view.visible_enemy(v.target)
            {
                let mut count = 0;
                for o in roster
                    .iter()
                    .filter(|o| o.kind == Kind::Tank && o.at.distance2(v.contact.at) <= 42)
                    .take(16)
                {
                    group[count] = o.actor;
                    count += 1;
                }
                if count > 0
                    && self.submit(Order::attack(&group[..count], v.target))
                    && self.attacks < 4
                {
                    event("SK focus", &[count as i32]);
                }
            }
        }
    }
}
