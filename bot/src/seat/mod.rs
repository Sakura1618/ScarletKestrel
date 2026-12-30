//! Serialized Wasm callbacks. State is private to one module instance.
mod log;
mod tuning;
use tuning::*;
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
    flank: Option<(Point, i32)>,
    bypassed: bool,
    breached: bool,
    marshalled: bool,
    dry: i32,
    routs: i32,
    staging: Option<Point>,
    waiting: i32,
    combined: bool,
    core_seen: i32,
    creep_until: i32,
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
            flank: None,
            bypassed: false,
            breached: false,
            marshalled: false,
            dry: 0,
            routs: 0,
            staging: None,
            waiting: 0,
            combined: false,
            core_seen: -1,
            creep_until: 0,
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
        let defense=STORM>0 && self.view.own(Prop::Factory_Defense_Ready)!=0;
        if defense || self.view.own(Prop::Factory_Building_Ready) != 0 {
            let k = self.view.kind(self.view.own(if defense {Prop::Factory_Defense_Type} else {Prop::Factory_Building_Type}));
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
        let b=roster.base;
        let mut next=b.building();
        if (TECH>0 || STORM>0) && !self.infantry_pressure && self.routs>=2 && b.miners>=2 && b.factories>0 && b.labs==0 {
            if b.air==0 && self.view.permitted(Kind::Air) {
                next=Some(if b.reserve<50 {Kind::Power}else{Kind::Air});
            } else if b.air>0 && self.view.permitted(Kind::Lab) {
                next=Some(if b.reserve<100 {Kind::Power}else{Kind::Lab});
            }
        }
        if STORM>0 && !self.infantry_pressure && self.routs>=2 && b.labs>0 && b.weather==0 && b.miners>=2 && self.view.permitted(Kind::Weather) {
            next=Some(if b.reserve<200 {Kind::Power}else{Kind::Weather});
        }
        if self.view.own(Prop::Factory_Building_Queued) == 0
            && let Some(k) = next
            && (k!=Kind::Weather || self.view.own(Prop::Factory_Defense_Queued)==0 && frame()%60==0)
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
            if STORM==2 && self.routs>=2 && base.weather==0 && base.cash<2500 && base.miners>=2 && !self.intel.imminent && now<26000 {return;}
            let mut k = base.vehicle(self.intel.imminent);
            if TECH>0 && base.labs>0 && base.miners>1 {
                let spec= match TECH {
                    1=>Kind::Prism,
                    2=>Kind::Mirage,
                    3=>if base.prisms<=base.mirages {Kind::Prism}else{Kind::Mirage},
                    _=>if base.tanks>base.prisms {Kind::Prism}else{Kind::Tank}
                };
                if self.view.permitted(spec) {
                   k=spec;
                   event("SK tech",&[k as i32,base.tanks,base.prisms,base.mirages]);
                }
            }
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
        if contacts.iter().any(|c|c.structure && c.priority>=5 && c.at.distance2(goal)<=225) {
            self.core_seen=now;
        }
        // Diagnostic build only. No recorded handles or spectator state.
        if now >= 1800 && now % (if now < 6000 { 60 } else { 600 }) == 16 {
            let aim = self.intel.clue().unwrap_or(goal);
            event("SK trace", &[home.x, home.y, goal.x, goal.y, aim.x, aim.y]);
            let mut packed = [0; 64];
            let mut size = 0;
            for u in roster
                .iter()
                .filter(|u| matches!(u.kind, Kind::Gi | Kind::Tank | Kind::Ifv | Kind::Dog|Kind::Prism|Kind::Mirage))
                .take(64)
            {
                let mode = if u.kind == Kind::Gi && self.view.deployed(u) {
                    50
                } else {
                    u.mission as i32
                };
                packed[size] = (u.kind as i32 * 100 + mode) * 1000000 + u.at.x * 1000 + u.at.y;
                size += 1;
            }
            for chunk in packed[..size].chunks(6) {
                event("SK own", chunk);
            }
            for (i, v) in visible.live[..visible.n].iter().enumerate() {
                packed[i] = (v.kind as i32 * 100 + i32::from(v.contact.structure)) * 1000000
                    + v.contact.at.x * 1000
                    + v.contact.at.y;
            }
            for chunk in packed[..visible.n].chunks(6) {
                event("SK seen", chunk);
            }
        }
        if STORM>0 && roster.base.weather>0 && now%120==4 &&
            let Some(storm)=self.view.charged_storm() {
            let mut best=None;
            for t in contacts.iter().filter(|c|c.structure).take(24) {
                if roster.iter().any(|u|u.at.distance2(t.at)<100) {continue;}
                let value:i32=contacts.iter().filter(|c|c.at.distance2(t.at)<=36)
                    .map(|c|if c.structure {c.priority} else {2}).sum();
                if best.is_none_or(|row|(-value,t.at)<row) {best=Some((-value,t.at));}
            }
            if let Some((cost,at))=best && self.submit(Order::launch_super_weapon(storm,cell(at))) {
                event("SK storm",&[at.x,at.y,-cost]);
            }
        }
        let riflemen = visible.live[..visible.n]
            .iter()
            .filter(|v| v.kind == Kind::Gi)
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
                counts[match v.kind {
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

        if DRILL>0 && self.infantry_pressure && self.engaged && now>=self.creep_until {
            let mut held=0;
            let mut firing=0;
            for u in roster.iter().filter(|u|u.kind==Kind::Gi && self.view.deployed(u)) {
                held+=1;
                if self.view.rearming(u) {firing+=1;}
            }
            if held>=4 && firing*5<=held && (SILENCE!=1 || firing==0) {
                self.dry+=12;
                if self.dry>=DRILL && (SILENCE!=2 || firing==0) {
                    self.dry=0;
                    self.creep_until=now+STEP;
                    self.last_move=now-REORDER;
                    event("SK advance",&[held,firing]);
                }
            } else {
                self.dry=0;
            }
        }
        let mut volunteers=if self.routs>=2 && !self.infantry_pressure {RELIEF} else {0};
        let mut mobile = [Techno(0); 64];
        let mut nmobile = 0;
        let mut toggle = [Techno(0); 64];
        let mut ntoggle = 0;
        let mut crew = 0;
        let mut army = [Techno(0); 64];
        let mut n = 0;
        for o in roster
            .iter()
            .filter(|e| matches!(e.kind, Kind::Tank | Kind::Ifv | Kind::Gi|Kind::Prism|Kind::Mirage))
            .take(64)
        {
            let in_bay = EXIT > 0
                && matches!(o.kind, Kind::Tank | Kind::Ifv|Kind::Prism|Kind::Mirage)
                && roster
                    .iter()
                    .any(|u| u.kind == Kind::Factory && u.at.shift(2, 1) == o.at);
            if in_bay && now % 120 == 4 {
                event("SK in_bay", &[o.at.x, o.at.y, o.mission as i32]);
            }
            if in_bay && EXIT >= 2 {
                continue;
            }
            if o.kind == Kind::Gi && !self.infantry_pressure && volunteers>0 {
                volunteers-=1;
            } else if o.kind == Kind::Gi && !self.infantry_pressure {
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
            let hold = o.kind == Kind::Gi
                && contacts
                    .iter()
                    .any(|c| (!c.structure || now>=self.creep_until) && c.at.distance2(o.at) <= if c.structure && c.priority==4 { OUTPOST2 } else if !c.structure && c.priority>=6 { ARMOR_RADIUS2 } else { DEPLOY_RADIUS2 });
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
                (matches!(u.kind, Kind::Tank | Kind::Ifv|Kind::Prism|Kind::Mirage)
                    && (EXIT < 2
                        || !roster
                            .iter()
                            .any(|f| f.kind == Kind::Factory && f.at.shift(2, 1) == u.at))
                    || (self.infantry_pressure && u.kind == Kind::Gi))
                    && u.at.distance2(home) <= 144
            })
            .count();
        let prior = self.phase;
        let wave = if !self.infantry_pressure && self.routs >= 2 {
            REFIT
        } else {
            5
        };
        self.phase = self.phase.step_to(self.engaged, n, nearby, wave);
        if self.phase == Phase::Returning {
            self.engaged = false;
            if prior != self.phase {
                self.routs += 1;
                self.waiting=0;
                self.combined=false;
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
        if !self.infantry_pressure && self.attacks==0 && n < ARMOR && !self.intel.imminent { return; }
        if wave > 5 && !self.engaged && n < wave && !self.intel.imminent {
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
        let mut order = self.intel.objective(home, goal, n, self.engaged, contacts);
        // Bypass an observed forward structure covering the direct approach.
        if self.infantry_pressure && matches!(order, Objective::Push(_)) {
            if self.flank.is_none() && !self.bypassed && self.attacks < 7 {
                let (dx, dy) = (goal.x - home.x, goal.y - home.y);
                let len = home.distance2(goal).isqrt().max(1);
                if let Some(hazard) = contacts
                    .iter()
                    .filter(|c| {
                        c.structure
                            && c.priority == 4
                            && (goal.x - c.at.x) * dx + (goal.y - c.at.y) * dy > 10 * len
                            && c.at.distance2(home) < len * len
                            && ((c.at.x - home.x) * dy - (c.at.y - home.y) * dx).abs() <= BAND * len
                    })
                    .min_by_key(|c| (c.at.distance2(home), c.at))
                {
                    let side = if (hazard.at.x - home.x) * dy - (hazard.at.y - home.y) * dx >= 0 {
                        1
                    } else {
                        -1
                    };
                    let sign = if SIDE == 0 {
                        side
                    } else if SIDE == 1 {
                        1
                    } else {
                        -1
                    };
                    // When power or production is visible off the direct line, avoid
                    // crossing its defended center from the other side.
                    let exposed=contacts.iter().any(|c| c.structure && matches!(c.priority,5|6)
                        && (c.at.y-goal.y)*dx-(c.at.x-goal.x)*dy >= 3*len);
                    let (sign,width,back)=if TURN>0 && exposed {
                        (1,TURN,DEPTH)
                    } else { (sign,WIDTH,BACK-DEEP) };
                    let bend = goal.shift(
                        (-dx * back - sign * dy * width) / len,
                        (-dy * back + sign * dx * width) / len,
                    );
                    if bend.x > 0 && bend.y > 0 {
                        self.flank = Some((bend, now));
                        event(
                            "SK flank",
                            &[bend.x, bend.y, hazard.at.x, hazard.at.y, sign],
                        );
                    }
                }
            }
            if let Some((bend, t)) = self.flank {
                let reached = roster
                    .iter()
                    .filter(|u| u.kind == Kind::Gi && u.at.distance2(bend) <= 49)
                    .count();
                let idle = roster
                    .iter()
                    .filter(|u| {
                        u.kind == Kind::Gi
                            && u.mission == Mission::Guard as i64
                            && u.at.distance2(home) < 400
                    })
                    .count();
                let fortified=TURNBACK>0 && contacts.iter().any(|c|c.structure && c.priority==4 && c.at.distance2(bend)<=64);
                let blocked = now - t >= 120 && idle * 2 >= n || fortified;
                if blocked || reached >= QUORUM || now - t >= 2400 {
                    self.flank = None;
                    self.bypassed = true;
                    if fortified {
                        event("SK diverted",&[now-t,reached as i32]);
                        if TURNBACK==2 {self.last_move=now-REORDER;}
                        if TURNBACK==3 {self.last_move=now;}
                    }
                    event("SK turned", &[reached as i32, now - t, idle as i32]);
                } else {
                    order = Objective::Push(bend);
                    if ARC>0 && !self.marshalled {
                        let dx=goal.x-home.x;
                        let dy=goal.y-home.y;
                        let len=home.distance2(goal).isqrt().max(1);
                        let gate=home.shift(dx*LEG/100+dy*ARC/len,dy*LEG/100-dx*ARC/len);
                        let assembled=roster.iter().filter(|u|u.kind==Kind::Gi && u.at.distance2(gate)<=36).count();
                        if assembled>=JOIN || now-t>home.distance2(gate).isqrt()*30+240 || gate.x<1 || gate.y<1 {
                            self.marshalled=true;
                            event("SK gate",&[gate.x,gate.y,assembled as i32,now-t]);
                        } else {
                            order=Objective::Push(gate);
                        }
                    }
                }
            }
            if self.bypassed && self.intel.clue().is_some_and(|p| p.distance2(goal) > 100) {
                order = Objective::Push(goal);
            }
        }
        if CLEAN>0 && self.infantry_pressure && self.engaged && self.found_base
            && matches!(order, Objective::Push(_)) {
            if !self.breached && roster.iter().filter(|u|u.kind==Kind::Gi && u.at.distance2(goal)<=144).count()>=3 {
                self.breached=true;
                event("SK breach",&[]);
            }
            if self.breached {
                let buildings=contacts.iter().any(|v|v.structure);
                if buildings {
                    if RETURN==4 && self.core_seen>=0 && now-self.core_seen>=SECURE || RETURN==0 || RETURN==2 && roster.iter().filter(|u|u.kind==Kind::Gi && u.at.distance2(goal)<=25).count()>=3
                       || RETURN==3 && !contacts.iter().any(|c|c.structure && c.at.distance2(goal)<144) {
                        order=Objective::Push(self.intel.clue().unwrap_or(goal));
                    }
                } else {
                    let see=visible.live[..visible.n].iter();
                    let threat=see.clone().filter(|v|v.contact.at.distance2(home)<900)
                        .min_by_key(|v|(v.contact.at.distance2(home),v.contact.at));
                    let economic=see.filter(|v|matches!(v.kind,Kind::Miner|Kind::Mcv))
                        .min_by_key(|v|(v.contact.at.distance2(goal),v.contact.at));
                    let target = if CLEAN==1 {threat.or(economic)} else {economic.or(threat)};
                    if let Some(v)=target {
                        order=Objective::Push(v.contact.at);
                    } else {
                        let (x,y)=[(0,1),(1,0),(0,-1),(-1,0)][((now/540)%4) as usize];
                        let at=goal.shift(x*14,y*14);
                        if at.x>0 && at.y>0 {order=Objective::Push(at);}
                    }
                    if now%300==4 {event("SK search",&[i32::from(threat.is_some()),i32::from(economic.is_some())]);}
                }
            }
        }
        if RAID>0 && !self.infantry_pressure && self.routs>=2 && matches!(order,Objective::Push(_)) {
            let target=match RAID {
                1=>Kind::Yard,2=>Kind::Power,3=>Kind::Refinery,4=>Kind::Miner,
                _=>Kind::Barracks,
            };
            if let Some(v)=visible.live[..visible.n].iter().filter(|v|v.kind==target)
                .min_by_key(|v|(v.contact.at.distance2(home),v.contact.at)) {
                order=Objective::Push(v.contact.at);
                if now%240==4 {event("SK raid",&[target as i32,self.routs]);}
            }
        }
        if FRONT>0 && !self.infantry_pressure && matches!(order,Objective::Push(_)) {
            if self.routs<2 {
                if let Some(u)=roster.iter().filter(|o|o.kind==Kind::Tank && o.at.distance2(home)>225)
                    .min_by_key(|o|((o.at.distance2(goal)-FRONT*FRONT).abs(),o.at))
                    && self.staging.is_none_or(|p| (u.at.distance2(goal)-FRONT*FRONT).abs()<(p.distance2(goal)-FRONT*FRONT).abs()) {
                    self.staging=Some(u.at);
                }
            } else if let Some(p)=self.staging && !self.combined {
                if self.waiting==0 {self.waiting=now;}
                let close=roster.iter().filter(|o|matches!(o.kind,Kind::Tank|Kind::Ifv) && o.at.distance2(p)<=36).count();
                if close>=MASS || now-self.waiting>=1680 {
                    self.combined=true;
                    self.last_move=now-REORDER;
                    event("SK joined",&[self.routs,close as i32,p.x,p.y,now-self.waiting]);
                } else {order=Objective::Push(p);}
            }
        }
        let destination = match order {
            Objective::Wait => return,
            Objective::Intercept(p) => p,
            Objective::Push(p) => p,
        };
        let elapsed = now - self.last_move;
        if COMMIT>0 && !self.infantry_pressure && self.routs>=2 && matches!(order,Objective::Push(_))
            && let Some(v)=visible.live[..visible.n].iter()
               .filter(|v| v.contact.structure || (COMMIT==3 && matches!(v.kind, Kind::Tank|Kind::Ifv)) || (COMMIT==4 && v.kind==Kind::Miner))
               .min_by_key(|v| {
                   let value=match v.kind {
                       Kind::Yard if COMMIT==1=>20, Kind::Power if COMMIT==2=>20,
                       Kind::Miner|Kind::Tank|Kind::Ifv=>20,
                       _=>v.contact.priority
                   };
                   (-value,v.contact.at.distance2(home),v.contact.at)
               })
        {
            if (elapsed>=120 || self.last_order!=Objective::Push(v.contact.at) && elapsed>=36)
                && nmobile>0 && self.view.visible_enemy(v.target)
                && self.submit(Order::attack(&mobile[..nmobile],v.target)) {
                self.last_move=now;self.last_order=Objective::Push(v.contact.at);
                self.engaged=true;
                self.attacks+=1;
                event("SK siege",&[nmobile as i32,v.kind as i32,v.contact.at.x,v.contact.at.y]);
            }
            return;
        }
        if (elapsed >= REORDER || order != self.last_order && elapsed >= REDIRECT || now < self.creep_until && elapsed>=RESUME)
            && nmobile > 0
            && self.submit(
                if self.infantry_pressure && matches!(order, Objective::Push(_)) {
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
                        -if FOCUS==1 && matches!(v.kind,Kind::Tank|Kind::Ifv) {16} else if FOCUS==2 && matches!(v.kind,Kind::Yard|Kind::Power|Kind::Refinery) {17} else {v.contact.priority},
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
