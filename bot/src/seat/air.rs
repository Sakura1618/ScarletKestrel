//! Late-game obstacle bypass using normal production and player-visible targets.
use super::{
    Kind, Player, Point, Roster, event,
    view::{Sight, cell},
};
use crate::faction::Faction;
use crate::tuning::{AIR_PERIOD, AIR_SCREEN, BOMBERS, FLIGHT, MINERS};
use vera20k_sdk::prelude::*;

#[derive(Default)]
pub(super) struct Wing {
    next: i32,
}

impl Player {
    pub(super) fn air_opening(&self) -> bool {
        FLIGHT != 0 && self.view.side != Faction::Allied
    }

    pub(super) fn tech_plan(&self, roster: &Roster) -> Option<Kind> {
        let b = roster.base;
        if !self.air_opening()
            || b.refineries == 0
            || b.factories == 0
            || b.barracks == 0
            || b.reserve < 0
        {
            return None;
        }
        if roster.get(Kind::Radar).is_none() && self.view.permitted(Kind::Radar) {
            return Some(if b.reserve < 50 {
                Kind::Power
            } else {
                Kind::Radar
            });
        }
        if roster.get(Kind::Lab).is_none() && self.view.permitted(Kind::Lab) {
            return Some(if b.reserve < 100 {
                Kind::Power
            } else {
                Kind::Lab
            });
        }
        None
    }

    pub(super) fn air_production(&self, roster: &Roster) -> Option<Kind> {
        let b = roster.base;
        if b.miners < MINERS {
            return Some(Kind::Miner);
        }
        if b.supports < AIR_SCREEN {
            return Some(Kind::Support);
        }
        if self.view.permitted(Kind::Aircraft)
            && roster.iter().filter(|v| v.kind == Kind::Aircraft).count() < BOMBERS
        {
            return Some(Kind::Aircraft);
        }
        if self.intel.imminent || b.cash > 2500 || roster.get(Kind::Lab).is_some() {
            return Some(Kind::Tank);
        }
        None
    }

    pub(super) fn fly(&mut self, now: i32, roster: &Roster, goal: Point, visible: &Sight) {
        if !self.air_opening() || self.wing.next > now {
            return;
        }
        self.wing.next = now + AIR_PERIOD;
        let Some(lead) = roster.get(Kind::Aircraft) else {
            return;
        };
        let mut group = [Techno(0); 12];
        let mut n = 0;
        let mut loading = 0;
        for unit in roster.iter().filter(|o| o.kind == Kind::Aircraft).take(12) {
            group[n] = unit.actor;
            n += 1;
            loading += i32::from(self.view.rearming(unit));
        }
        let target = visible.live[..visible.n]
            .iter()
            .filter(|v| v.contact.structure)
            .min_by_key(|v| {
                let c = v.contact;
                let rank = match c.kind {
                    Kind::Yard => 0,
                    Kind::Factory => 1,
                    Kind::Barracks | Kind::Refinery => 2,
                    Kind::Power => 4,
                    _ => 3,
                };
                (rank, c.at.distance2(lead.at), c.at)
            });
        let mut held = -1;
        if let Some(v) = target
            && self.view.visible_enemy(v.target)
        {
            if self.submit(Order::attack(&group[..n], v.target)) {
                held = v.contact.kind as i32;
            }
        } else {
            self.submit(Order::attack_move(
                &group[..n],
                cell(self.intel.clue().unwrap_or(goal)),
            ));
        }
        event(
            "SK flight",
            &[n as i32, lead.at.distance2(goal), loading, held],
        );
    }
}
