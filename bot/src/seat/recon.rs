//! Process only this seat’s visible contacts, scouts and local troop counts.
use super::*;

impl view::Sight {
    /// Count visible combat vehicles and armed miners, without retaining their identities.
    pub(super) fn armored_column(&self) -> Option<(i32, i32)> {
        let mut armor = 0;
        let mut miners = 0;
        for v in &self.live[..self.n] {
            if v.family == Some(Faction::Soviet) && !v.contact.structure {
                match v.contact.kind {
                    Kind::Tank | Kind::Support | Kind::Advanced => armor += 1,
                    Kind::Miner => miners += 1,
                    _ => {}
                }
            }
        }

        (armor >= HEAVY_CONTACTS && miners >= ARMED_MINERS).then_some((armor, miners))
    }
}

impl Player {
    /// The construction callback may follow the last tactical sample by several
    /// frames. Losing sight even at commitment restarts the observation window.
    pub(super) fn confirm_armor(&mut self) -> bool {
        if self.view.enemies().armored_column().is_some() {
            return true;
        }
        self.armor_pressure = None;
        false
    }

    pub(super) fn observe_raid(&mut self, now: i32, home: Point, seen: &[Contact]) {
        let mut force = [0; 4];
        for c in seen
            .iter()
            .filter(|v| !v.structure && v.at.distance2(home) <= 400)
        {
            force[match c.kind {
                Kind::Rifle | Kind::Scout => 0,
                Kind::Tank | Kind::Support => 1,
                Kind::Miner => 2,
                _ => 3,
            }] += 1;
        }
        if force.iter().sum::<i32>() >= 3 {
            if !self.raid_seen {
                self.raid_seen = true;
                event("SK threat", &force);
            }
            if now % 300 == 4 {
                event("SK raiders", &force);
            }
        }
    }

    pub(super) fn observe_line(
        &mut self,
        now: i32,
        roster: &Roster,
        home: Point,
        goal: Point,
        visible: &view::Sight,
        contacts: &[Contact],
    ) {
        self.intel.observe(now, home, contacts);
        if RELIEF_FUND > 0
            && self.response.siege_objective
            && self.engaged
            && !self.breached
            && !self.retired_yard
        {
            if let Some((armor, miners)) = visible.armored_column() {
                if self.armor_pressure.is_none() {
                    event("SK armored_wave", &[armor, miners, roster.base.cash]);
                    self.armor_pressure = Some(now);
                }
            } else {
                self.armor_pressure = None
            }
        } else {
            self.armor_pressure = None
        }
        // The first large formation determines whether the home infantry joins
        // the tanks. Only fresh sightings of heavy industry enter this decision.
        if visible.live[..visible.n].iter().any(|v| {
            v.family == Some(Faction::Soviet)
                && matches!(
                    v.contact.kind,
                    Kind::Refinery | Kind::Miner | Kind::Factory | Kind::Tank | Kind::Yard
                )
        }) {
            self.armored_industry = Some(now);
        }
        if self.industry.is_none()
            && contacts
                .iter()
                .any(|v| matches!(v.kind, Kind::Factory | Kind::Tank | Kind::Support))
        {
            self.industry = Some(now);
            event("SK industry", &[]);
        }
        self.approach.observe(now, goal, contacts);
        let riflemen = visible.live[..visible.n]
            .iter()
            .filter(|v| v.contact.kind == Kind::Rifle)
            .count();
        let brutes = if !self.infantry_pressure && self.view.side != Faction::Allied {
            visible.live[..visible.n]
                .iter()
                .filter(|u| u.family == Some(Faction::Yuri) && u.contact.kind == Kind::Scout)
                .count()
        } else {
            0
        };
        if !self.infantry_pressure
            && self.view.side.rifle_limit(true) > 0
            && (riflemen >= CONTACTS
                || (self.view.side != Faction::Allied
                    && contacts.iter().filter(|v| v.kind == Kind::Scout).count() >= 2))
            && (roster.base.factories == 0 || self.view.side == Faction::Yuri)
            && self.attacks == 0
            && now
                <= if self.view.side == Faction::Yuri {
                    SCOUT_DEADLINE
                } else {
                    3300
                }
        {
            self.infantry_pressure = true;
            let mut composition = [0; 3];
            for v in &visible.live[..visible.n] {
                if v.contact.kind == Kind::Rifle
                    && let Some(f) = v.family
                {
                    composition[f as usize] += 1;
                }
            }
            if riflemen == 0 && brutes >= 2 {
                composition[Faction::Yuri as usize] = brutes;
                event("SK brutes", &[brutes as i32]);
            }
            self.response.identify(composition);
            if self.view.side == Faction::Yuri
                && roster.base.factories > 0
                && self.response.line == Some(Faction::Yuri)
                && LATE_PRESSURE > 0
            {
                self.supply_lock = true;
                self.combined = true;
                event("SK late_line", &[roster.base.cash]);
            }
            self.foreign_line = visible.live[..visible.n].iter().any(|v| {
                v.contact.kind == Kind::Rifle
                    && matches!(v.family, Some(Faction::Soviet | Faction::Yuri))
            });
            if self.extra_wave() {
                event("SK reserve", &[self.rifles()]);
            }
            event(
                "SK line",
                &[riflemen as i32, self.infantry_orders, roster.base.cash],
            );
        }
        // A visible hostile occupation of a town is a reason to reconsider
        // the approach. No building identity or occupant count is retained.
        if URBAN_SQUAD > 0
            && !self.urban
            && self.attacks == 0
            && self.extra_wave()
            && self.view.side == Faction::Yuri
            && self.response.line == Some(Faction::Soviet)
            && now % 60 == 4
            && now <= SCOUT_DEADLINE
        {
            let known = self.view.defenses(visible);
            if known[2] > 0 {
                self.urban = true;
                event("SK sheltered", &[known[2], self.infantry_orders]);
            }
        }
        if now % 120 == 4 && now <= 6000 {
            let mut counts = [0; 6];
            for v in &visible.live[..visible.n] {
                counts[match v.contact.kind {
                    Kind::Rifle => 0,
                    Kind::Scout => 1,
                    Kind::Barracks => 2,
                    Kind::Factory => 3,
                    Kind::Tank | Kind::Support => 4,
                    _ => 5,
                }] += 1;
            }
            event("SK recon", &counts);
        }
        if now % 300 == 4 && now > 1200 {
            let mut counts = [0; 6];
            for u in roster
                .iter()
                .filter(|u| matches!(u.kind, Kind::Rifle | Kind::Tank | Kind::Support))
            {
                counts[match u.kind {
                    Kind::Rifle => 0,
                    Kind::Tank => 1,
                    _ => 2,
                }] += 1;
                counts[3] += i32::from(self.view.rearming(u));
                counts[4] += i32::from(u.at.distance2(goal) < 225);
                counts[5] += i32::from(u.at.distance2(home) < 225);
            }
            event("SK ranks", &counts);
            let mut opponents = [0; 6];
            for v in contacts {
                opponents[match v.kind {
                    Kind::Rifle => 0,
                    Kind::Scout => 1,
                    Kind::Tank | Kind::Support => 2,
                    Kind::Miner => 3,
                    _ if v.structure => 4,
                    _ => 5,
                }] += 1;
            }
            event("SK spotted", &opponents);
            let mut structures = [0; 6];
            for v in contacts.iter().filter(|c| c.structure) {
                structures[match v.kind {
                    Kind::Yard => 0,
                    Kind::Barracks => 1,
                    Kind::Factory => 2,
                    Kind::Refinery => 3,
                    Kind::Power => 4,
                    _ => 5,
                }] += 1;
            }
            event("SK sites", &structures);
            let unknown = contacts
                .iter()
                .filter(|v| v.structure && v.kind == Kind::Other)
                .count();
            event("SK defenses", &[unknown as i32]);
            if CLASSIFY > 0 && self.extra_wave() && unknown > 0 && now <= 12300 {
                event("SK emplacements", &self.view.defenses(visible));
            }
        }
        if !self.contacted && !contacts.is_empty() {
            self.contacted = true;
            event(
                "SK contact",
                &[
                    roster.base.tanks,
                    roster.base.scouts,
                    visible.n as i32,
                    roster.base.cash,
                ],
            );
        }
        if !self.found_base && self.intel.clue().is_some() {
            self.found_base = true;
            event(
                "SK found_base",
                &[roster.base.tanks, roster.base.scouts, visible.n as i32],
            );
        }
        if let Some(dog) = roster.get(Kind::Scout) {
            let away = dog.at.distance2(home);
            if self.dispatched && away >= 144 {
                if !self.travelled {
                    event("SK scout_away", &[away]);
                    self.travelled = true;
                }
                if !self.scout_contact
                    && let Some(c) = contacts
                        .iter()
                        .filter(|c| c.at.distance2(dog.at) <= 100)
                        .min_by_key(|c| c.at.distance2(dog.at))
                {
                    event(
                        "SK scout_visual",
                        &[
                            away,
                            c.at.distance2(dog.at),
                            visible.n as i32,
                            roster.base.cash,
                        ],
                    );
                    self.scout_contact = true;
                }
            }
            if !self.dispatched && self.submit(Order::move_to(&[dog.actor], cell(goal))) {
                event("SK scout", &[]);
                self.dispatched = true;
                self.next_scout = now + 480;
            }
            if self.dispatched
                && !self.found_base
                && now >= self.next_scout
                && dog.at.distance2(goal) > 36
            {
                self.dispatched = false;
            }
        } else {
            self.dispatched = false
        }

        let heavy = self.armored_industry.is_some_and(|seen| now - seen <= 3600);
        let outposts = contacts
            .iter()
            .filter(|c| c.structure && c.kind == Kind::Other)
            .count();
        let mix_at = match self.view.side {
            Faction::Allied if heavy => ALLIED_MIX,
            Faction::Soviet if heavy => {
                MIX_AT + i32::from(THICK_LINE > 0 && outposts >= THICK_LINE)
            }
            Faction::Yuri if heavy => YURI_MIX_HEAVY,
            Faction::Yuri if self.industry.is_some() || self.intel.clue().is_some() => YURI_MIX,
            _ => 0,
        };
        if mix_at > 0
            && !self.combined
            && !self.infantry_pressure
            && self.attacks == 0
            && roster.base.factories > 0
            && roster.base.tanks >= mix_at
        {
            self.combined = true;
            self.supply_lock = match self.view.side {
                Faction::Allied => roster.base.cash < ARMOR_RESERVE,
                Faction::Soviet => roster.base.cash < RHINO_RESERVE,
                Faction::Yuri => false,
            };
            event(
                "SK lead",
                &[
                    outposts as i32,
                    roster.base.cash,
                    i32::from(self.supply_lock),
                ],
            );
            event("SK combine", &[roster.base.tanks, self.infantry_orders]);
        }

        self.observe_raid(now, home, contacts);
    }
}
