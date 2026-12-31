//! Approach, relief detachment and redeployment of American infantry.
use super::*;

impl Player {
    pub(super) fn assault_order(
        &mut self,
        now: i32,
        roster: &Roster,
        home: Point,
        seen: &[Contact],
        live: usize,
        nominal: Point,
    ) -> Point {
        let Some(goal) = self.frontier else {
            return nominal;
        };
        let mut points = [Point::default(); view::MAX_OWN];
        let mut count = 0;
        let mut idle = 0;
        for u in roster.iter().filter(|u| u.kind == Kind::Rifle) {
            points[count] = u.at;
            count += 1;
            if u.mission == Mission::Guard as i64 && u.at.distance2(home) < 400 {
                idle += 1;
            }
        }
        let force = Force {
            home,
            goal,
            live,
            idle,
            riflemen: &points[..count],
            attacks: self.attacks,
            committed: self.engaged,
            found: self.found_base,
        };
        let other_initiates = self.response.initiates(self.view.side);
        let gap = if self.response.covered_conscripts {
            PLATOON_GAP
        } else if other_initiates {
            INITIATE_GAP
        } else if self.view.side == Faction::Yuri
            && self.response.line == Some(Faction::Soviet)
            && self.rifle_style() != 1
        {
            if self.response.guarded_mine() {
                HARD_GAP
            } else {
                MUSTER_GAP
            }
        } else {
            0
        };
        if gap > 0 && self.extra_wave() {
            use crate::route::Turn;
            let required = if self.response.covered_conscripts {
                PLATOON_SHARE
            } else if self.response.guarded_mine() {
                HARD_SHARE
            } else {
                MUSTER_SHARE
            };
            let danger = if self.response.guarded_mine() {
                HARD_DANGER
            } else {
                7
            };
            match self.muster.step(now, &force, seen, gap, required, danger) {
                Turn::Begin(p) => {
                    event("SK muster", &[p.x, p.y]);
                    return p;
                }
                Turn::Rally(p) => return p,
                Turn::End(near, age) => {
                    event("SK release", &[near as i32, age]);
                    self.last_move = now - REORDER;
                }
                Turn::Direct => {}
            }
        }
        let method = *self.entry.get_or_insert_with(|| {
            // Paying for an engineer delays the attack. Keep the short reactive
            // approach instead of committing to a second long detour.
            let cautious = self.view.side == Faction::Allied && self.oil.committed();
            let blind =
                if self.view.side == Faction::Yuri && self.response.line == Some(Faction::Allied) {
                    3
                } else {
                    BLIND
                };
            if self.response.covered_conscripts {
                PLATOON_ENTRY
            } else if other_initiates {
                INITIATE_ROUTE
            } else if self.urban {
                URBAN_ROUTE
            } else if cautious {
                0
            } else {
                crate::route::entry(self.view.side.wheel(), blind, seen)
            }
        });
        if method > 0 && self.extra_wave() {
            use crate::route::Turn;
            self.approach.direct();
            let avoid_screen = self.allied_screen() && !self.oil.committed();
            match self.route.step(now, &force, seen, method, avoid_screen) {
                Turn::Direct => {}
                Turn::Begin(p) => {
                    event("SK arc", &[p.x, p.y]);
                    return p;
                }
                Turn::Rally(p) => return p,
                Turn::End(near, ticks) => {
                    self.last_move = now - REORDER;
                    event("SK grouped", &[near as i32, ticks]);
                }
            }
        }
        let action = self.approach.plan(now, nominal, seen, &force);
        if let Some((p, hazard, side)) = action.flank {
            event("SK flank", &[p.x, p.y, hazard.x, hazard.y, side]);
        }
        if let Some((near, elapsed)) = action.turned {
            if action.diverted {
                event("SK diverted", &[elapsed, near as i32]);
                self.last_move = now - REORDER;
            }
            event("SK turned", &[near as i32, elapsed, idle as i32]);
        }
        if action.breach {
            self.breached = true;
            event("SK breach", &[]);
        }
        if let Some((threat, economy)) = action.search
            && now % 300 == 4
        {
            event("SK search", &[i32::from(threat), i32::from(economy)]);
        }
        if self.breached && self.extra_wave() && CLEAR_DELAY > 0 {
            let mut front = 0;
            let mut rearming = 0;
            for u in roster
                .iter()
                .filter(|u| u.kind == Kind::Rifle && u.at.distance2(goal) <= 225)
            {
                front += 1;
                rearming += usize::from(self.view.rearming(u));
            }
            if self.cleanup.release(now, CLEAR_DELAY, front, rearming) {
                self.last_move = now - REORDER;
                event("SK unlock", &[front as i32, rearming as i32]);
            }
            if let Some(p) = self.cleanup.building(goal, seen) {
                return p;
            }
        }
        action.destination
    }

    pub(super) fn home_guard(
        &mut self,
        now: i32,
        roster: &Roster,
        home: Point,
        contacts: &[Contact],
        n: usize,
    ) {
        if RELIEF == 0
            || !self.extra_wave()
            || !self.engaged
            || !self.intel.imminent
            || (self.last_move != now && now % 120 != 4)
            || (AFTER_BREACH > 0 && !self.breached)
        {
            return;
        }
        let Some((p, quota)) = crate::finish::intercept(home, n, contacts, RELIEF, EMERGENCY)
        else {
            return;
        };
        let mut team = [Techno(0); 16];
        let mut distance = [i32::MAX; 16];
        let limit = quota.min(16);
        let mut have = 0;
        for u in roster.iter().filter(|o| o.kind == Kind::Rifle) {
            if self.view.side == Faction::Allied && self.view.deployed(u) {
                continue;
            }
            let d = u.at.distance2(p);
            if let Some(i) = distance[..limit].iter().position(|v| *v > d) {
                team[i..limit].rotate_right(1);
                distance[i..limit].rotate_right(1);
                team[i] = u.actor;
                distance[i] = d;
                have = (have + 1).min(limit);
            }
        }
        if have > 0 && self.submit(Order::attack_move(&team[..have], cell(p))) {
            event("SK relief", &[have as i32, distance[0]]);
        }
    }

    pub(super) fn check_line(&mut self, now: i32, roster: &Roster) {
        if self.view.side != Faction::Allied
            || !self.infantry_pressure
            || !self.engaged
            || self.line.advancing(now)
        {
            return;
        }
        let mut held = 0;
        let mut reloading = 0;
        for u in roster
            .iter()
            .filter(|u| u.kind == Kind::Rifle && self.view.deployed(u))
        {
            held += 1;
            if self.view.rearming(u) {
                reloading += 1;
            }
        }
        if self.line.sample(now, held, reloading) {
            self.last_move = now - REORDER;
            event("SK advance", &[held as i32, reloading as i32]);
        }
    }
}
