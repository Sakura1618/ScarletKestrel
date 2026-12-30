//! No SDK references, raw handles, opponent identity or scenario inputs.
use crate::economy::Kind;

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
    pub fn shift(self, dx: i32, dy: i32) -> Self {
        Self::new(self.x + dx, self.y + dy)
    }
    pub fn distance2(self, other: Self) -> i32 {
        let x = self.x - other.x;
        let y = self.y - other.y;
        x * x + y * y
    }
}

/// The caller supplies public start cells, never the opponent's assigned slot.
pub fn scout_goal(home: Point, choices: &[Point]) -> Option<Point> {
    choices
        .iter()
        .copied()
        .filter(|p| p.distance2(home) > 64)
        .min_by_key(|p| (p.distance2(home), *p))
}

#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Contact {
    pub kind: Kind,
    pub at: Point,
    pub structure: bool,
    pub priority: i32,
}

pub fn building_score(kind: Kind) -> i32 {
    match kind {
        Kind::Factory => 10,
        Kind::Yard => 9,
        Kind::Refinery => 8,
        Kind::Power => 6,
        Kind::Barracks => 5,
        _ => 4,
    }
}

/// A location expires. It never contains an entity ID, owner, health or a
/// hidden follow target. Lost structures must be revisited to refresh it.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Intel {
    last: Option<(Point, i32)>,
    pub imminent: bool,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Objective {
    Wait,
    Intercept(Point),
    Push(Point),
}

impl Intel {
    pub fn observe(&mut self, frame: i32, home: Point, contacts: &[Contact]) {
        self.imminent = contacts
            .iter()
            .any(|v| !v.structure && v.at.distance2(home) < 324);
        let building = contacts
            .iter()
            .filter(|v| v.structure)
            .min_by_key(|v| (-v.priority, v.at.distance2(home), v.at));
        if let Some(v) = building {
            self.last = Some((v.at, frame));
        } else if let Some((_, time)) = self.last
            && frame.saturating_sub(time) > 1350
        {
            self.last = None;
        }
    }

    pub fn clue(&self) -> Option<Point> {
        self.last.map(|v| v.0)
    }

    pub fn objective(
        &self,
        home: Point,
        frontier: Point,
        tanks: usize,
        committed: bool,
        contacts: &[Contact],
    ) -> Objective {
        if tanks == 0 {
            return Objective::Wait;
        }
        let near = contacts
            .iter()
            .filter(|c| !c.structure && c.at.distance2(home) < 324)
            .min_by_key(|c| (c.at.distance2(home), -c.priority, c.at));
        if !committed && let Some(v) = near {
            return Objective::Intercept(v.at);
        }
        if tanks >= 5 || committed {
            Objective::Push(self.clue().unwrap_or(frontier))
        } else {
            Objective::Wait
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn loss_does_not_refresh_a_hidden_target() {
        let mut i = Intel::default();
        let h = Point::new(20, 25);
        let a = h.shift(42, 8);
        i.observe(
            12,
            h,
            &[Contact {
                kind: Kind::Yard,
                at: a,
                structure: true,
                priority: 9,
            }],
        );
        i.observe(1300, h, &[]);
        assert_eq!(i.clue(), Some(a));
        i.observe(1363, h, &[]);
        assert_eq!(i.clue(), None);
        i.observe(
            1370,
            h,
            &[Contact {
                kind: Kind::Yard,
                at: a.shift(1, 1),
                structure: true,
                priority: 9,
            }],
        );
        assert_eq!(i.clue(), Some(a.shift(1, 1)));
    }
    #[test]
    fn both_starts_and_order_independence() {
        let a = Point::new(5, 8);
        let b = Point::new(42, 71);
        assert_eq!(scout_goal(a, &[a, b]), Some(b));
        assert_eq!(scout_goal(a, &[b, a]), Some(b));
        assert_eq!(scout_goal(b, &[b, a]), Some(a));
    }

    #[test]
    fn equal_observation_sequences_equal_action_traces() {
        // Fixture includes an unseen world that cannot be passed to the policy.
        fn trace(shrouded: (i32, i32, i32)) -> Vec<Objective> {
            let h = Point::new(21, 21);
            let mut i = Intel::default();
            let mut actions = Vec::new();
            let world = [
                (Point::new(70, 50), true),
                (Point::new(shrouded.0, shrouded.1), false),
            ];
            for t in [0, 15, 30, 60, 1550, 1660] {
                let visible: Vec<_> = world
                    .iter()
                    .filter(|(_, seen)| *seen && (t == 15 || t == 1660))
                    .map(|(at, _)| Contact {
                        kind: Kind::Yard,
                        at: *at,
                        priority: 9,
                        structure: true,
                    })
                    .collect();
                i.observe(t, h, &visible);
                actions.push(i.objective(h, Point::new(68, 53), 5, false, &visible));
            }
            assert!(shrouded.2 > 0);
            actions
        }
        assert_eq!(trace((61, 49, 3)), trace((22, 22, 120)));
    }
}
