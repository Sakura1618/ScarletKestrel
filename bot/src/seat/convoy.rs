//! A limited escort drawn from armed resource gatherers. No economics overrides.
use super::{
    Kind, Player, Point, Roster, event,
    view::{Sight, cell},
};
use crate::{
    faction::Faction,
    tuning::{CONVOY_FRAMES, DEPART, ESCORT_COUNT, KEEP_MINING},
};
use vera20k_sdk::{Command, prelude::*};

#[derive(Default)]
pub(super) struct Convoy {
    until: i32,
    next: i32,
    repack: i32,
    attempts: i32,
    sent: bool,
}

impl Convoy {
    pub(super) fn active(&self, now: i32) -> bool {
        now < self.until
    }
}

impl Player {
    pub(super) fn escort(&mut self, now: i32, roster: &Roster, goal: Point, seen: &Sight) {
        if ESCORT_COUNT == 0
            || self.view.side == Faction::Allied
            || !self.infantry_pressure
            || now < self.convoy.next
            || self.infantry_orders < DEPART
        {
            return;
        }
        self.convoy.next = now + 84;
        let available = (roster.base.miners - KEEP_MINING).clamp(0, ESCORT_COUNT);
        if available == 0 {
            return;
        }
        if self.convoy.until == 0 {
            self.convoy.until = now + CONVOY_FRAMES;
        }
        if !self.convoy.active(now) {
            return;
        }
        let mut miners = [(i32::MAX, Techno(0), Point::default()); 5];
        for m in roster.iter().filter(|o| o.kind == Kind::Miner) {
            let d = m.at.distance2(goal);
            if let Some(i) = miners.iter().position(|v| d < v.0) {
                miners[i..].rotate_right(1);
                miners[i] = (d, m.actor, m.at);
            }
        }
        let mobile = miners
            .iter()
            .take_while(|v| v.0 < i32::MAX)
            .count()
            .min(available as usize);
        if self.view.side == Faction::Yuri
            && mobile < available as usize
            && now >= self.convoy.repack
            && self.convoy.attempts < ESCORT_COUNT * 3
            && let Some(m) = roster
                .iter()
                .filter(|o| o.kind == Kind::Refinery)
                .min_by_key(|o| o.at.distance2(goal))
        {
            self.convoy.repack = now + 420;
            self.convoy.attempts += 1;
            if self.submit(Order::new(Command::UndeployBuilding, 0, 0, &[m.actor])) {
                event("SK pack", &[self.convoy.attempts]);
            }
        }
        for &(d, actor, at) in miners.iter().take(mobile) {
            if !self.convoy.sent || now % 420 == 4 {
                event("SK convoy", &[mobile as i32, d, roster.base.miners]);
            }
            self.convoy.sent = true;
            let enemy = seen.live[..seen.n]
                .iter()
                .filter(|v| {
                    v.contact.at.distance2(at) <= 64
                        && matches!(v.contact.kind, Kind::Rifle | Kind::Scout | Kind::Specialist)
                })
                .min_by_key(|v| (v.contact.at.distance2(at), v.contact.at));
            if let Some(v) = enemy
                && self.view.visible_enemy(v.target)
            {
                self.submit(Order::attack(&[actor], v.target));
            } else {
                self.submit(Order::move_to(
                    &[actor],
                    cell(self.intel.clue().unwrap_or(goal)),
                ));
            }
        }
    }
}
