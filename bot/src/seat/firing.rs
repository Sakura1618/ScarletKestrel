//! Current-sight rifle assignments. Enemy references never survive the callback.
use super::*;

impl Player {
    pub(super) fn rifle_style(&self) -> i32 {
        if self.view.side != Faction::Yuri || self.response.line != Some(Faction::Soviet) {
            return 0;
        }
        if self.response.peer_force().is_some() {
            MASS_STYLE
        } else if self.response.guarded_mine() {
            HARD_STYLE
        } else if self.urban {
            TOWN_STYLE
        } else {
            OPEN_STYLE
        }
    }

    pub(super) fn reload_policy(&self) -> i32 {
        if self.rifle_style() == 2 { 2 } else { REST }
    }

    pub(super) fn concentrate(&self) -> bool {
        if self.response.covered_conscripts {
            return COLUMN_AIM > 0 && (OBJECTIVE_ONLY == 0 || self.response.siege_objective);
        }
        if self.response.initiates(self.view.side) {
            return self.response.initiate_fire() > 0 && self.infantry_pressure;
        }
        PRIORITY > 0
            && self.rifle_style() != 1
            && self.infantry_pressure
            && self.view.side == Faction::Yuri
            && self.response.line == Some(Faction::Soviet)
    }

    fn direct_volley(&mut self, now: i32, r: &Roster, visible: &view::Sight) {
        use crate::concentration::{Policy, Volley};
        use crate::volley::{SHOOTERS, TARGETS};
        let mut units = [Techno(0); SHOOTERS];
        let mut points = [Point::default(); SHOOTERS];
        let mut n = 0;
        for o in r.iter().filter(|o| o.kind == Kind::Rifle).take(SHOOTERS) {
            if self.reload_policy() > 0 && self.view.rearming(o) {
                continue;
            }
            units[n] = o.actor;
            points[n] = o.at;
            n += 1;
        }
        if n == 0 {
            return;
        }
        let mut volley = Volley::default();
        let policy = Policy {
            formation: self.view.side,
            style: if self.response.covered_conscripts {
                COLUMN_AIM
            } else if self.response.initiates(self.view.side) {
                self.response.initiate_fire()
            } else {
                PRIORITY
            },
            reach: RUN_UP,
            margin: FIRE_MARGIN,
        };
        for (i, v) in visible.live[..visible.n].iter().take(TARGETS).enumerate() {
            let shelter = if SHELTER_WEIGHT > 0 {
                self.view
                    .shelter_size(v)
                    .map(|(w, h)| (w, h, SHELTER_WEIGHT))
            } else {
                None
            };
            volley.add_shaped(
                &points[..n],
                (i, v.contact, v.family, self.view.health_in_sight(v.target)),
                policy,
                shelter,
            );
        }
        let (mut used, mut targets) = (0, 0);
        for (i, mut mask) in volley.assign().into_iter().enumerate() {
            if mask == 0 {
                continue;
            }
            let target = visible.live[i].target;
            if !self.view.visible_enemy(target) {
                continue;
            }
            let mut group = [Techno(0); SHOOTERS];
            let mut size = 0;
            while mask != 0 {
                group[size] = units[mask.trailing_zeros() as usize];
                mask &= mask - 1;
                size += 1;
            }
            if self.submit(Order::attack(&group[..size], target)) {
                used += size as i32;
                targets += 1;
            }
        }
        if now % 120 == 4 && used > 0 {
            event("SK volley", &[used, targets]);
        }
    }

    pub(super) fn cover_fire(
        &mut self,
        now: i32,
        roster: &Roster,
        contacts: &[Contact],
        visible: &view::Sight,
    ) {
        use crate::volley::{Assignments, SHOOTERS, TARGETS};
        let allied = self.view.side == Faction::Allied;
        let interval = if self.concentrate() {
            if self.rifle_style() == 2 {
                12
            } else {
                FOCUS_FRAMES
            }
        } else {
            VOLLEY_FRAMES
        };
        if (allied && (GI_FIRE == 0 || !self.extra_wave()))
            || !self.infantry_pressure
            || now % interval != 4
        {
            return;
        }
        if self.concentrate() {
            self.direct_volley(now, roster, visible);
            return;
        }
        let mut plan = Assignments::default();
        let mut damage = crate::fire_control::FirePlan::default();
        let precision = AIM_STYLE > 0 && self.view.side != Faction::Soviet;
        if precision {
            for v in visible.live[..visible.n].iter().take(TARGETS) {
                damage.observe(
                    self.view.side,
                    v.contact,
                    v.family,
                    self.view.health_in_sight(v.target),
                );
            }
        }
        let mut assigned = [(Techno(0), TARGETS); SHOOTERS];
        let mut used = 0;
        let mut targets = 0u32;
        for o in roster
            .iter()
            .filter(|v| v.kind == Kind::Rifle)
            .take(SHOOTERS)
        {
            if allied && GI_FIRE == 1 && !self.view.deployed(o) {
                continue;
            }
            let aim = if precision {
                damage.pick(o.at)
            } else {
                plan.pick(o.at, contacts)
            };
            if let Some(i) = aim {
                targets |= 1 << i;
                assigned[used] = (o.actor, i);
                used += 1;
            }
        }
        if used > 0 && now % 120 == 4 {
            event("SK volley", &[used as i32, targets.count_ones() as i32]);
        }
        while targets != 0 {
            let i = targets.trailing_zeros() as usize;
            targets &= targets - 1;
            let target = visible.live[i].target;
            if !self.view.visible_enemy(target) {
                continue;
            }
            let mut group = [Techno(0); SHOOTERS];
            let mut count = 0;
            for &(unit, index) in &assigned[..used] {
                if index == i {
                    group[count] = unit;
                    count += 1;
                }
            }
            self.submit(Order::attack(&group[..count], target));
        }
    }
}
