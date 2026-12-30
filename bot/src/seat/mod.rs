//! Serialized Wasm callbacks. State is private to one module instance.
mod army;
mod engineers;
mod escort;
mod expansion;
mod fort;
mod log;
mod logistics;
mod navy;
mod occupy;
mod shelters;
mod support;
mod technology;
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
    screen: escort::Screen,
    engineers: engineers::Detachment,
    late: technology::Industry,
    scouts_trained: i32,
    navy: navy::Fleet,
    infantry_orders: i32,
    infantry_pressure: bool,
    foreign_line: bool,
    urban: bool,
    response: crate::response::Response,
    anti_foot: support::Team,
    travelled: bool,
    scout_contact: bool,
    intercepts: i32,
    production_idle: i32,
    queue_checks: i32,
    last_move: i32,
    last_order: Objective,
    engaged: bool,
    fallbacks: i32,
    guard: fort::Defense,
    quarters: occupy::Quarters,
    phase: Phase,
    line: Line,
    approach: Approach,
    route: crate::route::Route,
    muster: crate::route::Muster,
    entry: Option<i32>,
    cleanup: crate::finish::Finish,
    breached: bool,
    recall: i32,
    industry: Option<i32>,
    armored_industry: Option<i32>,
    combined: bool,
    supply_lock: bool,
    replanned: bool,
    retired_yard: bool,
    oil: expansion::Expansion,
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
            screen: escort::Screen::default(),
            engineers: engineers::Detachment::default(),
            late: technology::Industry::default(),
            scouts_trained: 0,
            navy: navy::Fleet::default(),
            infantry_orders: 0,
            infantry_pressure: false,
            foreign_line: false,
            urban: false,
            response: crate::response::Response::default(),
            anti_foot: support::Team::default(),
            travelled: false,
            scout_contact: false,
            intercepts: 0,
            production_idle: 0,
            queue_checks: 0,
            last_move: -500,
            last_order: Objective::Wait,
            engaged: false,
            fallbacks: 0,
            guard: fort::Defense::default(),
            quarters: occupy::Quarters::default(),
            phase: Phase::Normal,
            line: Line::default(),
            approach: Approach::default(),
            route: crate::route::Route::default(),
            muster: crate::route::Muster::default(),
            entry: None,
            cleanup: crate::finish::Finish::default(),
            breached: false,
            recall: -300,
            industry: None,
            armored_industry: None,
            combined: false,
            supply_lock: false,
            replanned: false,
            retired_yard: false,
            oil: expansion::Expansion::default(),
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
                self.fortify(now, &roster, home);
                self.vats(now, &roster, home);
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
