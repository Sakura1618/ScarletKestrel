//! Deploy a second echelon of Guardian GIs only against observed vehicles.
use super::*;

#[derive(Default)]
pub(super) struct Cover {
    trained: i32,
    threat: Option<i32>,
    march: i32,
}

fn vehicle(v: &view::Live) -> bool {
    !v.contact.structure
        && v.family == Some(Faction::Soviet)
        && matches!(
            v.contact.kind,
            Kind::Tank | Kind::Miner | Kind::Support | Kind::Advanced
        )
}

impl Player {
    fn need_rockets(&self) -> bool {
        GUARDIANS > 0
            && self.view.side == Faction::Allied
            && self.extra_wave()
            && self.response.line == Some(Faction::Soviet)
    }

    pub(super) fn team_order(&mut self, now: i32, r: &Roster) -> bool {
        if !self.need_rockets()
            || !self.engaged
            || self.defenders.trained >= GUARDIANS
            || self.infantry_orders < GUARD_AFTER + GUARD_GAP * self.defenders.trained
            || now >= 12000
            || r.base.barracks == 0
            || r.base.cash < GUARD_CASH
            || self.defenders.threat.is_none_or(|t| now - t > 2400)
            || self.view.own(Prop::Factory_Infantry_Queued) != 0
            || !self.view.permitted(Kind::Specialist)
        {
            return false;
        }
        if self.submit(Order::queue_production(self.view.ty(Kind::Specialist))) {
            self.defenders.trained += 1;
            event(
                "SK guardian",
                &[self.defenders.trained, self.infantry_orders, r.base.cash],
            );
            return true;
        }
        false
    }

    pub(super) fn missiles(
        &mut self,
        now: i32,
        r: &Roster,
        sight: &view::Sight,
        home: Point,
        goal: Point,
    ) {
        if !self.need_rockets() {
            return;
        }
        let seen = &sight.live[..sight.n];
        if seen.iter().any(vehicle) {
            self.defenders.threat = Some(now)
        }
        if self.defenders.trained == 0 || now % 24 != 4 {
            return;
        }
        let escort = if self.phase == Phase::Returning || (!self.engaged && self.intel.imminent) {
            home
        } else if let Objective::Push(p) = self.last_order {
            p
        } else {
            self.intel.clue().unwrap_or(goal)
        };
        let mut toggle = [Techno(0); 8];
        let mut moving = [Techno(0); 8];
        let (mut nd, mut nm, mut shots) = (0, 0, 0);
        for u in r.iter().filter(|u| u.kind == Kind::Specialist).take(8) {
            let best = seen
                .iter()
                .filter(|v| vehicle(v) && v.contact.at.distance2(u.at) <= 64)
                .min_by_key(|v| {
                    let danger = match v.contact.kind {
                        Kind::Miner if GUARD_TARGET == 1 => 0,
                        Kind::Tank | Kind::Advanced if GUARD_TARGET == 2 => 0,
                        _ => 1,
                    };
                    (danger, v.contact.at.distance2(u.at), v.contact.at)
                });
            let deployed = self.view.deployed(u);
            if best.is_some() != deployed {
                toggle[nd] = u.actor;
                nd += 1;
            } else if let Some(v) = best {
                if !self.view.rearming(u)
                    && self.view.visible_enemy(v.target)
                    && self.submit(Order::attack(&[u.actor], v.target))
                {
                    shots += 1
                }
            } else if now >= self.defenders.march {
                moving[nm] = u.actor;
                nm += 1;
            }
        }
        if nd > 0 {
            self.submit(Order::toggle_infantry_deploy(&toggle[..nd]));
        }
        if nm > 0 && self.submit(Order::move_to(&moving[..nm], cell(escort))) {
            self.defenders.march = now + 120;
        }
        if shots > 0 {
            event("SK missile", &[shots]);
        }
    }
}
