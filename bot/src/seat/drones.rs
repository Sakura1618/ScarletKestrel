//! Escort fire against currently seen vehicles and infantry.
use super::{
    Kind, Player, Point, Roster, event,
    view::{Sight, cell},
};
use crate::faction::Faction;
use vera20k_sdk::prelude::*;

#[derive(Default)]
pub(super) struct Patrol {
    pub ordered: i32,
    next: i32,
}
impl Player {
    pub(super) fn patrol(&mut self, now: i32, roster: &Roster, goal: Point, visible: &Sight) {
        if self.drone.ordered == 0 || self.drone.next > now {
            return;
        }
        self.drone.next = now + 84;
        let mut reserved = 0u64;
        let mut count = 0;
        for u in roster.iter().filter(|o| o.kind == Kind::Drone).take(10) {
            count += 1;
            let target = visible.live[..visible.n]
                .iter()
                .enumerate()
                .filter(|(i, v)| {
                    !v.contact.structure
                        && (reserved & (1 << i)) == 0
                        && matches!(
                            v.contact.kind,
                            Kind::Tank
                                | Kind::Miner
                                | Kind::Mcv
                                | Kind::Support
                                | Kind::Rifle
                                | Kind::Scout
                        )
                        && v.contact.at.distance2(u.at) < 2500
                })
                .min_by_key(|(_, v)| {
                    let p = v.contact.at;
                    let preference = match v.contact.kind {
                        Kind::Rifle if self.view.side == Faction::Yuri => 0,
                        Kind::Miner if v.family == Some(Faction::Soviet) => 0,
                        Kind::Tank | Kind::Support | Kind::Mcv => 1,
                        _ => 3,
                    };
                    (preference * 160 + p.distance2(u.at), p)
                });
            if let Some((i, v)) = target {
                if self.view.visible_enemy(v.target)
                    && self.submit(Order::attack(&[u.actor], v.target))
                {
                    reserved |= 1 << i;
                    event(
                        "SK chase",
                        &[v.contact.kind as i32, v.contact.at.distance2(u.at)],
                    );
                }
            } else if self.engaged {
                self.submit(Order::attack_move(
                    &[u.actor],
                    cell(self.intel.clue().unwrap_or(goal)),
                ));
            }
        }
        if count > 0 && now % 420 == 4 {
            event("SK patrol", &[count]);
        }
    }
}
