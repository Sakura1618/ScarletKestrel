//! Long-range support chooses a fresh target at each command. No hidden token cache.
use super::{
    Kind, Player, Point, Roster, event,
    view::{Sight, cell},
};
use crate::{
    faction::Faction,
    tuning::{BATTERY, BATTERY_AFTER, ESCORTS, MINERS},
};
use vera20k_sdk::prelude::*;

#[derive(Default)]
pub(super) struct Battery {
    next: i32,
}

impl Player {
    pub(super) fn siege(&self) -> bool {
        self.view.side != Faction::Allied && BATTERY > 0
    }

    pub(super) fn battery_tech(&self, roster: &Roster) -> Option<Kind> {
        let b = roster.base;
        if self.siege()
            && b.factories > 0
            && b.refineries > 0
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

    pub(super) fn mixed_force(&self, roster: &Roster) -> Kind {
        let base = roster.base;
        if base.miners < MINERS {
            return Kind::Miner;
        }
        let guns = roster.iter().filter(|o| o.kind == Kind::Siege).count() as i32;
        if guns < BATTERY
            && base.supports + base.tanks >= BATTERY_AFTER + guns
            && self.view.permitted(Kind::Siege)
        {
            Kind::Siege
        } else if base.supports < ESCORTS {
            Kind::Support
        } else {
            Kind::Tank
        }
    }

    pub(super) fn bombard(&mut self, now: i32, roster: &Roster, goal: Point, visible: &Sight) {
        if !self.siege() || now < self.battery.next {
            return;
        }
        self.battery.next = now + 108;
        let mut assigned = 0u64;
        for gun in roster.iter().filter(|o| o.kind == Kind::Siege).take(6) {
            if roster
                .iter()
                .any(|b| b.kind == Kind::Factory && crate::assault::at_exit(gun.at, b.at))
            {
                continue;
            }
            let remote = self.view.side == Faction::Yuri;
            let target = visible.live[..visible.n]
                .iter()
                .enumerate()
                .filter(|(_, v)| {
                    let c = v.contact;
                    let d = c.at.distance2(gun.at);
                    (c.structure && (remote || d >= 25))
                        || (remote
                            && (9..=144).contains(&d)
                            && matches!(c.kind, Kind::Tank | Kind::Support | Kind::Miner))
                })
                .min_by_key(|(i, v)| {
                    let c = v.contact;
                    let d = c.at.distance2(gun.at);
                    let range = if remote { 100 } else { 324 };
                    let rank = if !c.structure {
                        if (1 << i) & assigned == 0 { 0 } else { 5 }
                    } else if c.kind == Kind::Other {
                        1
                    } else if matches!(c.kind, Kind::Factory | Kind::Yard) {
                        2
                    } else {
                        3
                    };
                    (i32::from(d > range), rank, d, c.at)
                });
            if let Some((i, v)) = target
                && self.view.visible_enemy(v.target)
            {
                if self.submit(Order::attack(&[gun.actor], v.target)) {
                    assigned |= 1 << i;
                    event(
                        "SK siege",
                        &[
                            v.contact.kind as i32,
                            v.contact.at.distance2(gun.at),
                            i32::from(self.view.rearming(gun)),
                        ],
                    );
                }
            } else if self.engaged {
                self.submit(Order::attack_move(
                    &[gun.actor],
                    cell(self.intel.clue().unwrap_or(goal)),
                ));
            }
        }
    }
}
