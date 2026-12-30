//! Coastal economy and patrols. No queries into shroud, no inherited target handles.
use super::{
    Kind, Player, Point, Roster, event,
    view::{Sight, cell},
};
use crate::faction::Faction;
use crate::tuning::{NAVY_AFTER, SHIPS};
use vera20k_sdk::prelude::*;

#[derive(Default)]
pub(super) struct Fleet {
    survey: i32,
    berth: bool,
    pub retry: i32,
    next: i32,
    last_water: usize,
    commissioned: usize,
}

impl Player {
    pub(super) fn survey(&mut self, now: i32, roster: &Roster, home: Point) {
        if SHIPS == 0
            || now < self.navy.survey
            || now < self.navy.retry
            || now < 1200
            || roster.get(Kind::Dock).is_some()
        {
            return;
        }
        self.navy.survey = now + 420;
        let (water, sites) = self.view.coast(home);
        if self.navy.last_water != water || self.navy.berth != (sites > 0) || now == 1200 {
            event("SK coast", &[water as i32, sites as i32]);
        }
        self.navy.last_water = water;
        self.navy.berth = sites > 0;
    }

    pub(super) fn naval_plan(&self, now: i32, roster: &Roster) -> Option<Kind> {
        let b = roster.base;
        if SHIPS == 0
            || now < NAVY_AFTER
            || now < self.navy.retry
            || b.refineries < 1
            || b.power < 1
            || b.reserve < 0
            || b.barracks < 1
        {
            return None;
        }
        if roster.get(Kind::Dock).is_none() {
            return (self.navy.berth && self.view.permitted(Kind::Dock)).then_some(
                if b.reserve < 25 {
                    Kind::Power
                } else {
                    Kind::Dock
                },
            );
        }
        if self.view.side != Faction::Allied
            && roster.get(Kind::Radar).is_none()
            && self.view.permitted(Kind::Radar)
        {
            return Some(if b.reserve < 50 {
                Kind::Power
            } else {
                Kind::Radar
            });
        }
        None
    }

    pub(super) fn produce_ship(&mut self, roster: &Roster) {
        if roster.get(Kind::Dock).is_none() {
            return;
        }
        if self.view.own(Prop::Factory_Naval_Ready) != 0 {
            self.submit(Order::take_product(4));
        } else if self.navy.commissioned < SHIPS
            && self.view.own(Prop::Factory_Naval_Queued) == 0
            && self.view.permitted(Kind::Ship)
            && self.submit(Order::queue_production(self.view.ty(Kind::Ship)))
        {
            self.navy.commissioned += 1;
            event("SK keel", &[self.navy.commissioned as i32]);
        }
    }

    pub(super) fn navigate(&mut self, now: i32, roster: &Roster, goal: Point, visible: &Sight) {
        if now < self.navy.next {
            return;
        }
        self.navy.next = now + 96;
        let Some(lead) = roster.get(Kind::Ship) else {
            return;
        };
        let mut group = [Techno(0); 4];
        let mut n = 0;
        let mut loading = 0;
        for u in roster.iter().filter(|o| o.kind == Kind::Ship).take(4) {
            group[n] = u.actor;
            n += 1;
            loading += i32::from(self.view.rearming(u));
        }
        let at = lead.at;
        let (min, max) = match self.view.side {
            Faction::Allied => (0, 64),
            Faction::Soviet => (0, 25),
            Faction::Yuri => (64, 400),
        };
        let candidate = visible.live[..visible.n]
            .iter()
            .filter(|v| {
                let d = v.contact.at.distance2(at);
                if v.contact.kind == Kind::Ship {
                    return d <= 64;
                }
                d >= min && d <= max
            })
            .min_by_key(|v| {
                let c = v.contact;
                let score = if matches!(c.kind, Kind::Dock | Kind::Ship) {
                    20
                } else {
                    c.priority
                };
                (-score, c.at.distance2(at), c.at)
            });
        let mut attack = 0;
        if let Some(v) = candidate
            && self.view.visible_enemy(v.target)
        {
            if self.submit(Order::attack(&group[..n], v.target)) {
                attack = 1;
                event(
                    "SK salvo",
                    &[v.contact.kind as i32, v.contact.at.distance2(at)],
                );
            }
        } else {
            let destination = self.intel.clue().unwrap_or(goal);
            if let Some(p) = self.view.sail(at, destination) {
                self.submit(Order::attack_move(&group[..n], cell(p)));
            }
        }
        event(
            "SK fleet",
            &[n as i32, at.x, at.y, at.distance2(goal), loading, attack],
        );
    }
}
