//! Early screening units join departing infantry once the scout has made contact.
use super::{
    Kind, Player, Point, Roster, event,
    view::{Sight, cell},
};
use crate::faction::Faction;
use crate::tuning::{FAST_SCREEN, SCREEN_DELAY};
use vera20k_sdk::prelude::*;

#[derive(Default)]
pub(super) struct Screen {
    pub trained: i32,
    next: i32,
    muster: Option<i32>,
}

impl Player {
    pub(super) fn cover_column(&mut self, now: i32, roster: &Roster, visible: &Sight, goal: Point) {
        if FAST_SCREEN == 0 || !self.extra_wave() {
            return;
        }
        if self.engaged && self.screen.muster.is_none() {
            self.screen.muster = Some(now + SCREEN_DELAY);
        }
        if self.screen.trained == 0 || now < self.screen.next {
            return;
        }
        self.screen.next = now + 60;
        let support = self.view.side == Faction::Yuri;
        let mut targets = 0u64;
        let mut count = 0;
        for u in roster.iter().filter(|v| v.kind == Kind::Scout).take(14) {
            let ready = self.screen.muster.is_some_and(|time| now >= time);
            let enemy = visible.live[..visible.n]
                .iter()
                .enumerate()
                .filter(|(_, v)| {
                    !v.contact.structure
                        && (support
                            || matches!(
                                v.contact.kind,
                                Kind::Rifle
                                    | Kind::Specialist
                                    | Kind::Marksman
                                    | Kind::Engineer
                                    | Kind::Scout
                            ))
                        && v.contact.at.distance2(u.at) <= if ready { 225 } else { 36 }
                })
                .min_by_key(|(i, v)| {
                    let desired = if support {
                        matches!(v.contact.kind, Kind::Miner | Kind::Tank | Kind::Support)
                    } else {
                        true
                    };
                    (
                        v.contact.at.distance2(u.at)
                            + 50 * i32::from(!desired)
                            + 60 * i32::from((targets & (1 << i)) != 0),
                        v.contact.at,
                    )
                });
            if let Some((i, v)) = enemy
                && self.view.visible_enemy(v.target)
            {
                if self.submit(Order::attack(&[u.actor], v.target)) {
                    count += 1;
                    targets |= 1 << i;
                }
            } else if ready {
                self.submit(Order::attack_move(
                    &[u.actor],
                    cell(self.intel.clue().unwrap_or(goal)),
                ));
            }
        }
        if count > 0 {
            event("SK screen", &[count, targets.count_ones() as i32]);
        }
    }
}
