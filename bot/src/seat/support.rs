//! Radar-trained anti-infantry support. Point attacks require current sight.
use super::{
    Kind, Player, Point, Roster, event,
    view::{Sight, cell},
};
use crate::faction::Faction;
use crate::tuning::{AIRDROP_AFTER, BREACHERS, LANDING, MARKSMEN, PARAS, READY_TEAM, TRAIN_AFTER};
use crate::tuning::{CLONES, CONTROL_RADIUS, FLIGHT_ROLE, PATROL, PSI_NEAR, ROCKETS};
use vera20k_sdk::{Command, prelude::*};

#[derive(Default)]
pub(super) struct Team {
    ordered: i32,
    clones: i32,
    next: i32,
    first: bool,
}

impl Player {
    fn air_cover(&self) -> bool {
        ROCKETS > 0
            && self.extra_wave()
            && self.view.side == Faction::Allied
            && self.response.line == Some(Faction::Soviet)
    }
    fn radar_support(&self) -> bool {
        self.extra_wave()
            && (self.air_cover()
                || (self.view.side == Faction::Yuri && CLONES > 0)
                || (self.view.side != Faction::Soviet && MARKSMEN > 0)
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
            && ((self.air_cover() && self.anti_foot.ordered < ROCKETS && now < 14900)
                || self.anti_foot.ordered < MARKSMEN
                || (self.view.side == Faction::Yuri && self.anti_foot.clones < CLONES))
            && self.infantry_orders >= TRAIN_AFTER
            && (now < 5200 || roster.get(Kind::Radar).is_some())
    }
    pub(super) fn recruit(&mut self, roster: &Roster) {
        if roster.base.barracks == 0 || self.view.own(Prop::Factory_Infantry_Queued) != 0 {
            return;
        }
        if self.air_cover()
            && self.anti_foot.ordered < ROCKETS
            && roster.get(Kind::Radar).is_some()
            && self.view.permitted(Kind::Aircraft)
            && self.submit(Order::queue_production(self.view.ty(Kind::Aircraft)))
        {
            self.anti_foot.ordered += 1;
            event("SK wings", &[self.anti_foot.ordered, roster.base.cash]);
        } else if self.view.side == Faction::Yuri
            && self.anti_foot.clones < CLONES
            && self.view.permitted(Kind::Specialist)
            && self.submit(Order::queue_production(self.view.ty(Kind::Specialist)))
        {
            self.anti_foot.clones += 1;
            event("SK clone", &[self.anti_foot.clones, self.infantry_orders]);
        } else if self.anti_foot.ordered < MARKSMEN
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
        if self.view.side == Faction::Yuri && self.anti_foot.clones > 0 {
            self.psychic_support(roster, visible, goal);
        }
        if self.air_cover() {
            self.jet_patrol(roster, visible, goal);
        }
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

impl Player {
    fn psychic_support(&mut self, roster: &Roster, visible: &Sight, goal: Point) {
        let mut busy = 0u64;
        let mut orders = 0;
        for u in roster.iter().filter(|o| o.kind == Kind::Specialist).take(7) {
            let foes = &visible.live[..visible.n];
            // Use the unit's normal deployment when isolated in a close crowd.
            if PSI_NEAR > 0
                && foes
                    .iter()
                    .filter(|v| v.contact.kind == Kind::Rifle && v.contact.at.distance2(u.at) <= 9)
                    .count()
                    >= PSI_NEAR
                && !roster
                    .iter()
                    .any(|v| v.actor.0 != u.actor.0 && v.at.distance2(u.at) <= 16)
                && !self.view.rearming(u)
                && self.submit(Order::toggle_infantry_deploy(&[u.actor]))
            {
                event("SK pulse", &[]);
                continue;
            }
            let target = foes
                .iter()
                .enumerate()
                .filter(|(i, v)| {
                    let c = v.contact;
                    !c.structure
                        && matches!(
                            c.kind,
                            Kind::Tank | Kind::Support | Kind::Rifle | Kind::Engineer
                        )
                        && c.at.distance2(u.at) <= CONTROL_RADIUS
                        && busy & (1 << i) == 0
                })
                .min_by_key(|(_, v)| {
                    (
                        i32::from(!matches!(v.contact.kind, Kind::Tank | Kind::Support)),
                        v.contact.at.distance2(u.at),
                        v.contact.at,
                    )
                });
            if let Some((i, v)) = target
                && self.view.visible_enemy(v.target)
            {
                if !self.view.rearming(u) && self.submit(Order::attack(&[u.actor], v.target)) {
                    busy |= 1 << i;
                    orders += 1;
                }
            } else if self.engaged {
                self.submit(Order::attack_move(
                    &[u.actor],
                    cell(self.intel.clue().unwrap_or(goal)),
                ));
            }
        }
        if orders > 0 {
            event("SK influence", &[orders]);
        }
    }
}

impl Player {
    /// Air cover uses the same infantry queue, charge timers and visible contacts as a player.
    fn jet_patrol(&mut self, roster: &Roster, visible: &Sight, goal: Point) {
        let mut wing = [Techno(0); 22];
        let mut count = 0;
        let mut busy = 0;
        let mut origin = None;
        for u in roster.iter().filter(|o| o.kind == Kind::Aircraft).take(22) {
            wing[count] = u.actor;
            count += 1;
            let _ = origin.get_or_insert(u.at);
            busy += usize::from(self.view.rearming(u));
        }
        let Some(lead) = origin else { return };
        if count < PATROL && self.anti_foot.ordered < ROCKETS && !self.intel.imminent {
            return;
        }
        let best = visible.live[..visible.n]
            .iter()
            .filter(|v| v.contact.at.distance2(lead) <= 144)
            .min_by_key(|v| {
                let c = v.contact;
                let score = match c.kind {
                    Kind::Support => 13,
                    Kind::Power if FLIGHT_ROLE == 1 => 12,
                    Kind::Miner if FLIGHT_ROLE == 2 => 12,
                    Kind::Rifle | Kind::Scout if FLIGHT_ROLE == 3 => 12,
                    Kind::Yard | Kind::Factory if FLIGHT_ROLE == 4 => 12,
                    Kind::Rifle => 6,
                    Kind::Miner => 7,
                    _ => c.priority,
                };
                (-score, c.at.distance2(lead), c.at)
            });
        if let Some(v) = best
            && self.view.visible_enemy(v.target)
        {
            if self.submit(Order::attack(&wing[..count], v.target)) && !self.anti_foot.first {
                self.anti_foot.first = true;
                event("SK strafe", &[count as i32, v.contact.kind as i32]);
            }
        } else if busy == 0 {
            let mark = self.intel.clue().unwrap_or(goal);
            self.submit(Order::move_to(&wing[..count], cell(mark)));
        }
    }
}
