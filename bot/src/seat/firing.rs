//! Current-sight rifle assignments. Enemy references never survive the callback.
use super::*;

impl Player {
    fn direct_volley(&mut self, now: i32, r: &Roster, visible: &view::Sight) {
        use crate::concentration::{Policy, Volley};
        use crate::volley::{SHOOTERS, TARGETS};
        let mut units = [Techno(0); SHOOTERS];
        let mut points = [Point::default(); SHOOTERS];
        let mut n = 0;
        for o in r.iter().filter(|o| o.kind == Kind::Rifle).take(SHOOTERS) {
            if self.response.fire(self.view.side) == Fire::HoldReload && self.view.rearming(o) {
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
            volley.add(
                &points[..n],
                (i, v.contact, v.family, self.view.health_in_sight(v.target)),
                policy,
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
        debug_assert!(self.view.side != Faction::Allied);
        let fire = self.response.fire(self.view.side);
        let interval = match fire {
            Fire::Local => VOLLEY_FRAMES,
            Fire::Coordinated => FOCUS_FRAMES,
            Fire::HoldReload => 12,
        };
        if !self.infantry_pressure || now % interval != 4 {
            return;
        }
        if fire != Fire::Local {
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
