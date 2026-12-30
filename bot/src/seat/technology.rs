//! Alternate industrial response to an observed conscript screen.
//! The normal factory and defense queues handle all resources and prerequisites.
use super::*;

#[derive(Default)]
pub(super) struct Industry {
    retry: i32,
    built: bool,
    last_group: i32,
}

impl Player {
    pub(super) fn invest(&self) -> bool {
        DEVELOP > 0
            && self.view.side == Faction::Yuri
            && self.response.line == Some(Faction::Soviet)
            && self.infantry_pressure
    }

    pub(super) fn tech_next(&self, roster: &Roster) -> Option<Kind> {
        let b = roster.base;
        let next = if b.refineries < ECON_MINES {
            Kind::Refinery
        } else if b.factories == 0 {
            Kind::Factory
        } else if roster.get(Kind::Radar).is_none() {
            if b.reserve < 50 {
                Kind::Power
            } else {
                Kind::Radar
            }
        } else if roster.get(Kind::Lab).is_none() {
            if b.reserve < 100 {
                Kind::Power
            } else {
                Kind::Lab
            }
        } else if DEVELOP >= 2 && roster.get(Kind::Industry).is_none() && b.reserve < 200 {
            Kind::Power
        } else {
            return None;
        };
        Some(next)
    }

    pub(super) fn fund_infantry(&self, now: i32, r: &Roster) -> bool {
        if !self.invest() {
            return true;
        }
        let goal = if self.intel.imminent {
            MILITIA + 10
        } else {
            MILITIA
        };
        let troops = r.iter().filter(|o| o.kind == Kind::Rifle).count() as i32;
        troops < goal
            || r.get(Kind::Industry).is_some()
            || now >= COUNTER_PUSH
            || r.base.cash >= 4200
    }

    pub(super) fn reserve_vehicle(&self, now: i32, roster: &Roster) -> Option<Kind> {
        let b = roster.base;
        if b.miners == 0 {
            return Some(Kind::Miner);
        }
        if b.supports < INTERCEPTORS {
            return Some(Kind::Support);
        }
        if DEVELOP != 2
            && self.view.permitted(Kind::Advanced)
            && roster.iter().filter(|o| o.kind == Kind::Advanced).count() < 2
        {
            return Some(Kind::Advanced);
        }
        if b.cash > 3000 || self.intel.imminent || now > COUNTER_PUSH {
            return Some(Kind::Tank);
        }
        None
    }

    pub(super) fn vats(&mut self, now: i32, r: &Roster, home: Point) {
        if !self.invest() || DEVELOP < 2 || self.late.retry > now {
            return;
        }
        if r.get(Kind::Industry).is_some() {
            if !self.late.built {
                event("SK vats", &[r.base.reserve]);
                self.late.built = true;
            }
            return;
        }
        if self.view.own(Prop::Factory_Defense_Ready) != 0
            && self.view.kind(self.view.own(Prop::Factory_Defense_Type)) == Kind::Industry
        {
            let mut raw = [0; 96];
            let n = self.view.sites(Kind::Industry, home, &mut raw);
            let choice = raw[..n]
                .iter()
                .map(|&v| point(Cell(v)))
                .filter(|&p| self.view.foundation_known(Kind::Industry, p))
                .min_by_key(|&p| {
                    (
                        economy::site_cost(
                            Kind::Industry,
                            p,
                            home,
                            self.ore,
                            self.frontier.unwrap_or(home),
                        ),
                        p,
                    )
                });
            if let Some(p) = choice {
                self.submit(Order::place_ready_building(
                    self.view.ty(Kind::Industry),
                    cell(p),
                ));
            }
            self.late.retry = now + 36;
        } else if r.base.reserve >= 200
            && self.view.own(Prop::Factory_Defense_Queued) == 0
            && self.view.permitted(Kind::Industry)
            && self.submit(Order::queue_production(self.view.ty(Kind::Industry)))
        {
            self.late.retry = now + 90;
            event("SK research", &[]);
        }
    }

    pub(super) fn command_advanced(
        &mut self,
        now: i32,
        r: &Roster,
        goal: Point,
        visible: &view::Sight,
    ) {
        if !self.invest() || now - self.late.last_group < 96 {
            return;
        }
        self.late.last_group = now;
        for u in r.iter().filter(|o| o.kind == Kind::Advanced).take(3) {
            let target = visible.live[..visible.n]
                .iter()
                .filter(|v| {
                    matches!(v.contact.kind, Kind::Tank | Kind::Support)
                        && v.contact.at.distance2(u.at) <= 81
                })
                .min_by_key(|v| (v.contact.at.distance2(u.at), v.contact.at));
            if let Some(v) = target
                && self.view.visible_enemy(v.target)
            {
                self.submit(Order::attack(&[u.actor], v.target));
            } else if self.engaged {
                self.submit(Order::attack_move(
                    &[u.actor],
                    cell(self.intel.clue().unwrap_or(goal)),
                ));
            }
            event(
                "SK master",
                &[u.at.distance2(goal), i32::from(self.view.rearming(u))],
            );
        }
    }
}
