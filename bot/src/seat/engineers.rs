//! An engineer detachment follows an established infantry advance. Only
//! present enemy production buildings are eligible. Reserve an oil worker
//! separately until an owned well is observed or the early window ends.
use super::*;

#[derive(Default)]
pub(super) struct Detachment {
    ordered: i32,
    next: i32,
    taken: bool,
    volunteer: bool,
}

impl Detachment {
    pub(super) fn sent(&self) -> bool {
        self.ordered > 0
    }
}

fn capture_value(c: Contact, family: Option<Faction>) -> Option<i32> {
    if !c.structure {
        return None;
    }
    match c.kind {
        Kind::Yard => Some(0),
        Kind::Factory => Some(1),
        Kind::Barracks => Some(2),
        Kind::Refinery if matches!(family, Some(Faction::Soviet | Faction::Allied)) => Some(3),
        Kind::Power => Some(4),
        _ => None,
    }
}

impl Player {
    pub(super) fn detach(&mut self, now: i32, r: &Roster) -> bool {
        if ENGINEERS == 0
            || self.view.side != Faction::Soviet
            || !self.extra_wave()
            || !matches!(self.response.line, Some(Faction::Soviet | Faction::Yuri))
            || (self.oil.committed() && r.wells == 0 && now < 7200)
            || self.intel.imminent
            || self.engineers.ordered >= ENGINEERS
            || r.base.barracks == 0
            || self.infantry_orders < INFILTRATE + self.engineers.ordered * ENGINEER_GAP
            || r.base.cash < ENGINEER_RESERVE
            || (FIRST_RAID > 0 && !self.breached)
            || now > 11600
            || self.view.own(Prop::Factory_Infantry_Queued) != 0
            || !self.view.permitted(Kind::Engineer)
        {
            return false;
        }
        if self.submit(Order::queue_production(self.view.ty(Kind::Engineer))) {
            self.engineers.ordered += 1;
            event(
                "SK detach",
                &[self.engineers.ordered, self.infantry_orders, r.base.cash],
            );
            return true;
        }
        false
    }
    pub(super) fn infiltrate(&mut self, now: i32, r: &Roster, goal: Point, sight: &view::Sight) {
        if now < self.engineers.next {
            return;
        }
        if self.engineers.ordered == 0 && !self.engineers.volunteer {
            // React only to an actual current own engineer. Never predict
            // whether a sale will yield crew or inspect the random stream.
            if FIELD_CREW == 0
                || !self.retired_yard
                || !self.extra_wave()
                || !self.engaged
                || self.response.line == Some(Faction::Allied)
                || (self.view.side == Faction::Allied
                    && self.response.line != Some(Faction::Soviet))
                || (self.oil.committed() && r.wells == 0)
                || self.oil.wants(now)
                || self.infantry_orders < CREW_AFTER
                || !r
                    .iter()
                    .any(|u| u.kind == Kind::Engineer && u.mission != Mission::Capture as i64)
            {
                return;
            }
            self.engineers.volunteer = true;
            event("SK field_engineer", &[self.infantry_orders, r.wells]);
        }
        self.engineers.next = now + 72;
        if let Some(point) = r.forward_asset
            && !self.engineers.taken
        {
            self.engineers.taken = true;
            event("SK acquired", &[point.x, point.y]);
        }
        if !self.engaged && self.attacks == 0 {
            return;
        }
        let mut assigned = 0u64;
        for u in r.iter().filter(|o| o.kind == Kind::Engineer).take(5) {
            if u.mission == Mission::Capture as i64 {
                continue;
            }
            let best = sight.live[..sight.n]
                .iter()
                .enumerate()
                .filter_map(|(i, v)| {
                    let value = capture_value(v.contact, v.family)?;
                    let d = v.contact.at.distance2(u.at);
                    (d <= CAPTURE_D2 && assigned & (1 << i) == 0).then_some((
                        d + value * 48,
                        v.contact.at,
                        i,
                    ))
                })
                .min();
            if let Some((_, _, i)) = best {
                let target = sight.live[i];
                if self.view.visible_enemy(target.target)
                    && self.submit(Order::capture_building(&[u.actor], target.target))
                {
                    assigned |= 1 << i;
                    event(
                        "SK capture",
                        &[
                            target.contact.kind as i32,
                            target.contact.at.distance2(u.at),
                        ],
                    );
                }
            } else {
                let mark = self.intel.clue().unwrap_or(goal);
                let escort = r
                    .iter()
                    .filter(|o| o.kind == Kind::Rifle)
                    .min_by_key(|o| (o.at.distance2(mark), o.at));
                if let Some(o) = escort
                    && o.at.distance2(mark) < u.at.distance2(mark)
                {
                    self.submit(Order::move_to(&[u.actor], cell(o.at)));
                }
            }
        }
    }
}
