//! Damage reservation for one legal observation only. Do not update or carry a
//! target across callbacks. Geometry uses cell centers and public footprints.
use crate::tuning::{AIM_STYLE, LEAD, VOLLEYS};
use crate::volley::TARGETS;
use crate::{
    economy::Kind,
    faction::Faction,
    strategy::{Contact, Point},
};

#[derive(Default, Clone, Copy)]
pub struct Target {
    center: Point,
    near: i32,
    reach: i32,
    benefit: i32,
    need: i32,
    assigned: i32,
}

#[derive(Default)]
pub struct FirePlan {
    table: [Target; TARGETS],
    count: usize,
}

impl FirePlan {
    pub fn observe(&mut self, ours: Faction, sight: Contact, side: Option<Faction>, hp: i32) {
        if self.count == TARGETS {
            return;
        }
        let pos = self.count;
        self.count += 1;
        if hp <= 0 || matches!(sight.kind, Kind::Aircraft) {
            return;
        }
        let main = if ours == Faction::Soviet { 15 } else { 25 };
        let base_range = match ours {
            Faction::Allied => 20,
            Faction::Soviet => 16,
            Faction::Yuri => 18,
        };
        let (w, h) = if sight.structure {
            side.and_then(|s| s.foundation(sight.kind))
                .unwrap_or((1, 1))
        } else {
            (1, 1)
        };
        let range = base_range + if sight.structure { w + h } else { 0 };
        let (weight, percent) = match sight.kind {
            Kind::Marksman | Kind::Specialist => (62, 80),
            Kind::Rifle | Kind::Scout => (
                56,
                if side == Some(Faction::Soviet) {
                    80
                } else {
                    100
                },
            ),
            Kind::Support | Kind::Drone => (52, 50),
            Kind::Tank => (40, 25),
            Kind::Miner if side == Some(Faction::Soviet) => {
                (if AIM_STYLE == 2 { 75 } else { 50 }, 25)
            }
            Kind::Refinery if side == Some(Faction::Yuri) => (46, 25),
            Kind::Yard => (if AIM_STYLE == 3 { 63 } else { 31 }, 25),
            Kind::Power => (33, 75),
            Kind::Factory => (if AIM_STYLE == 3 { 61 } else { 36 }, 75),
            Kind::Barracks => (32, 50),
            Kind::Other if sight.structure => (if AIM_STYLE == 4 { 76 } else { 50 }, 50),
            _ if sight.structure => (24, 50),
            Kind::Miner | Kind::Mcv => (8, 25),
            _ => (18, 80),
        };
        let hit = (main * percent / 100).max(1) * VOLLEYS;
        let need = (hp + hit - 1) / hit;
        self.table[pos] = Target {
            center: Point::new(4 * sight.at.x + 2 * (w - 1), 4 * sight.at.y + 2 * (h - 1)),
            near: range * range,
            reach: (range + LEAD) * (range + LEAD),
            benefit: weight + ((500 - hp).max(0) / 40),
            need,
            assigned: 0,
        };
    }
    pub fn pick(&mut self, at: Point) -> Option<usize> {
        let pt = Point::new(at.x * 4, at.y * 4);
        let mut best = None;
        let mut score = i32::MIN;
        for (i, v) in self.table[..self.count].iter().enumerate() {
            if v.need == 0 {
                continue;
            }
            let d = pt.distance2(v.center);
            if d > v.reach {
                continue;
            }
            let value = v.benefit
                - d / 32
                - if v.assigned >= v.need { 60 } else { 0 }
                - if d > v.near { 28 } else { 0 };
            if value > score {
                score = value;
                best = Some(i);
            }
        }
        if let Some(i) = best {
            self.table[i].assigned += 1;
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn damaged_infantry_gets_one_rifle_before_the_next_target() {
        let p = Point::new(20, 25);
        let sight = Contact {
            at: p.shift(3, 0),
            kind: Kind::Rifle,
            ..Contact::default()
        };
        let mut plan = FirePlan::default();
        plan.observe(Faction::Yuri, sight, Some(Faction::Allied), 4);
        plan.observe(Faction::Yuri, sight, Some(Faction::Allied), 125);
        assert_eq!(plan.pick(p), Some(0));
        assert_eq!(plan.pick(p), Some(1));
        assert_eq!(FirePlan::default().pick(p), None);
        assert_eq!(plan.pick(p.shift(-30, 0)), None);
    }
}
