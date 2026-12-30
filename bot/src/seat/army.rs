use super::*;

impl Player {
    fn assault_order(
        &mut self,
        now: i32,
        roster: &Roster,
        home: Point,
        seen: &[Contact],
        live: usize,
        nominal: Point,
    ) -> Point {
        let Some(goal) = self.frontier else {
            return nominal;
        };
        let mut points = [Point::default(); view::MAX_OWN];
        let mut count = 0;
        let mut idle = 0;
        for u in roster.iter().filter(|u| u.kind == Kind::Rifle) {
            points[count] = u.at;
            count += 1;
            if u.mission == Mission::Guard as i64 && u.at.distance2(home) < 400 {
                idle += 1;
            }
        }
        let force = Force {
            home,
            goal,
            live,
            idle,
            riflemen: &points[..count],
            attacks: self.attacks,
            committed: self.engaged,
            found: self.found_base,
        };
        if MUSTER_GAP > 0
            && self.rifle_style() != 1
            && self.extra_wave()
            && self.view.side == Faction::Yuri
            && self.response.line == Some(Faction::Soviet)
        {
            use crate::route::Turn;
            match self
                .muster
                .step(now, &force, seen, MUSTER_GAP, MUSTER_SHARE)
            {
                Turn::Begin(p) => {
                    event("SK muster", &[p.x, p.y]);
                    return p;
                }
                Turn::Rally(p) => return p,
                Turn::End(near, age) => {
                    event("SK release", &[near as i32, age]);
                    self.last_move = now - REORDER;
                }
                Turn::Direct => {}
            }
        }
        let method = *self.entry.get_or_insert_with(|| {
            // Paying for an engineer delays the attack. Keep the short reactive
            // approach instead of committing to a second long detour.
            let cautious = self.view.side == Faction::Allied && self.oil.committed();
            let blind =
                if self.view.side == Faction::Yuri && self.response.line == Some(Faction::Allied) {
                    3
                } else {
                    BLIND
                };
            if self.urban {
                URBAN_ROUTE
            } else if cautious {
                0
            } else {
                crate::route::entry(self.view.side.wheel(), blind, seen)
            }
        });
        if method > 0 && self.extra_wave() {
            use crate::route::Turn;
            self.approach.direct();
            match self.route.step(now, &force, seen, method) {
                Turn::Direct => {}
                Turn::Begin(p) => {
                    event("SK arc", &[p.x, p.y]);
                    return p;
                }
                Turn::Rally(p) => return p,
                Turn::End(near, ticks) => {
                    self.last_move = now - REORDER;
                    event("SK grouped", &[near as i32, ticks]);
                }
            }
        }
        let action = self.approach.plan(now, nominal, seen, &force);
        if let Some((p, hazard, side)) = action.flank {
            event("SK flank", &[p.x, p.y, hazard.x, hazard.y, side]);
        }
        if let Some((near, elapsed)) = action.turned {
            if action.diverted {
                event("SK diverted", &[elapsed, near as i32]);
                self.last_move = now - REORDER;
            }
            event("SK turned", &[near as i32, elapsed, idle as i32]);
        }
        if action.breach {
            self.breached = true;
            event("SK breach", &[]);
        }
        if let Some((threat, economy)) = action.search
            && now % 300 == 4
        {
            event("SK search", &[i32::from(threat), i32::from(economy)]);
        }
        if self.breached && self.extra_wave() && CLEAR_DELAY > 0 {
            let mut front = 0;
            let mut rearming = 0;
            for u in roster
                .iter()
                .filter(|u| u.kind == Kind::Rifle && u.at.distance2(goal) <= 225)
            {
                front += 1;
                rearming += usize::from(self.view.rearming(u));
            }
            if self.cleanup.release(now, CLEAR_DELAY, front, rearming) {
                self.last_move = now - REORDER;
                event("SK unlock", &[front as i32, rearming as i32]);
            }
            if let Some(p) = self.cleanup.building(goal, seen) {
                return p;
            }
        }
        action.destination
    }

    fn home_guard(
        &mut self,
        now: i32,
        roster: &Roster,
        home: Point,
        contacts: &[Contact],
        n: usize,
    ) {
        if RELIEF == 0
            || !self.extra_wave()
            || !self.engaged
            || !self.intel.imminent
            || (self.last_move != now && now % 120 != 4)
            || (AFTER_BREACH > 0 && !self.breached)
        {
            return;
        }
        let Some((p, quota)) = crate::finish::intercept(home, n, contacts, RELIEF, EMERGENCY)
        else {
            return;
        };
        let mut team = [Techno(0); 16];
        let mut distance = [i32::MAX; 16];
        let limit = quota.min(16);
        let mut have = 0;
        for u in roster.iter().filter(|o| o.kind == Kind::Rifle) {
            if self.view.side == Faction::Allied && self.view.deployed(u) {
                continue;
            }
            let d = u.at.distance2(p);
            if let Some(i) = distance[..limit].iter().position(|v| *v > d) {
                team[i..limit].rotate_right(1);
                distance[i..limit].rotate_right(1);
                team[i] = u.actor;
                distance[i] = d;
                have = (have + 1).min(limit);
            }
        }
        if have > 0 && self.submit(Order::attack_move(&team[..have], cell(p))) {
            event("SK relief", &[have as i32, distance[0]]);
        }
    }

    fn check_line(&mut self, now: i32, roster: &Roster) {
        if self.view.side != Faction::Allied
            || !self.infantry_pressure
            || !self.engaged
            || self.line.advancing(now)
        {
            return;
        }
        let mut held = 0;
        let mut reloading = 0;
        for u in roster
            .iter()
            .filter(|u| u.kind == Kind::Rifle && self.view.deployed(u))
        {
            held += 1;
            if self.view.rearming(u) {
                reloading += 1;
            }
        }
        if self.line.sample(now, held, reloading) {
            self.last_move = now - REORDER;
            event("SK advance", &[held as i32, reloading as i32]);
        }
    }

    fn rifle_style(&self) -> i32 {
        if self.urban { TOWN_STYLE } else { OPEN_STYLE }
    }

    fn reload_policy(&self) -> i32 {
        if self.rifle_style() == 2 { 2 } else { REST }
    }

    fn concentrate(&self) -> bool {
        PRIORITY > 0
            && self.rifle_style() != 1
            && self.infantry_pressure
            && self.view.side == Faction::Yuri
            && self.response.line == Some(Faction::Soviet)
    }

    fn direct_volley(&mut self, now: i32, r: &Roster, visible: &view::Sight) {
        use crate::concentration::{Policy, Volley};
        use crate::volley::{SHOOTERS, TARGETS};
        let mut units = [Techno(0); SHOOTERS];
        let mut points = [Point::default(); SHOOTERS];
        let mut n = 0;
        for o in r.iter().filter(|o| o.kind == Kind::Rifle).take(SHOOTERS) {
            if self.reload_policy() > 0 && self.view.rearming(o) {
                continue;
            }
            units[n] = o.actor;
            points[n] = o.at;
            n += 1;
        }
        if n == 0 {
            return;
        }
        let mut volley = Volley::default();
        let policy = Policy {
            style: PRIORITY,
            reach: RUN_UP,
            margin: FIRE_MARGIN,
        };
        for (i, v) in visible.live[..visible.n].iter().take(TARGETS).enumerate() {
            volley.add(
                &points[..n],
                (i, v.contact, v.family, self.view.health_in_sight(v.target)),
                policy,
            );
        }
        let (mut used, mut targets) = (0, 0);
        for (i, mut mask) in volley.assign().into_iter().enumerate() {
            if mask == 0 {
                continue;
            }
            let target = visible.live[i].target;
            if !self.view.visible_enemy(target) {
                continue;
            }
            let mut group = [Techno(0); SHOOTERS];
            let mut size = 0;
            while mask != 0 {
                group[size] = units[mask.trailing_zeros() as usize];
                mask &= mask - 1;
                size += 1;
            }
            if self.submit(Order::attack(&group[..size], target)) {
                used += size as i32;
                targets += 1;
            }
        }
        if now % 120 == 4 && used > 0 {
            event("SK volley", &[used, targets]);
        }
    }

    fn skirmishing(&self) -> bool {
        KITE_RADIUS > 0
            && self.view.side == Faction::Yuri
            && self.response.line == Some(Faction::Soviet)
            && self.infantry_pressure
            && self.engaged
    }

    fn cover_fire(
        &mut self,
        now: i32,
        roster: &Roster,
        contacts: &[Contact],
        visible: &view::Sight,
    ) {
        use crate::volley::{Assignments, SHOOTERS, TARGETS};
        let allied = self.view.side == Faction::Allied;
        let interval = if self.concentrate() {
            if self.rifle_style() == 2 {
                12
            } else {
                FOCUS_FRAMES
            }
        } else {
            VOLLEY_FRAMES
        };
        if (allied && (GI_FIRE == 0 || !self.extra_wave()))
            || !self.infantry_pressure
            || (!self.skirmishing() && now % interval != 4)
        {
            return;
        }
        if self.concentrate() {
            self.direct_volley(now, roster, visible);
            return;
        }
        let mut plan = Assignments::default();
        let mut damage = crate::fire_control::FirePlan::default();
        let precision = AIM_STYLE > 0 && self.view.side != Faction::Soviet;
        if precision {
            for v in visible.live[..visible.n].iter().take(TARGETS) {
                damage.observe(
                    self.view.side,
                    v.contact,
                    v.family,
                    self.view.health_in_sight(v.target),
                );
            }
        }
        let mut assigned = [(Techno(0), TARGETS); SHOOTERS];
        let mut used = 0;
        let mut targets = 0u32;
        let mut moving = 0;
        for o in roster
            .iter()
            .filter(|v| v.kind == Kind::Rifle)
            .take(SHOOTERS)
        {
            if OCCUPY != 0 && o.mission == Mission::Capture as i64 {
                continue;
            }
            if allied && GI_FIRE == 1 && !self.view.deployed(o) {
                continue;
            }
            if moving < MAX_STEPS
                && self.skirmishing()
                && (self.view.rearming(o) || (WOUNDED > 0 && self.view.hurt(o, WOUNDED)))
                && let Some(p) = crate::skirmish::step(
                    o.at,
                    self.home.unwrap_or(o.at),
                    contacts,
                    KITE_RADIUS,
                    KITE_LENGTH,
                )
                && self.view.fallback_cell(p)
                && self.submit(Order::move_to(&[o.actor], cell(p)))
            {
                moving += 1;
                continue;
            }
            let aim = if precision {
                damage.pick(o.at)
            } else {
                plan.pick(o.at, contacts)
            };
            if let Some(i) = aim {
                targets |= 1 << i;
                assigned[used] = (o.actor, i);
                used += 1;
            }
        }
        if moving > 0 && now % 120 == 4 {
            event("SK kite", &[moving]);
        }
        if used > 0 && now % 120 == 4 {
            event("SK volley", &[used as i32, targets.count_ones() as i32]);
        }
        while targets != 0 {
            let i = targets.trailing_zeros() as usize;
            targets &= targets - 1;
            let target = visible.live[i].target;
            if !self.view.visible_enemy(target) {
                continue;
            }
            let mut group = [Techno(0); SHOOTERS];
            let mut count = 0;
            for &(unit, index) in &assigned[..used] {
                if index == i {
                    group[count] = unit;
                    count += 1;
                }
            }
            self.submit(Order::attack(&group[..count], target));
        }
    }

    fn march(
        &mut self,
        units: &[Techno],
        positions: &[Point],
        home: Point,
        order: Objective,
        at: Point,
        walk: bool,
    ) -> bool {
        fn send(units: &[Techno], p: Point, walk: bool) -> Order<'_> {
            if walk {
                Order::move_to(units, cell(p))
            } else {
                Order::attack_move(units, cell(p))
            }
        }
        if SPREAD == 0
            || !self.extra_wave()
            || !matches!(order, Objective::Push(_))
            || units.len() < 9
            || self.attacks >= FAN_ORDERS
        {
            return self.submit(send(units, at, walk));
        }
        let f = crate::formation::Formation::plan(home, at, positions, SPREAD, REJOIN, SHARE);
        let mut sizes = [0; 3];
        let mut ok = false;
        for (lane, &p) in f.points.iter().enumerate() {
            let mut group = [Techno(0); 64];
            let mut n = 0;
            for (i, &u) in units.iter().enumerate() {
                if f.lanes[i] as usize == lane {
                    group[n] = u;
                    n += 1;
                }
            }
            if n > 0 {
                sizes[lane] = n as i32;
                ok |= self.submit(send(&group[..n], p, walk));
            }
        }
        if self.attacks < 2 {
            event("SK split", &sizes);
        }
        ok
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
        self.intel.observe(now, home, contacts);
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
        let brutes = if BRAWL > 0 && !self.infantry_pressure && self.view.side != Faction::Allied {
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
                || (BRAWL == 2 && brutes > 0 && brutes + riflemen >= CONTACTS)
                || (EARLY_WARNING > 0
                    && self.view.side == Faction::Allied
                    && visible.live[..visible.n].iter().any(|v| {
                        v.contact.kind == Kind::Rifle && v.family == Some(Faction::Soviet)
                    }))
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
            let known = self.view.defenses(&visible);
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
                event("SK emplacements", &self.view.defenses(&visible));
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
        if self.inspect_shore(now, roster, home) {
            self.dispatched = false;
        } else if let Some(dog) = roster.get(Kind::Scout) {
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
        self.command_advanced(now, roster, goal, &visible);
        self.cover_column(now, roster, &visible, goal);
        self.direct_team(now, roster, goal, &visible);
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
        let mut mobile = [Techno(0); 64];
        let mut positions = [Point::default(); 64];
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
            if OCCUPY != 0 && o.mission == Mission::Capture as i64 {
                continue;
            }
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
                    self.line.deploy(now, o.at, contacts)
                };
            if hold != deployed {
                toggle[ntoggle] = o.actor;
                ntoggle += 1;
            } else if !hold
                && !in_bay
                && !(self.reload_policy() == 2 && self.concentrate() && self.view.rearming(o))
            {
                positions[nmobile] = o.at;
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
                if now - self.recall >= 120 && nearby < n {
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
        if self.invest() && self.attacks == 0 && !self.intel.imminent && now < COUNTER_PUSH {
            return;
        }
        if self.extra_wave() && self.attacks == 0 && !self.intel.imminent && self.guard.wait(now, n)
        {
            return;
        }
        if self.joint_push()
            && self.attacks == 0
            && !self.intel.imminent
            && now < 8800
            && if self.gatling() {
                roster.base.supports + roster.base.tanks < GUN_LEAD
            } else {
                roster.base.tanks < ARMOR_LEAD
            }
        {
            return;
        }
        let launch = if self.urban {
            URBAN_SQUAD
        } else {
            self.response.squad(self.view.side)
        };
        if !self.joint_push()
            && !self.invest()
            && self.infantry_pressure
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
                &positions[..nmobile],
                home,
                order,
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
        self.home_guard(now, roster, home, contacts, n);
        if self.gatling() && GUN_FOCUS > 0 && now % 48 == 4 {
            for u in roster.iter().filter(|v| v.kind == Kind::Support).take(10) {
                let enemy = visible.live[..visible.n]
                    .iter()
                    .filter(|v| {
                        !v.contact.structure
                            && matches!(
                                v.contact.kind,
                                Kind::Rifle | Kind::Specialist | Kind::Scout | Kind::Marksman
                            )
                            && v.contact.at.distance2(u.at) <= GUN_FOCUS
                    })
                    .min_by_key(|v| (v.contact.at.distance2(u.at), v.contact.at));
                if let Some(v) = enemy
                    && self.view.visible_enemy(v.target)
                {
                    self.submit(Order::attack(&[u.actor], v.target));
                }
            }
        }
        self.occupy(now, roster, goal, contacts, n);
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
