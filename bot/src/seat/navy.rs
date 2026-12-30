//! Coastal economy and patrols. No queries into shroud, no inherited target handles.
use super::{
    Kind, Player, Point, Roster, event,
    view::{Sight, cell},
};
use crate::faction::Faction;
use crate::tuning::{FLEET_FIRST, HEAVY_FLEET, NAVY_AFTER, SHIPS};
use vera20k_sdk::prelude::*;

#[derive(Default)]
pub(super) struct Fleet {
    survey: i32,
    berth: bool,
    pub retry: i32,
    next: i32,
    last_water: usize,
    commissioned: usize,
    sea_contact: Option<i32>,
    escorts: usize,
    replacement_after: i32,
    investing: bool,
    ring: usize,
    survey_order: i32,
    siege: crate::seaborne::Siege,
}

impl Player {
    // Independent self-play opening. A legal scout visits a relative ring
    // before committing to the public frontier. No scenario input is needed.
    pub(super) fn inspect_shore(&mut self, now: i32, r: &Roster, home: Point) -> bool {
        if FLEET_FIRST == 0 || self.navy.berth || now > 7200 || self.intel.imminent {
            return false;
        }
        let Some(u) = r.get(Kind::Scout) else {
            return false;
        };
        if now >= self.navy.survey_order {
            const RING: [(i32, i32); 8] = [
                (14, 0),
                (10, 10),
                (0, 14),
                (-10, 10),
                (-14, 0),
                (-10, -10),
                (0, -14),
                (10, -10),
            ];
            let (dx, dy) = RING[self.navy.ring % RING.len()];
            self.navy.ring += 1;
            self.navy.survey_order = now + 420;
            let p = home.shift(dx, dy);
            if p.x > 0 && p.y > 0 && self.submit(Order::move_to(&[u.actor], cell(p))) {
                event("SK shore", &[self.navy.ring as i32]);
            }
        }
        true
    }

    pub(super) fn harbor_first(&self, now: i32) -> bool {
        FLEET_FIRST > 0
            && (now < 7200 || self.navy.berth || self.navy.investing)
            && now < 15500
            && !self.intel.imminent
    }

    pub(super) fn watch_sea(&mut self, now: i32, sight: &Sight) {
        if sight.live[..sight.n]
            .iter()
            .any(|o| matches!(o.contact.kind, Kind::Ship | Kind::Heavy | Kind::Dock))
        {
            self.navy.sea_contact = Some(now);
        }
    }

    pub(super) fn survey(&mut self, now: i32, roster: &Roster, home: Point) {
        if SHIPS == 0
            || now < self.navy.survey
            || now < self.navy.retry
            || now < 1200
            || roster.get(Kind::Dock).is_some()
        {
            return;
        }
        self.navy.survey = now + 420;
        let (water, sites) = self.view.coast(home);
        if self.navy.last_water != water || self.navy.berth != (sites > 0) || now == 1200 {
            event("SK coast", &[water as i32, sites as i32]);
        }
        self.navy.last_water = water;
        self.navy.berth = sites > 0;
    }

    fn warship(&self) -> Kind {
        if HEAVY_FLEET > 0 || self.view.side == Faction::Yuri {
            Kind::Heavy
        } else {
            Kind::Ship
        }
    }

    pub(super) fn naval_plan(&mut self, now: i32, roster: &Roster) -> Option<Kind> {
        let b = roster.base;
        if !self.navy.investing {
            let contact = self.navy.sea_contact.is_some_and(|t| now - t <= 1200);
            let stalled = now >= NAVY_AFTER
                && (self.fallbacks >= 2 || !self.found_base || (self.attacks > 35 && now >= 21600));
            if !self.navy.berth
                || !(contact || stalled || self.harbor_first(now))
                || b.cash < 1250
                || b.miners < 2
                || b.factories == 0
            {
                return None;
            }
            self.navy.investing = true;
            event("SK offshore", &[i32::from(contact), self.fallbacks, b.cash]);
        }
        if SHIPS == 0
            || now < self.navy.retry
            || b.refineries < 1
            || b.power < 1
            || b.reserve < 0
            || b.barracks < 1
        {
            return None;
        }
        if roster.get(Kind::Dock).is_none() {
            if self.navy.commissioned >= SHIPS {
                return None;
            }
            return (self.navy.berth && self.view.permitted(Kind::Dock)).then_some(
                if b.reserve < 25 {
                    Kind::Power
                } else {
                    Kind::Dock
                },
            );
        }
        if (self.view.side != Faction::Allied || self.warship() == Kind::Heavy)
            && roster.get(Kind::Radar).is_none()
            && self.view.permitted(Kind::Radar)
        {
            return Some(if b.reserve < 50 {
                Kind::Power
            } else {
                Kind::Radar
            });
        }
        if self.warship() == Kind::Heavy
            && self.view.side != Faction::Yuri
            && b.factories > 0
            && roster.get(Kind::Lab).is_none()
            && self.view.permitted(Kind::Lab)
        {
            return Some(if b.reserve < 100 {
                Kind::Power
            } else {
                Kind::Lab
            });
        }
        None
    }

    pub(super) fn produce_ship(&mut self, now: i32, roster: &Roster) {
        if SHIPS == 0 || roster.get(Kind::Dock).is_none() {
            return;
        }
        if self.view.own(Prop::Factory_Naval_Ready) != 0 {
            self.submit(Order::take_product(4));
            return;
        }
        if self.view.own(Prop::Factory_Naval_Queued) != 0 {
            return;
        }
        let active = self.navy.sea_contact.is_some_and(|t| now - t <= 1200);
        let escort = active
            && self.view.side != Faction::Yuri
            && self.warship() == Kind::Heavy
            && self.navy.escorts < 2
            && roster.get(Kind::Ship).is_none()
            && roster.base.cash >= 1000
            && roster.base.miners >= 2
            && self.view.permitted(Kind::Ship)
            && (self.navy.escorts == 0 || now >= self.navy.replacement_after);
        let repeat = active
            && roster.get(self.warship()).is_none()
            && self.navy.commissioned == SHIPS
            && now >= self.navy.replacement_after
            && roster.base.cash >= 2000
            && roster.base.miners >= 2;
        let desired = if escort {
            Kind::Ship
        } else if self.navy.commissioned < SHIPS || repeat {
            self.warship()
        } else {
            return;
        };
        if self.view.permitted(desired)
            && self.submit(Order::queue_production(self.view.ty(desired)))
        {
            self.navy.replacement_after = now + 2400;
            if escort {
                self.navy.escorts += 1;
                event("SK escort", &[self.navy.escorts as i32, roster.base.cash]);
            } else {
                self.navy.commissioned += 1;
                event("SK keel", &[self.navy.commissioned as i32, desired as i32]);
            }
        }
    }

    pub(super) fn navigate(&mut self, now: i32, roster: &Roster, goal: Point, visible: &Sight) {
        if let Some(site) = self.navy.siege.site()
            && !visible.live[..visible.n]
                .iter()
                .any(|v| v.contact.kind == Kind::Dock && v.contact.at == site)
        {
            self.navy.siege.clear();
        }
        if now < self.navy.next {
            return;
        }
        self.navy.next = now + 96;
        if self.warship() != Kind::Ship {
            self.squadron(roster, goal, visible, Kind::Ship);
        }
        self.squadron(roster, goal, visible, self.warship());
    }

    fn squadron(&mut self, r: &Roster, goal: Point, visible: &Sight, hull: Kind) {
        let Some(lead) = r.get(hull) else { return };
        let Some(vessel) = crate::seaborne::Vessel::for_hull(self.view.side, hull) else {
            return;
        };
        let mut group = [Techno(0); 4];
        let (mut n, mut loading) = (0, 0);
        for u in r.iter().filter(|o| o.kind == hull).take(4) {
            group[n] = u.actor;
            n += 1;
            loading += i32::from(self.view.rearming(u));
        }
        let at = lead.at;
        let seen = &visible.live[..visible.n];
        let candidate = seen
            .iter()
            .filter(|v| {
                vessel.in_reach(
                    v.contact.kind,
                    v.underwater_type,
                    v.contact.at.distance2(at),
                )
            })
            .min_by_key(|v| {
                let c = v.contact;
                let score = if v.underwater_type {
                    24
                } else if matches!(c.kind, Kind::Heavy | Kind::Ship) {
                    22
                } else if c.kind == Kind::Dock {
                    20
                } else {
                    c.priority
                };
                (-score, c.at.distance2(at), c.at)
            });
        let mut attack = 0;
        if let Some(v) = candidate
            && self.view.visible_enemy(v.target)
        {
            if hull == Kind::Heavy
                && self.view.side == Faction::Yuri
                && v.contact.kind == Kind::Dock
            {
                use crate::seaborne::Bearing;
                let hp = self.view.health_in_sight(v.target);
                match self
                    .navy
                    .siege
                    .sample(v.contact.at, hp, crate::tuning::DOCK_PATIENCE)
                {
                    Bearing::Move => {
                        if let Some(p) = self.view.change_angle(at, v.contact.at)
                            && self.submit(Order::move_to(&group[..n], cell(p)))
                        {
                            self.navy.siege.moving();
                            event(
                                "SK angle",
                                &[hp, at.distance2(p), v.contact.at.distance2(p)],
                            );
                            return;
                        }
                    }
                    Bearing::Continue => return,
                    Bearing::Attack => {}
                }
            }
            if self.submit(Order::attack(&group[..n], v.target)) {
                attack = 1;
                event(
                    "SK salvo",
                    &[v.contact.kind as i32, v.contact.at.distance2(at)],
                );
            }
        } else {
            let close = seen
                .iter()
                .filter(|v| {
                    v.contact.structure
                        && vessel.too_close(v.contact.kind, v.contact.at.distance2(at))
                })
                .min_by_key(|v| {
                    (
                        -v.contact.priority,
                        v.contact.at.distance2(at),
                        v.contact.at,
                    )
                });
            let opponent = seen
                .iter()
                .filter(|v| {
                    matches!(v.contact.kind, Kind::Ship | Kind::Heavy | Kind::Dock)
                        && (hull == Kind::Ship || self.view.side == Faction::Yuri)
                })
                .min_by_key(|v| (v.contact.at.distance2(at), v.contact.at));
            let (destination, back) = if let Some(v) = close {
                (v.contact.at, true)
            } else if let Some(v) = opponent {
                (v.contact.at, false)
            } else if hull == Kind::Ship
                && let Some(heavy) = r.get(Kind::Heavy)
            {
                if at.distance2(heavy.at) <= 36 {
                    return;
                }
                (heavy.at, false)
            } else {
                (self.intel.clue().unwrap_or(goal), false)
            };
            if let Some(p) = self.view.sail(at, destination, back) {
                if back {
                    if self.submit(Order::move_to(&group[..n], cell(p))) {
                        event(
                            "SK sea_range",
                            &[destination.distance2(at), destination.distance2(p)],
                        );
                    }
                } else {
                    self.submit(Order::attack_move(&group[..n], cell(p)));
                }
            }
        }
        event(
            "SK fleet",
            &[n as i32, at.x, at.y, at.distance2(goal), loading, attack],
        );
    }
}
