//! Limited mechanical support for an infantry column facing a defended
//! approach. All products use the existing vehicle queue and normal funds.
use super::*;

#[derive(Default)]
pub(super) struct Support {
    issued: i32,
    next: i32,
}

impl Player {
    pub(super) fn motor(&self, now: i32) -> bool {
        MOTOR > 0
            && self.response.covered_conscripts
            && self.infantry_orders >= MOTOR_AFTER
            && now < MOTOR_UNTIL
    }

    pub(super) fn afford_recruits(&self, now: i32, b: economy::Base) -> bool {
        !self.motor(now)
            || self.intel.imminent
            || b.cash >= 1300
            || self.infantry_orders < MOTOR_RESERVE
            || self.support.issued >= MOTOR_LIMIT
    }

    pub(super) fn order_mechanical(&mut self, now: i32, b: economy::Base) -> bool {
        if !self.motor(now) || b.miners == 0 {
            return false;
        }
        if self.support.issued >= MOTOR_LIMIT {
            return true;
        }
        let kind = match MOTOR {
            1 => Kind::Tank,
            2 => Kind::Drone,
            3 => Kind::Support,
            4 if b.miners < 2 => Kind::Miner,
            4 => Kind::Drone,
            _ => Kind::Tank,
        };
        if self.view.permitted(kind) && self.submit(Order::queue_production(self.view.ty(kind))) {
            self.support.issued += 1;
            event("SK motor", &[kind as i32, self.support.issued, b.cash]);
        }
        true
    }

    pub(super) fn drones(&mut self, now: i32, r: &Roster, goal: Point, visible: &view::Sight) {
        if MOTOR == 0 || self.support.issued == 0 || self.support.next > now {
            return;
        }
        self.support.next = now + 60;
        let mut reserved = 0u64;
        let mut issued = 0;
        for u in r.iter().filter(|u| u.kind == Kind::Drone).take(8) {
            if r.iter()
                .any(|b| b.kind == Kind::Factory && at_exit(u.at, b.at))
            {
                continue;
            }
            let hit = visible.live[..visible.n]
                .iter()
                .enumerate()
                .filter(|(i, v)| {
                    !v.contact.structure
                        && matches!(v.contact.kind, Kind::Tank | Kind::Miner | Kind::Support)
                        && v.contact.at.distance2(u.at) <= 225
                        && reserved & (1 << i) == 0
                })
                .min_by_key(|(_, v)| {
                    let priority = match v.contact.kind {
                        Kind::Tank => 0,
                        Kind::Miner => 1,
                        _ => 2,
                    };
                    (priority, v.contact.at.distance2(u.at), v.contact.at)
                });
            if let Some((i, v)) = hit
                && self.view.visible_enemy(v.target)
            {
                if self.submit(Order::attack(&[u.actor], v.target)) {
                    reserved |= 1 << i;
                    issued += 1;
                }
            } else if self.engaged {
                self.submit(Order::move_to(
                    &[u.actor],
                    cell(self.intel.clue().unwrap_or(goal)),
                ));
            }
        }
        if issued > 0 {
            event("SK drone_target", &[issued]);
        }
    }
}
