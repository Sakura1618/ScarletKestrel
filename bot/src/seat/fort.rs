//! Build anti-infantry cover at an explored forward site. All host placement gates stay active.
use super::{
    Contact, Kind, Player, Point, Roster, event,
    view::{cell, point},
};
use crate::{
    faction::Faction,
    tuning::{COUNTER, FRONT, STAND_UNTIL, TOWERS},
};
use vera20k_sdk::prelude::*;

#[derive(Default)]
pub(super) struct Defense {
    orders: i32,
    retry: i32,
    site: Option<Point>,
    first_raid: Option<i32>,
    last_raid: Option<i32>,
}
impl Defense {
    pub(super) fn wait(&self, now: i32, n: usize) -> bool {
        let clear = COUNTER > 0
            && self.first_raid.is_some()
            && self.last_raid.is_some_and(|t| now - t > 150);
        now < STAND_UNTIL && !clear && n < 60
    }
}
impl Player {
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
            if self.guard.first_raid.is_none() {
                self.guard.first_raid = Some(now);
                event("SK threat", &force);
            }
            self.guard.last_raid = Some(now);
            if now % 300 == 4 {
                event("SK raiders", &force);
            }
        }
    }

    pub(super) fn fortify(&mut self, now: i32, roster: &Roster, home: Point) {
        if TOWERS == 0
            || !self.extra_wave()
            || now < self.guard.retry
            || roster.get(Kind::Yard).is_none()
        {
            return;
        }
        let Some(goal) = self.frontier else {
            return;
        };
        if self.view.own(Prop::Factory_Defense_Ready) != 0 {
            if self.view.kind(self.view.own(Prop::Factory_Defense_Type)) != Kind::Turret {
                return;
            }
            let mut raw = [0; 144];
            let n = self.view.sites(Kind::Turret, home, &mut raw);
            let len = home.distance2(goal).isqrt().max(1);
            let toward = home.shift(
                (goal.x - home.x) * FRONT / len,
                (goal.y - home.y) * FRONT / len,
            );
            let choice = raw[..n]
                .iter()
                .map(|&v| point(Cell(v)))
                .filter(|&p| {
                    (n < 2 || Some(p) != self.guard.site)
                        && self.view.foundation_known(Kind::Turret, p)
                })
                .min_by_key(|p| {
                    let overlap = roster
                        .iter()
                        .filter(|b| b.kind == Kind::Turret)
                        .map(|b| (36 - b.at.distance2(*p)).max(0))
                        .sum::<i32>();
                    (p.distance2(toward) + overlap * 2, *p)
                });
            self.guard.retry = now + 30;
            if let Some(p) = choice
                && self.submit(Order::place_ready_building(
                    self.view.ty(Kind::Turret),
                    cell(p),
                ))
            {
                self.guard.site = Some(p);
                event("SK guard_site", &[p.x, p.y]);
            }
        } else if self.guard.orders < TOWERS
            && roster.base.refineries > 0
            && roster.base.barracks > 0
            && (self.view.side != Faction::Yuri || roster.base.reserve >= 50)
            && self.view.own(Prop::Factory_Defense_Queued) == 0
            && self.view.permitted(Kind::Turret)
            && self.submit(Order::queue_production(self.view.ty(Kind::Turret)))
        {
            self.guard.orders += 1;
            self.guard.retry = now + 48;
            event("SK tower", &[self.guard.orders]);
        }
    }
}
