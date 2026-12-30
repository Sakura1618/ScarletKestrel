//! Optional defensive detachment near a contested objective.
use super::*;
#[derive(Default)]
pub(super) struct Quarters {
    next: i32,
    orders: usize,
    last: i32,
}
impl Player {
    pub(super) fn occupy(
        &mut self,
        now: i32,
        roster: &Roster,
        goal: Point,
        seen: &[Contact],
        n: usize,
    ) {
        if OCCUPY == 0 || !self.extra_wave() || now < self.quarters.next || !self.engaged {
            return;
        }
        if self.quarters.last != roster.indoors {
            self.quarters.last = roster.indoors;
            event("SK indoors", &[roster.indoors]);
        }
        // Phase away from the normal 24-frame fire allocation.
        if now % 24 != 16 || n < 10 || OCCUPY.saturating_sub(self.quarters.orders) == 0 {
            return;
        }
        self.quarters.next = now + 96;
        let Some(lead) = roster
            .iter()
            .filter(|v| v.kind == Kind::Rifle)
            .min_by_key(|v| v.at.distance2(goal))
        else {
            return;
        };
        if lead.at.distance2(goal) > QUARTER_RANGE * QUARTER_RANGE {
            return;
        }
        let Some((target, p, size)) = self.view.cover(lead.at, goal) else {
            return;
        };
        if !seen.iter().any(|v| v.at.distance2(p) <= 100) {
            return;
        }
        let mut group = [Techno(0); 10];
        let mut count = 0;
        let quota = size.min(n / 3).min(OCCUPY - self.quarters.orders);
        for u in roster
            .iter()
            .filter(|u| {
                u.kind == Kind::Rifle
                    && u.at.distance2(p) <= 49
                    && u.mission != Mission::Capture as i64
                    && (self.view.side != Faction::Allied || !self.view.deployed(u))
            })
            .take(quota)
        {
            group[count] = u.actor;
            count += 1;
        }
        if count > 0
            && self.view.civilian(target)
            && self.submit(Order::capture_building(&group[..count], target))
        {
            self.quarters.orders += count;
            event("SK occupy", &[count as i32, p.distance2(goal)]);
        }
    }
}
