//! Serialized Wasm callbacks. State is private to one module instance.
mod air;
mod battery;
mod convoy;
mod drones;
mod engineers;
mod log;
mod navy;
use crate::assault::{Approach, Force, Line, armor_priority, at_exit};
use crate::tuning::*;
mod view;

use self::log::event;
use self::view::{MAX_SEEN, Roster, View, cell, point};
use crate::economy::{self, Kind};
use crate::faction::Faction;
use crate::regroup::Phase;
use crate::strategy::{Contact, Intel, Objective, Point};
use vera20k_sdk::prelude::*;

struct Player {
    view: View,
    home: Option<Point>,
    frontier: Option<Point>,
    ore: Option<Point>,
    ore_survey: i32,
    mines_seen: i32,
    intel: Intel,
    last_deploy: i32,
    placement: Option<(Kind, Point)>,
    place_failures: u32,
    next_scout: i32,
    dispatched: bool,
    scouts_trained: i32,
    navy: navy::Fleet,
    wing: air::Wing,
    engineers: engineers::Team,
    drone: drones::Patrol,
    specialists: i32,
    infantry_orders: i32,
    infantry_pressure: bool,
    foreign_line: bool,
    travelled: bool,
    scout_contact: bool,
    intercepts: i32,
    production_idle: i32,
    queue_checks: i32,
    last_move: i32,
    last_order: Objective,
    engaged: bool,
    phase: Phase,
    line: Line,
    approach: Approach,
    route: crate::route::Route,
    recall: i32,
    industry: Option<i32>,
    convoy: convoy::Convoy,
    battery: battery::Battery,
    contacted: bool,
    found_base: bool,
    last_status: i32,
    last_mining: i32,
    last_focus: i32,
    last_train: i32,
    rejects: i32,
    attacks: i32,
}

impl Player {
    fn new(view: View) -> Self {
        Self {
            view,
            home: None,
            frontier: None,
            ore: None,
            ore_survey: 0,
            mines_seen: -1,
            intel: Intel::default(),
            last_deploy: -90,
            placement: None,
            place_failures: 0,
            next_scout: 0,
            dispatched: false,
            scouts_trained: 0,
            navy: navy::Fleet::default(),
            wing: air::Wing::default(),
            engineers: engineers::Team::default(),
            drone: drones::Patrol::default(),
            specialists: 0,
            infantry_orders: 0,
            infantry_pressure: false,
            foreign_line: false,
            travelled: false,
            scout_contact: false,
            intercepts: 0,
            production_idle: 0,
            queue_checks: 0,
            last_move: -500,
            last_order: Objective::Wait,
            engaged: false,
            phase: Phase::Normal,
            line: Line::default(),
            approach: Approach::default(),
            route: crate::route::Route::default(),
            recall: -300,
            industry: None,
            convoy: convoy::Convoy::default(),
            battery: battery::Battery::default(),
            contacted: false,
            found_base: false,
            last_status: -600,
            last_mining: -100,
            last_focus: -100,
            last_train: -200,
            rejects: 0,
            attacks: 0,
        }
    }

    fn submit(&mut self, order: Order<'_>) -> bool {
        match self.view.me.order(&order) {
            Ok(()) => true,
            Err(e) => {
                self.rejects += 1;
                if self.rejects <= 3 || self.rejects % 64 == 0 {
                    event("SK refused", &[e as i32, self.rejects]);
                }
                false
            }
        }
    }

    fn plan(&mut self, now: i32) {
        if self.view.defeated() {
            return;
        }
        let phase = now % 12;
        if !matches!(phase, 0 | 2 | 4 | 6 | 8) && now % 90 != 11 {
            return;
        }
        let roster = self.view.roster(self.frontier);
        if self.home.is_none() {
            let Some(anchor) = roster.get(Kind::Mcv).or_else(|| roster.get(Kind::Yard)) else {
                return;
            };
            self.home = Some(anchor.at);
            event("SK side", &[self.view.side as i32]);
            self.frontier = self.view.public_goal(anchor.at);
        }
        let Some(home) = self.home else { return };
        if let Some(mcv) = roster.get(Kind::Mcv)
            && now - self.last_deploy >= 60
            && self.submit(Order::deploy_mcv(&[mcv.actor]))
        {
            self.last_deploy = now;
            event("SK deploy", &[]);
        }
        if now % 90 == 11 {
            self.mining(now, &roster, home);
            return;
        }
        match phase {
            0 | 6 => {
                self.survey(now, &roster, home);
                if let Some(yard) = roster.get(Kind::Yard) {
                    self.construct(now, &roster, yard.at);
                }
                if now - self.last_status >= 600 {
                    let b = roster.base;
                    event(
                        "SK base",
                        &[
                            b.cash,
                            b.reserve,
                            b.refineries,
                            b.miners,
                            b.factories,
                            b.tanks,
                        ],
                    );
                    event(
                        "SK counters",
                        &[
                            self.queue_checks,
                            self.production_idle,
                            self.rejects,
                            self.scouts_trained,
                            self.intercepts,
                            self.attacks,
                        ],
                    );
                    self.last_status = now;
                }
            }
            2 | 8 => self.train(now, &roster),
            4 => self.maneuver(now, &roster, home),
            _ => {}
        }
    }

    fn mining(&mut self, now: i32, roster: &Roster, home: Point) {
        if self.view.side == Faction::Yuri && RICH_MINES > 0 {
            if now >= self.ore_survey || self.mines_seen != roster.base.refineries {
                self.ore_survey = now + 900;
                self.mines_seen = roster.base.refineries;
                if let Some((at, score)) = self.view.rich_ore(home, roster) {
                    self.ore = Some(at);
                    event("SK minerals", &[at.x, at.y, score, self.mines_seen]);
                } else {
                    self.ore = None;
                }
            }
        } else if self.ore.is_none_or(|p| !self.view.known_ore(p)) {
            self.ore = self.view.ore(home);
        }
        if self.view.side != Faction::Yuri
            && let Some(p) = self.ore
            && now - self.last_mining >= 90
        {
            for m in roster.iter().filter(|e| e.kind == Kind::Miner) {
                if (!self.convoy.active(now) || m.at.distance2(home) < 100)
                    && (m.mission == Mission::Guard as i64 || m.mission == Mission::Sleep as i64)
                    && self.submit(Order::harvest(&[m.actor], cell(p)))
                {
                    self.last_mining = now;
                    event("SK harvest", &[]);
                }
            }
        }
    }

    fn extra_wave(&self) -> bool {
        self.infantry_pressure && (self.view.side != Faction::Allied || self.foreign_line)
    }

    fn rifles(&self) -> i32 {
        if self.view.side == Faction::Allied && self.extra_wave() {
            FOREIGN_LIMIT
        } else {
            self.view.side.rifle_limit(self.infantry_pressure)
        }
    }

    fn fund_pressure(&self, roster: &Roster, now: i32) -> Option<Kind> {
        let b = roster.base;
        if self.view.side == Faction::Yuri
            && ORE_FIRST > 0
            && b.power > 0
            && b.reserve >= 0
            && now < 6000
        {
            if b.refineries < ORE_FIRST && self.view.permitted(Kind::Refinery) {
                return Some(Kind::Refinery);
            }
            if b.barracks < BARRACKS {
                return Some(Kind::Barracks);
            }
        }
        if self.view.side != Faction::Allied
            && self.extra_wave()
            && b.barracks > 0
            && b.power > 0
            && b.refineries > 0
            && b.refineries < EARLY_REFINERIES
            && now < PUSH_UNTIL
        {
            let power_need = if self.view.side == Faction::Yuri {
                0
            } else {
                50
            };
            return Some(if b.reserve < power_need {
                Kind::Power
            } else {
                Kind::Refinery
            });
        }
        None
    }

    fn specialist_tech(&self, roster: &Roster) -> Option<Kind> {
        if SPECIALISTS > 0
            && self.view.side == Faction::Yuri
            && roster.base.refineries > 0
            && self.infantry_pressure
            && roster.get(Kind::Radar).is_none()
            && self.view.permitted(Kind::Radar)
        {
            return Some(if roster.base.reserve < 50 {
                Kind::Power
            } else {
                Kind::Radar
            });
        }
        None
    }

    fn construct(&mut self, now: i32, roster: &Roster, home: Point) {
        if self.view.own(Prop::Factory_Building_Ready) != 0 {
            let k = self.view.kind(self.view.own(Prop::Factory_Building_Type));
            if k == Kind::Other {
                return;
            }
            if k == Kind::Dock && self.place_failures >= 24 {
                self.navy.retry = now + 1800;
                if self.submit(Order::cancel_production(self.view.ty(k))) {
                    event("SK dock_cancel", &[]);
                }
                return;
            }
            let mut sites = [0; 192];
            let anchor = if self.place_failures >= 4 {
                let choices = [Kind::Factory, Kind::Refinery, Kind::Power, Kind::Barracks];
                roster
                    .get(choices[(self.place_failures % 4) as usize])
                    .map_or(home, |o| o.at)
            } else {
                home
            };
            let n = self.view.sites(k, anchor, &mut sites);
            let mut selected = None;
            let mut best = i32::MAX;
            for &c in &sites[..n] {
                let p = point(Cell(c));
                if self.placement == Some((k, p)) && n > 1 {
                    continue;
                }
                let cost = economy::site_cost(k, p, home, self.ore, self.frontier.unwrap_or(home));
                if cost < best && self.view.foundation_known(k, p) {
                    selected = Some(p);
                    best = cost;
                }
            }
            if let Some(p) = selected {
                self.placement = Some((k, p));
                if self.submit(Order::place_ready_building(self.view.ty(k), cell(p))) {
                    event(
                        "SK place",
                        &[k as i32, p.x, p.y, self.place_failures as i32],
                    );
                }
            } else if self.place_failures.is_multiple_of(45) {
                event("SK blocked", &[k as i32, n as i32]);
            }
            self.place_failures = self.place_failures.saturating_add(1);
            return;
        }
        self.placement = None;
        self.place_failures = 0;
        if self.view.own(Prop::Factory_Building_Queued) == 0
            && let Some(k) = self
                .fund_pressure(roster, now)
                .or_else(|| self.battery_tech(roster))
                .or_else(|| self.specialist_tech(roster))
                .or_else(|| self.tech_plan(roster))
                .or_else(|| self.naval_plan(now, roster))
                .or_else(|| {
                    self.view.side.building(
                        roster.base,
                        now,
                        self.infantry_pressure,
                        self.attacks > 0,
                    )
                })
            && !(k == Kind::Factory
                && self.view.side == Faction::Yuri
                && ORE_FIRST > 0
                && !self.infantry_pressure
                && self.industry.is_none_or(|t| now - t < 240)
                && now < SCOUT_DEADLINE)
            && !(k == Kind::Factory
                && self.extra_wave()
                && now < PUSH_UNTIL
                && self.infantry_orders < self.rifles())
            && self.view.permitted(k)
            && self.submit(Order::queue_production(self.view.ty(k)))
        {
            event("SK build", &[k as i32]);
        }
    }

    fn train(&mut self, now: i32, roster: &Roster) {
        let base = roster.base;
        self.produce_ship(roster);
        if self.view.own(Prop::Factory_Infantry_Ready) != 0 {
            self.submit(Order::take_product(2));
        } else if base.barracks > 0
            && base.scouts == 0
            && self.scouts_trained < self.view.side.scout_limit()
            && !self.found_base
            && now >= self.next_scout
            && now - self.last_train > 180
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Scout)
            && self.submit(Order::queue_production(self.view.ty(Kind::Scout)))
        {
            self.last_train = now;
            self.scouts_trained += 1;
        } else if (self.extra_wave() || (self.view.side != Faction::Allied && FIRST_RAID > 0))
            && self.engineers.ordered < ENGINEERS
            && self.infantry_orders >= INFILTRATE
            && base.barracks > 0
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Engineer)
            && self.submit(Order::queue_production(self.view.ty(Kind::Engineer)))
        {
            self.engineers.ordered += 1;
            event(
                "SK engineer",
                &[self.engineers.ordered, self.infantry_orders],
            );
        } else if self.extra_wave()
            && self.specialists < SPECIALISTS
            && self.infantry_orders >= SPECIAL_AFTER
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Specialist)
            && self.submit(Order::queue_production(self.view.ty(Kind::Specialist)))
        {
            self.specialists += 1;
            event("SK specialist", &[self.specialists, self.infantry_orders]);
        } else if self.infantry_orders < self.rifles()
            && base.barracks > 0
            && (self.view.side != Faction::Yuri
                || base.refineries >= WAIT_MINES
                || now >= 5300
                || self.intel.imminent
                || self.infantry_orders < 7)
            && (self.infantry_orders < 60
                || roster.iter().filter(|u| u.kind == Kind::Rifle).count() < 60)
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Rifle)
            && self.submit(Order::queue_production(self.view.ty(Kind::Rifle)))
        {
            self.infantry_orders += 1;
        }
        if base.factories > 0 {
            self.queue_checks += 1;
            if self.view.own(Prop::Factory_Vehicle_Queued) == 0
                && self.view.own(Prop::Factory_Vehicle_Ready) == 0
            {
                self.production_idle += 1;
            }
        }
        if self.view.own(Prop::Factory_Vehicle_Ready) != 0 {
            self.submit(Order::take_product(3));
        } else if base.factories > 0 && self.view.own(Prop::Factory_Vehicle_Queued) == 0 {
            let k = if self.siege() {
                self.mixed_force(roster)
            } else if self.view.side != Faction::Allied
                && self.infantry_pressure
                && self.drone.ordered < DRONES
                && base.miners > 0
                && self.view.permitted(Kind::Drone)
            {
                Kind::Drone
            } else if self.air_opening() {
                let Some(choice) = self.air_production(roster) else {
                    return;
                };
                choice
            } else {
                self.view.side.vehicle(
                    base,
                    now,
                    self.infantry_pressure,
                    self.attacks > 0,
                    self.intel.imminent,
                )
            };
            if self.view.permitted(k)
                && self.submit(Order::queue_production(self.view.ty(k)))
                && k == Kind::Drone
            {
                self.drone.ordered += 1;
                event("SK drone", &[self.drone.ordered]);
            }
        }
    }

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
        if WHEEL > 0 && self.extra_wave() {
            use crate::route::Turn;
            self.approach.direct();
            match self.route.step(now, home, goal, seen, force.riflemen, idle) {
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
            event("SK breach", &[]);
        }
        if let Some((threat, economy)) = action.search
            && now % 300 == 4
        {
            event("SK search", &[i32::from(threat), i32::from(economy)]);
        }
        action.destination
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

    fn cover_fire(
        &mut self,
        now: i32,
        roster: &Roster,
        contacts: &[Contact],
        visible: &view::Sight,
    ) {
        use crate::volley::{Assignments, SHOOTERS, TARGETS};
        if self.view.side == Faction::Allied || !self.infantry_pressure || now % VOLLEY_FRAMES != 4
        {
            return;
        }
        let mut plan = Assignments::default();
        let mut assigned = [(Techno(0), TARGETS); SHOOTERS];
        let mut used = 0;
        let mut targets = 0u32;
        for o in roster
            .iter()
            .filter(|v| v.kind == Kind::Rifle)
            .take(SHOOTERS)
        {
            if let Some(i) = plan.pick(o.at, contacts) {
                targets |= 1 << i;
                assigned[used] = (o.actor, i);
                used += 1;
            }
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

    fn maneuver(&mut self, now: i32, roster: &Roster, home: Point) {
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
            if self.specialists > 0 {
                let mut n = 0;
                let mut rearm = 0;
                for s in roster.iter().filter(|u| u.kind == Kind::Specialist) {
                    n += 1;
                    rearm += i32::from(self.view.rearming(s));
                }
                event("SK cadre", &[n, rearm]);
            }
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

        self.bombard(now, roster, goal, &visible);
        self.escort(now, roster, goal, &visible);
        self.patrol(now, roster, goal, &visible);
        self.fly(now, roster, goal, &visible);
        self.navigate(now, roster, goal, &visible);
        self.infiltrate(now, roster, goal, &visible);
        self.check_line(now, roster);
        let deployable = self.view.side == Faction::Allied;
        let mut mobile = [Techno(0); 64];
        let mut nmobile = 0;
        let mut toggle = [Techno(0); 64];
        let mut ntoggle = 0;
        let mut crew = 0;
        let mut army = [Techno(0); 64];
        let mut n = 0;
        for o in roster
            .iter()
            .filter(|e| {
                matches!(
                    e.kind,
                    Kind::Tank | Kind::Support | Kind::Rifle | Kind::Specialist
                )
            })
            .take(64)
        {
            let in_bay = matches!(o.kind, Kind::Tank | Kind::Support)
                && roster
                    .iter()
                    .any(|f| f.kind == Kind::Factory && at_exit(o.at, f.at));
            if in_bay && now % 120 == 4 {
                event("SK in_bay", &[o.at.x, o.at.y, o.mission as i32]);
            }
            if o.kind == Kind::Rifle && !self.infantry_pressure {
                if deployable && now > 3300 && !self.view.deployed(o) && ntoggle < 64 {
                    toggle[ntoggle] = o.actor;
                    ntoggle += 1;
                }
                continue;
            }
            let deployed = deployable
                && matches!(o.kind, Kind::Rifle | Kind::Specialist)
                && self.view.deployed(o);
            if deployed {
                crew += 1;
            }
            let hold = deployable
                && match o.kind {
                    Kind::Rifle => self.line.deploy(now, o.at, contacts),
                    Kind::Specialist => contacts.iter().any(|v| {
                        !v.structure
                            && matches!(
                                v.kind,
                                Kind::Tank
                                    | Kind::Support
                                    | Kind::Miner
                                    | Kind::Aircraft
                                    | Kind::Drone
                                    | Kind::Mcv
                                    | Kind::Ship
                                    | Kind::Heavy
                            )
                            && v.at.distance2(o.at) <= 64
                    }),
                    _ => false,
                };
            if hold != deployed {
                toggle[ntoggle] = o.actor;
                ntoggle += 1;
            } else if !hold && !in_bay {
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
                    || (self.infantry_pressure && matches!(u.kind, Kind::Rifle | Kind::Specialist)))
                    && u.at.distance2(home) <= 144
            })
            .count();
        let prior = self.phase;
        self.phase = self.phase.step(self.engaged, n, nearby);
        if self.phase == Phase::Returning {
            self.engaged = false;
            if prior != self.phase {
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
        if self.infantry_pressure
            && self.infantry_orders > 0
            && self.infantry_orders < self.view.side.squad() as i32 + 4
            && n < self.view.side.squad()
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
            && self.submit(
                if (deployable || WALK > 0 || self.route.active())
                    && self.infantry_pressure
                    && matches!(order, Objective::Push(_))
                {
                    Order::move_to(&mobile[..nmobile], cell(destination))
                } else {
                    Order::attack_move(&mobile[..nmobile], cell(destination))
                },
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
        if !self.route.active() || FREE_FIRE > 0 {
            self.cover_fire(now, roster, contacts, &visible);
        }
        if CHARGE > 0 && self.view.side != Faction::Allied && !self.infantry_pressure {
            let mut taken = 0;
            let mut moving = 0;
            for u in roster.iter().filter(|u| u.kind == Kind::Tank).take(12) {
                if let Some(p) = crate::charge::pass(u.at, goal, contacts, &mut taken, CHARGE) {
                    if now % DRIVE == 4 || self.last_move == now {
                        self.submit(Order::move_to(&[u.actor], cell(p)));
                    }
                    moving += 1;
                }
            }
            if moving > 0 {
                if now % 120 == 4 {
                    event("SK pass", &[moving]);
                }
                return;
            }
        }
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

// The engine owns a single-threaded wasm32 instance and never re-enters a
// callback. No reference to the player survives a callback or leaves the module.
static mut PLAYER: Option<Player> = None;
fn start() {
    let player = View::open().map(Player::new);
    if player.is_some() {
        event("SK standard", &[]);
    } else {
        event("SK inactive", &[]);
    }
    // SAFETY: start is serialized before frame callbacks, see above.
    unsafe {
        PLAYER = player;
    }
}
fn tick() {
    // SAFETY: a single frame callback has exclusive access for its duration.
    let slot = unsafe { &mut *core::ptr::addr_of_mut!(PLAYER) };
    if let Some(p) = slot {
        p.plan(frame());
    }
}
vera20k_sdk::on_scenario_start!(start);
vera20k_sdk::on_frame!(tick);
