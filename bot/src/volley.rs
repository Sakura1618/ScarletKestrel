//! Assign nearby visible threats to small groups. The arrays live for one decision only.
use crate::economy::Kind;
use crate::strategy::{Contact, Point};
use crate::tuning::{FIRE_TEAM, SUPPRESSION};

pub const TARGETS: usize = 28;
pub const SHOOTERS: usize = 40;

#[derive(Default)]
pub struct Assignments {
    load: [usize; TARGETS],
}

impl Assignments {
    pub fn pick(&mut self, unit: Point, contacts: &[Contact]) -> Option<usize> {
        let mut best = None;
        let mut cost = i32::MAX;
        for (i, v) in contacts.iter().take(TARGETS).enumerate() {
            if (v.structure && v.kind != Kind::Other) || v.kind == Kind::Mcv {
                continue;
            }
            let d = unit.distance2(if v.structure { v.at.shift(1, 1) } else { v.at });
            if d > SUPPRESSION {
                continue;
            }
            let weight = match v.kind {
                Kind::Rifle | Kind::Scout => 0,
                Kind::Support | Kind::Tank => 40,
                Kind::Miner => 56,
                Kind::Other if v.structure => 24,
                _ => 16,
            };
            let score = d + weight + 26 * (self.load[i] / FIRE_TEAM) as i32;
            if score < cost {
                cost = score;
                best = Some(i);
            }
        }
        if let Some(i) = best {
            self.load[i] += 1;
        }
        best
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threat_selection_has_a_radius_and_restarts_each_frame() {
        let p = Point::new(12, 12);
        let contacts = [
            Contact {
                kind: Kind::Yard,
                structure: true,
                at: p,
                ..Contact::default()
            },
            Contact {
                kind: Kind::Rifle,
                at: p.shift(1, 0),
                ..Contact::default()
            },
            Contact {
                kind: Kind::Rifle,
                at: p.shift(2, 0),
                ..Contact::default()
            },
        ];
        let mut assignments = Assignments::default();
        for _ in 0..FIRE_TEAM {
            assert_eq!(assignments.pick(p, &contacts), Some(1));
        }
        assert_eq!(assignments.pick(p, &contacts), Some(2));
        assert_eq!(assignments.pick(p, &[]), None);
        assert_eq!(assignments.pick(p.shift(15, 15), &contacts), None);
        assert_eq!(Assignments::default().pick(p, &contacts), Some(1));
    }
}
