//! Radar-trained anti-infantry support. Point attacks require current sight.
use super::{
    Kind, Player, Point, Roster, event,
    view::{Sight, cell},
};
use crate::faction::Faction;
use crate::tuning::{AIRDROP_AFTER, BREACHERS, LANDING, MARKSMEN, PARAS, READY_TEAM, TRAIN_AFTER};
use vera20k_sdk::{Command, prelude::*};

#[derive(Default)]
pub(super) struct Team {
    ordered: i32,
    next: i32,
    first: bool,
}

impl Player {
    fn radar_support(&self) -> bool {
        self.extra_wave()
            && ((self.view.side != Faction::Soviet && MARKSMEN > 0)
                || (self.view.side == Faction::Allied
                    && AIRDROP_AFTER > 0
                    && self.infantry_orders >= AIRDROP_AFTER))
    }

    pub(super) fn special_tech(&self, roster: &Roster) -> Option<Kind> {
        if self.radar_support()
            && roster.base.refineries > 0
            && roster.get(Kind::Radar).is_none()
            && self.view.permitted(Kind::Radar)
        {
            return Some(if roster.base.reserve < 50 {
                Kind::Power
            } else {
                Kind::Radar
            });
        }
        None
    }

    pub(super) fn need_support(&self, now: i32, roster: &Roster) -> bool {
        self.radar_support()
            && self.anti_foot.ordered < MARKSMEN
            && self.infantry_orders >= TRAIN_AFTER
            && (now < 5200 || roster.get(Kind::Radar).is_some())
    }
    pub(super) fn recruit(&mut self, roster: &Roster) {
        if roster.base.barracks > 0
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Marksman)
            && self.submit(Order::queue_production(self.view.ty(Kind::Marksman)))
        {
            self.anti_foot.ordered += 1;
            event("SK team", &[self.anti_foot.ordered, self.infantry_orders]);
        }
    }

    pub(super) fn direct_team(&mut self, now: i32, roster: &Roster, goal: Point, visible: &Sight) {
        if !self.radar_support() {
            return;
        }
        let allied = self.view.side == Faction::Allied;
        if allied
            && PARAS > 0
            && now % 120 == 4
            && roster.get(Kind::Radar).is_some()
            && let Some(drop) = self.view.paradrop()
        {
            let mark = self.intel.clue().unwrap_or(goal);
            let origin = self.home.unwrap_or(goal);
            let len = mark.distance2(origin).isqrt().max(1);
            let target = mark.shift(
                (origin.x - mark.x) * LANDING / len,
                (origin.y - mark.y) * LANDING / len,
            );
            if self.submit(Order::launch_super_weapon(drop, cell(target))) {
                event("SK airborne", &[target.x, target.y]);
            }
        }
        if self.anti_foot.next > now {
            return;
        }
        self.anti_foot.next = now + READY_TEAM;
        let mut reserved = 0u64;
        for u in roster.iter().filter(|v| v.kind == Kind::Marksman).take(8) {
            if !self.anti_foot.first {
                self.anti_foot.first = true;
                event("SK team_ready", &[]);
            }
            let enemy = visible.live[..visible.n]
                .iter()
                .enumerate()
                .filter(|(_, v)| {
                    matches!(
                        v.contact.kind,
                        Kind::Rifle
                            | Kind::Scout
                            | Kind::Specialist
                            | Kind::Marksman
                            | Kind::Engineer
                    ) && v.contact.at.distance2(u.at) <= if allied { 64 } else { 144 }
                })
                .min_by_key(|(i, v)| {
                    (
                        i32::from(reserved & (1 << i) != 0),
                        v.contact.at.distance2(u.at),
                        v.contact.at,
                    )
                });
            if let Some((i, v)) = enemy
                && self.view.visible_enemy(v.target)
            {
                if self.submit(Order::attack(&[u.actor], v.target)) {
                    reserved |= 1 << i;
                }
            } else if self.engaged
                && allied
                && BREACHERS > 0
                && let Some(v) = visible.live[..visible.n]
                    .iter()
                    .filter(|v| v.contact.structure && v.contact.at.distance2(u.at) <= 144)
                    .min_by_key(|v| {
                        (
                            v.contact.at.distance2(u.at) - v.contact.priority * 3,
                            v.contact.at,
                        )
                    })
                && self.view.visible_enemy(v.target)
            {
                if self.submit(Order::new(Command::PlantC4, v.target.0, 0, &[u.actor])) {
                    event("SK sapper", &[v.contact.kind as i32]);
                }
            } else if self.engaged && !self.view.rearming(u) {
                self.submit(Order::attack_move(
                    &[u.actor],
                    cell(self.intel.clue().unwrap_or(goal)),
                ));
            }
        }
    }
}
