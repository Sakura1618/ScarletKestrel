//! Engineers follow the infantry. Only freshly identified capturable buildings receive orders.
use super::{
    Kind, Player, Point, Roster, event,
    view::{Sight, cell},
};
use crate::faction::Faction;
use crate::tuning::{CAPTURE_D2, FIRST_RAID, YARD_WEIGHT};
use vera20k_sdk::prelude::*;

#[derive(Default)]
pub(super) struct Team {
    pub ordered: i32,
    acquired: bool,
    next: i32,
}

impl Player {
    pub(super) fn infiltrate(&mut self, now: i32, roster: &Roster, goal: Point, visible: &Sight) {
        if self.engineers.ordered == 0 {
            return;
        }
        if !self.engineers.acquired
            && let Some(p) = roster.forward_asset
        {
            event("SK acquired", &[p.x, p.y]);
            self.engineers.acquired = true;
        }
        if now < self.engineers.next {
            return;
        }
        self.engineers.next = now + 84;
        let mut reserved = 0u64;
        for u in roster.iter().filter(|u| u.kind == Kind::Engineer).take(5) {
            if u.mission == Mission::Capture as i64 {
                continue;
            }
            let target = visible.live[..visible.n]
                .iter()
                .enumerate()
                .filter(|(i, v)| {
                    v.contact.structure
                        && v.contact.at.distance2(u.at) <= CAPTURE_D2
                        && (reserved & (1 << i)) == 0
                        && (matches!(
                            v.contact.kind,
                            Kind::Yard | Kind::Factory | Kind::Barracks | Kind::Power
                        ) || (v.contact.kind == Kind::Refinery
                            && v.family != Some(Faction::Yuri)))
                })
                .min_by_key(|(_, v)| {
                    let p = v.contact.at;
                    let weight = match v.contact.kind {
                        Kind::Yard => 0,
                        Kind::Factory => 1,
                        Kind::Barracks => 2,
                        Kind::Refinery => 3,
                        _ => 4,
                    };
                    (weight * YARD_WEIGHT + p.distance2(u.at), p)
                });
            if let Some((i, v)) = target {
                if self.view.visible_enemy(v.target)
                    && self.submit(Order::capture_building(&[u.actor], v.target))
                {
                    reserved |= 1 << i;
                    event(
                        "SK capture",
                        &[v.contact.kind as i32, v.contact.at.distance2(u.at)],
                    );
                }
            } else if FIRST_RAID > 0 || self.engaged || self.attacks > 0 {
                self.submit(Order::move_to(
                    &[u.actor],
                    cell(self.intel.clue().unwrap_or(goal)),
                ));
            }
        }
    }
}
