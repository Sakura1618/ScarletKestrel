//! Serialized Wasm callbacks. State is private to one module instance.
mod log;
use crate::assault::{Approach, Force, Line, armor_priority, at_exit};
use crate::tuning::*;
mod view;

use self::log::event;
use self::view::{MAX_SEEN, Roster, View, cell, point};
use crate::economy::{self, Kind};
use crate::regroup::Phase;
use crate::strategy::{Contact, Intel, Objective, Point};
use vera20k_sdk::prelude::*;

struct Player {
    view: View,
    home: Option<Point>,
    frontier: Option<Point>,
    ore: Option<Point>,
    intel: Intel,
    last_deploy: i32,
    placement: Option<(Kind, Point)>,
    place_failures: u32,
    next_scout: i32,
    dispatched: bool,
    scouts_trained: i32,
    infantry_orders: i32,
    infantry_pressure: bool,
    travelled: bool,
    scout_contact: bool,
    intercepts: i32,
    production_idle: i32,
    queue_checks: i32,
    last_move: i32,
    last_order: Objective,
    engaged: bool,
    phase: Phase,
    routs: usize,
    flank_started: i32,
    detour: Option<Point>,
    line: Line,
    approach: Approach,
    recall: i32,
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
            intel: Intel::default(),
            last_deploy: -90,
            placement: None,
            place_failures: 0,
            next_scout: 0,
            dispatched: false,
            scouts_trained: 0,
            infantry_orders: 0,
            infantry_pressure: false,
            travelled: false,
            scout_contact: false,
            intercepts: 0,
            production_idle: 0,
            queue_checks: 0,
            last_move: -500,
            last_order: Objective::Wait,
            engaged: false,
            phase: Phase::Normal,
            routs: 0,
            flank_started: 0,
            detour: None,
            line: Line::default(),
            approach: Approach::default(),
            recall: -300,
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
        let roster = self.view.roster();
        if self.home.is_none() {
            let Some(anchor) = roster.get(Kind::Mcv).or_else(|| roster.get(Kind::Yard)) else {
                return;
            };
            self.home = Some(anchor.at);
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
                if let Some(yard) = roster.get(Kind::Yard) {
                    self.construct(&roster, yard.at);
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
        if self.ore.is_none_or(|p| !self.view.known_ore(p)) {
            self.ore = self.view.ore(home);
        }
        if let Some(p) = self.ore
            && now - self.last_mining >= 90
        {
            for m in roster.iter().filter(|e| e.kind == Kind::Miner) {
                if (m.mission == Mission::Guard as i64 || m.mission == Mission::Sleep as i64)
                    && self.submit(Order::harvest(&[m.actor], cell(p)))
                {
                    self.last_mining = now;
                    event("SK harvest", &[]);
                }
            }
        }
    }

    fn construct(&mut self, roster: &Roster, home: Point) {
        if self.view.own(Prop::Factory_Building_Ready) != 0 {
            let k = self.view.kind(self.view.own(Prop::Factory_Building_Type));
            if k == Kind::Other {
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
            && let Some(k) = roster.base.building()
            && self.view.permitted(k)
            && self.submit(Order::queue_production(self.view.ty(k)))
        {
            event("SK build", &[k as i32]);
        }
    }

    fn train(&mut self, now: i32, roster: &Roster) {
        let base = roster.base;
        if self.view.own(Prop::Factory_Infantry_Ready) != 0 {
            self.submit(Order::take_product(2));
        } else if base.barracks > 0
            && base.dogs == 0
            && self.scouts_trained < 3
            && !self.found_base
            && now >= self.next_scout
            && now - self.last_train > 180
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Dog)
            && self.submit(Order::queue_production(self.view.ty(Kind::Dog)))
        {
            self.last_train = now;
            self.scouts_trained += 1;
        } else if self.infantry_orders
            < if self.infantry_pressure {
                WAVE_LIMIT
            } else {
                RESERVE
            }
            && base.barracks > 0
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Gi)
            && self.submit(Order::queue_production(self.view.ty(Kind::Gi)))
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
            let k = base.vehicle(self.intel.imminent);
            if self.view.permitted(k) {
                self.submit(Order::queue_production(self.view.ty(k)));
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
        for u in roster.iter().filter(|u| u.kind == Kind::Gi) {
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
        if !self.infantry_pressure || !self.engaged || self.line.advancing(now) {
            return;
        }
        let mut held = 0;
        let mut reloading = 0;
        for u in roster
            .iter()
            .filter(|u| u.kind == Kind::Gi && self.view.deployed(u))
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
        self.approach.observe(now, goal, contacts);
        let riflemen = visible.live[..visible.n]
            .iter()
            .filter(|v| v.contact.kind == Kind::Gi)
            .count();
        if !self.infantry_pressure
            && riflemen >= CONTACTS
            && roster.base.factories == 0
            && self.attacks == 0
            && now <= 3300
        {
            self.infantry_pressure = true;
            event(
                "SK line",
                &[riflemen as i32, self.infantry_orders, roster.base.cash],
            );
        }
        if now % 120 == 4 && now <= 6000 {
            let mut counts = [0; 6];
            for v in &visible.live[..visible.n] {
                counts[match v.contact.kind {
                    Kind::Gi => 0,
                    Kind::Dog => 1,
                    Kind::Barracks => 2,
                    Kind::Factory => 3,
                    Kind::Tank | Kind::Ifv => 4,
                    _ => 5,
                }] += 1;
            }
            event("SK recon", &counts);
        }
        if !self.contacted && !contacts.is_empty() {
            self.contacted = true;
            event(
                "SK contact",
                &[
                    roster.base.tanks,
                    roster.base.dogs,
                    visible.n as i32,
                    roster.base.cash,
                ],
            );
        }
        if !self.found_base && self.intel.clue().is_some() {
            self.found_base = true;
            event(
                "SK found_base",
                &[roster.base.tanks, roster.base.dogs, visible.n as i32],
            );
        }
        if let Some(dog) = roster.get(Kind::Dog) {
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

        self.check_line(now, roster);
        let mut mobile = [Techno(0); 64];
        let mut nmobile = 0;
        let mut toggle = [Techno(0); 64];
        let mut ntoggle = 0;
        let mut crew = 0;
        let mut army = [Techno(0); 64];
        let mut n = 0;
        for o in roster
            .iter()
            .filter(|e| matches!(e.kind, Kind::Tank | Kind::Ifv | Kind::Gi))
            .take(64)
        {
            let in_bay = matches!(o.kind, Kind::Tank | Kind::Ifv)
                && roster
                    .iter()
                    .any(|f| f.kind == Kind::Factory && at_exit(o.at, f.at));
            if in_bay && now % 120 == 4 {
                event("SK in_bay", &[o.at.x, o.at.y, o.mission as i32]);
            }
            if o.kind == Kind::Gi && !self.infantry_pressure {
                if now > 3300 && !self.view.deployed(o) && ntoggle < 64 {
                    toggle[ntoggle] = o.actor;
                    ntoggle += 1;
                }
                continue;
            }
            let deployed = o.kind == Kind::Gi && self.view.deployed(o);
            if deployed {
                crew += 1;
            }
            let hold = o.kind == Kind::Gi && self.line.deploy(now, o.at, contacts);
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
                (matches!(u.kind, Kind::Tank | Kind::Ifv)
                    || (self.infantry_pressure && u.kind == Kind::Gi))
                    && u.at.distance2(home) <= 144
            })
            .count();
        let prior = self.phase;
        let reduced = !self.infantry_pressure && self.routs >= LOSS_LIMIT;
        let keep_pressure = reduced
            && (PRESS == 1
                || PRESS == 2 && n >= 2
                || PRESS == 3
                    && contacts
                        .iter()
                        .filter(|c| matches!(c.kind, Kind::Ifv | Kind::Tank))
                        .count()
                        <= 2);
        self.phase = self.phase.step(self.engaged && !keep_pressure, n, nearby);
        if self.phase == Phase::Returning {
            self.engaged = false;
            if prior != self.phase {
                self.routs += 1;
                self.flank_started = 0;
                self.detour = None;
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
            && self.infantry_orders < FIRST_GROUP as i32 + 4
            && n < FIRST_GROUP
            && !self.engaged
            && !self.intel.imminent
        {
            return;
        }
        if !self.infantry_pressure && self.attacks == 0 && n < ARMOR && !self.intel.imminent {
            return;
        }
        let early_force = !self.infantry_pressure && self.attacks == 0 && n >= ARMOR && ARMOR < 5;
        let mut order = self.intel.objective(
            home,
            goal,
            if early_force { n.max(5) } else { n },
            self.engaged,
            contacts,
        );
        if self.infantry_pressure
            && let Objective::Push(p) = order
        {
            order = Objective::Push(self.assault_order(now, roster, home, contacts, n, p));
        }
        let mut driving = false;
        if OFFSET > 0
            && !self.infantry_pressure
            && self.routs >= LOSS_LIMIT
            && let Objective::Push(p) = order
        {
            let (dx, dy) = (goal.x - home.x, goal.y - home.y);
            let length = goal.distance2(home).isqrt().max(1);
            let side = if OPPOSITE == 0 { 1 } else { -1 };
            if self.flank_started == 0 {
                self.flank_started = now;
                self.detour =
                    Some(p.shift(-side * dy * OFFSET / length, side * dx * OFFSET / length));
            }
            if let Some(at) = self.detour {
                let reached = roster
                    .iter()
                    .filter(|u| u.kind == Kind::Tank && u.at.distance2(at) <= 36)
                    .count();
                if reached >= 3 || now - self.flank_started >= 1380 || at.x <= 0 || at.y <= 0 {
                    self.detour = None;
                    event(
                        "SK arc",
                        &[at.x, at.y, reached as i32, now - self.flank_started],
                    );
                } else {
                    order = Objective::Push(at);
                    driving = true;
                }
            }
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
                if (self.infantry_pressure || driving) && matches!(order, Objective::Push(_)) {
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
        // Short range fire control. The target token is never kept across frames.
        if !driving && now - self.last_focus >= 36 {
            self.last_focus = now;
            let mut group = [Techno(0); 16];
            let lead = roster
                .iter()
                .filter(|o| o.kind == Kind::Tank)
                .min_by_key(|o| o.at.distance2(destination));
            let Some(lead) = lead else { return };
            let counter = !self.infantry_pressure && self.routs >= LOSS_LIMIT && COUNTER > 0;
            let enemy = visible.live[..visible.n]
                .iter()
                .filter(|v| {
                    v.contact.at.distance2(lead.at)
                        <= if counter && v.contact.kind == Kind::Guardian {
                            COUNTER * COUNTER
                        } else {
                            36
                        }
                })
                .min_by_key(|v| {
                    (
                        -if counter && v.contact.kind == Kind::Guardian {
                            25
                        } else {
                            armor_priority(v.contact)
                        },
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
                    .filter(|o| {
                        o.kind == Kind::Tank
                            && o.at.distance2(v.contact.at)
                                <= if counter && v.contact.kind == Kind::Guardian {
                                    225
                                } else {
                                    42
                                }
                    })
                    .take(16)
                {
                    group[count] = o.actor;
                    count += 1;
                }
                if count > 0
                    && self.submit(Order::attack(&group[..count], v.target))
                    && (self.attacks < 4 || counter && v.contact.kind == Kind::Guardian)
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
