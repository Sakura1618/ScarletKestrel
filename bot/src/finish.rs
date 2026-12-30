//! Post-breach release and home interception using current observations only.
use crate::{
    economy::Kind,
    strategy::{Contact, Point},
};

#[derive(Default)]
pub struct Finish {
    quiet_since: Option<i32>,
    released: bool,
}

impl Finish {
    /// A full assault that has stopped shooting should approach an actual
    /// surviving structure, even near the edge of the initial objective.
    pub fn release(&mut self, now: i32, duration: i32, nearby: usize, loading: usize) -> bool {
        if duration == 0 || self.released || nearby < 5 || loading * 5 > nearby {
            self.quiet_since = None;
            return false;
        }
        let since = *self.quiet_since.get_or_insert(now);
        if now - since >= duration {
            self.released = true;
            return true;
        }
        false
    }
    pub fn building(&self, goal: Point, seen: &[Contact]) -> Option<Point> {
        if !self.released {
            return None;
        }
        seen.iter()
            .filter(|c| c.structure)
            .min_by_key(|v| {
                let key = match v.kind {
                    Kind::Yard | Kind::Factory => 0,
                    Kind::Barracks | Kind::Refinery | Kind::Power => 1,
                    _ => 2,
                };
                (key, v.at.distance2(goal), -v.priority, v.at)
            })
            .map(|c| c.at)
    }
}

pub fn intercept(
    home: Point,
    army: usize,
    seen: &[Contact],
    limit: usize,
    emergency: i32,
) -> Option<(Point, usize)> {
    let mut target = None;
    let mut need = 0;
    for c in seen
        .iter()
        .filter(|c| !c.structure && c.at.distance2(home) <= 324)
    {
        let cost = match c.kind {
            Kind::Tank | Kind::Support | Kind::Miner => 5,
            Kind::Rifle | Kind::Marksman | Kind::Specialist => 3,
            Kind::Scout => 1,
            _ => 0,
        };
        if cost == 0 {
            continue;
        }
        need += cost;
        let key = (c.at.distance2(home), -c.priority, c.at);
        if target.is_none_or(|current| key < current) {
            target = Some(key);
        }
    }
    let capacity = if (3..=8).contains(&army) {
        match emergency {
            1 if army >= 5 => 3,
            2 => army.div_ceil(2),
            3 => army,
            _ => army / 3,
        }
    } else {
        army / 3
    };
    let count = (need + 2).min(limit).min(capacity);
    if count < 3 || need < 3 {
        return None;
    }
    target.map(|(_, _, p)| (p, count))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_uninterrupted_silence_unlocks_the_visible_periphery() {
        let mut state = Finish::default();
        let p = Point::new(20, 26);
        let c = Contact {
            at: p.shift(-13, 1),
            kind: Kind::Refinery,
            structure: true,
            priority: 8,
        };
        assert_eq!(state.building(p, &[c]), None);
        assert!(!state.release(12, 240, 30, 0));
        assert!(!state.release(240, 240, 30, 9));
        assert!(!state.release(252, 240, 30, 0));
        assert!(state.release(492, 240, 30, 2));
        assert_eq!(state.building(p, &[c]), Some(c.at));
        assert_eq!(state.building(p, &[]), None);
    }
    #[test]
    fn recall_respects_the_current_threat_and_surviving_force() {
        let home = Point::new(30, 25);
        let c = Contact {
            at: home.shift(3, 1),
            kind: Kind::Rifle,
            ..Contact::default()
        };
        assert_eq!(intercept(home, 30, &[c; 3], 14, 0), Some((c.at, 10)));
        assert_eq!(intercept(home, 6, &[c; 3], 14, 0), None);
        assert_eq!(intercept(home, 30, &[], 14, 3), None);
        assert_eq!(intercept(home, 8, &[c; 3], 14, 1), Some((c.at, 3)));
        assert_eq!(intercept(home, 8, &[c; 3], 14, 2), Some((c.at, 4)));
        assert_eq!(intercept(home, 8, &[c; 3], 14, 3), Some((c.at, 8)));
        assert_eq!(intercept(home, 18, &[c; 3], 14, 3), Some((c.at, 6)));
    }
}
