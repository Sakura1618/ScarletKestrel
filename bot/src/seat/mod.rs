//! Serialized Wasm callbacks. State is private to one module instance.
mod log;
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
    travelled: bool,
    scout_contact: bool,
    intercepts: i32,
    production_idle: i32,
    queue_checks: i32,
    last_move: i32,
    air_alert_until: i32,
    last_order: Objective,
    engaged: bool,
    phase: Phase,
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
            travelled: false,
            scout_contact: false,
            intercepts: 0,
            production_idle: 0,
            queue_checks: 0,
            last_move: -500,
            air_alert_until: 0,
            last_order: Objective::Wait,
            engaged: false,
            phase: Phase::Normal,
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
            let k = if now < self.air_alert_until && base.miners >= 2 && base.ifvs < 4 {
                Kind::Ifv
            } else {
                base.vehicle(self.intel.imminent)
            };
            if self.view.permitted(k) {
                self.submit(Order::queue_production(self.view.ty(k)));
            }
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
        if visible.live[..visible.n]
            .iter()
            .any(|v| matches!(v.kind, Kind::Orca | Kind::Jet))
        {
            if self.air_alert_until <= now {
                event("SK air_alert", &[]);
            }
            self.air_alert_until = now + 1500;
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

        if now % 300 == 4 {
            let mut special = [0; 6];
            for v in &visible.live[..visible.n] {
                match v.kind {
                    Kind::Prism => special[0] += 1,
                    Kind::Mirage => special[1] += 1,
                    Kind::Fort => special[2] += 1,
                    Kind::Orca => special[3] += 1,
                    Kind::Miner => special[4] += 1,
                    Kind::Seal => special[5] += 1,
                    _ => {}
                }
            }
            event("SK visible", &special);
            let mut types = [0; 6];
            for v in &visible.live[..visible.n] {
                if v.contact.structure {
                    continue;
                }
                types[match v.kind {
                    Kind::Gi => 0,
                    Kind::Guardian => 1,
                    Kind::Tank => 2,
                    Kind::Ifv => 3,
                    Kind::Jet => 4,
                    _ => 5,
                }] += 1;
            }
            event("SK seen", &types);
            event(
                "SK tech",
                &[
                    roster.base.air,
                    roster.base.labs,
                    roster.base.prisms,
                    roster.base.mirages,
                ],
            );
            let guards = roster
                .iter()
                .filter(|o| matches!(o.kind, Kind::Gi | Kind::Guardian))
                .count();
            let nearest = contacts
                .iter()
                .filter(|v| !v.structure)
                .map(|v| v.at.distance2(home))
                .min()
                .unwrap_or(-1);
            event("SK defense", &[guards as i32, nearest, roster.base.tanks]);
        }
        if now % 60 == 4
            && roster.base.air > 0
            && let Some(sw) = self.view.paradrop()
        {
            let target = self.view.rally(home, goal);
            if self.submit(Order::launch_super_weapon(sw, cell(target))) {
                event("SK para", &[]);
            }
        }
        if now % 60 == 4 {
            let mut gunners = [Techno(0); 32];
            let mut count = 0;
            for o in roster
                .iter()
                .filter(|o| matches!(o.kind, Kind::Gi | Kind::Guardian))
                .take(32)
            {
                if !self.view.deployed(o) {
                    gunners[count] = o.actor;
                    count += 1;
                }
            }
            if count > 0 {
                self.submit(Order::toggle_infantry_deploy(&gunners[..count]));
            }
        }
        let mut army = [Techno(0); 64];
        let mut n = 0;
        for o in roster
            .iter()
            .filter(|e| matches!(e.kind, Kind::Tank | Kind::Ifv | Kind::Prism | Kind::Mirage))
            .take(64)
        {
            army[n] = o.actor;
            n += 1;
        }
        let nearby = roster
            .iter()
            .filter(|u| {
                matches!(u.kind, Kind::Tank | Kind::Ifv | Kind::Prism | Kind::Mirage)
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
        if roster.base.labs > 0 && !self.engaged && !self.intel.imminent && n < 9 {
            return;
        }
        let order = self.intel.objective(home, goal, n, self.engaged, contacts);
        let destination = match order {
            Objective::Wait => return,
            Objective::Intercept(p) => p,
            Objective::Push(p) => p,
        };
        let elapsed = now - self.last_move;
        if (elapsed >= 135 || order != self.last_order && elapsed >= 60)
            && self.submit(Order::attack_move(&army[..n], cell(destination)))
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
        // Use ordinary movement through a visible line of crushable infantry.
        // Never inspect a unit after it has left the current sight page.
        if now - self.last_focus >= 24 {
            let mut through = 0;
            for tank in roster.iter().filter(|o| o.kind == Kind::Tank).take(18) {
                let victim = visible.live[..visible.n]
                    .iter()
                    .filter(|v| {
                        matches!(v.kind, Kind::Gi | Kind::Seal | Kind::Engineer)
                            && tank.at.distance2(v.contact.at) <= 64
                    })
                    .min_by_key(|v| (tank.at.distance2(v.contact.at), v.contact.at));
                if let Some(v) = victim {
                    let p = v.contact.at;
                    let q = p.shift((p.x - tank.at.x).signum(), (p.y - tank.at.y).signum());
                    if self.submit(Order::move_to(&[tank.actor], cell(q))) {
                        through += 1;
                    }
                }
            }
            if through > 0 {
                self.last_focus = now;
                if now % 120 == 4 {
                    event("SK cross", &[through]);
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
                        -v.contact.priority,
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
