//! One bounded infantry approach. Score both sides using only live sightings at commitment.
use crate::economy::Kind;
use crate::strategy::{Contact, Point};
use crate::tuning::{FORM_UP, OFFSET, SETBACK};

#[derive(Copy, Clone, Debug)]
struct Leg {
    begin: i32,
    via: Point,
    limit: i32,
}

#[derive(Default)]
pub struct Route {
    decided: bool,
    leg: Option<Leg>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Turn {
    Direct,
    Begin(Point),
    Rally(Point),
    End(usize, i32),
}

// Lateral clearance from a finite approach leg. Return a squared distance.
fn clearance(p: Point, a: Point, b: Point) -> i32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let len2 = a.distance2(b).max(1);
    let f = (p.x - a.x) * dx + (p.y - a.y) * dy;
    let q = f.clamp(0, len2);
    p.distance2(a.shift(dx * q / len2, dy * q / len2))
}

fn exposure(home: Point, goal: Point, via: Point, contacts: &[Contact]) -> i32 {
    contacts
        .iter()
        .map(|c| {
            let burden = match c.kind {
                Kind::Other if c.structure => 6,
                Kind::Miner | Kind::Support | Kind::Tank => 3,
                _ if c.structure => 0,
                _ => 1,
            };
            let first = (169 - clearance(c.at, home, via)).max(0);
            let second = (121 - clearance(c.at, via, goal)).max(0);
            burden * (first * 2 + second)
        })
        .sum()
}

fn choose(
    home: Point,
    goal: Point,
    contacts: &[Contact],
    width: i32,
    back: i32,
    safer: bool,
) -> Option<Point> {
    let len = home.distance2(goal).isqrt().max(1);
    let (dx, dy) = (goal.x - home.x, goal.y - home.y);
    [-1, 1]
        .into_iter()
        .map(|side| {
            goal.shift(
                (-dx * back - side * dy * width) / len,
                (-dy * back + side * dx * width) / len,
            )
        })
        .filter(|p| p.x > 0 && p.y > 0)
        .min_by_key(|p| {
            let risk = exposure(home, goal, *p, contacts);
            if safer { risk } else { -risk }
        })
}

/// If the scouts have seen only the forward screen, leave the approach
/// available for a response to subsequently spotted outposts.
pub fn entry(normal: i32, exception: i32, contacts: &[Contact]) -> i32 {
    if exception == 0
        || contacts.iter().any(|v| {
            v.structure
                && matches!(
                    v.kind,
                    Kind::Yard | Kind::Factory | Kind::Barracks | Kind::Power | Kind::Refinery
                )
        })
    {
        normal
    } else {
        exception - 1
    }
}

/// Without an exposed power target, take a wider line around multiple
/// hostile outposts. This is sampled only once at the initial deployment.
fn obscured_power(seen: &[Contact]) -> bool {
    !seen.iter().any(|c| c.structure && c.kind == Kind::Power)
        && seen
            .iter()
            .filter(|c| c.structure && c.kind == Kind::Other)
            .take(2)
            .count()
            == 2
}

impl Route {
    pub fn active(&self) -> bool {
        self.leg.is_some()
    }

    pub fn step(
        &mut self,
        now: i32,
        force: &crate::assault::Force<'_>,
        contacts: &[Contact],
        mode: i32,
        avoid_screen: bool,
    ) -> Turn {
        let (home, goal, group, idle) = (force.home, force.goal, force.riflemen, force.idle);
        if !self.decided {
            self.decided = true;
            if mode == 3 {
                return Turn::Direct;
            }
            let width = if avoid_screen && obscured_power(contacts) {
                crate::tuning::BYPASS_OFFSET
            } else {
                OFFSET
            };
            let Some(via) = choose(home, goal, contacts, width, SETBACK, mode == 1) else {
                return Turn::Direct;
            };
            let limit = 720 + 24 * home.distance2(via).isqrt();
            self.leg = Some(Leg {
                begin: now,
                via,
                limit,
            });
            return Turn::Begin(via);
        }
        if let Some(l) = self.leg {
            let elapsed = now - l.begin;
            let near = group.iter().filter(|u| u.distance2(l.via) <= 64).count();
            let exposed = contacts
                .iter()
                .any(|v| v.structure && v.kind == Kind::Other && v.at.distance2(l.via) <= 49);
            if near >= FORM_UP
                || elapsed >= l.limit
                || exposed
                || (elapsed >= 300 && idle * 2 >= group.len())
            {
                self.leg = None;
                return Turn::End(near, elapsed);
            }
            return Turn::Rally(l.via);
        }
        Turn::Direct
    }
}

/// Close gaps behind the lead elements before the last approach. The
/// rendezvous is computed once from the nearest *observed* line of contact.
#[derive(Default)]
pub struct Muster {
    started: bool,
    current: Option<Leg>,
}

impl Muster {
    pub fn active(&self) -> bool {
        self.current.is_some()
    }

    pub fn step(
        &mut self,
        now: i32,
        force: &crate::assault::Force<'_>,
        seen: &[Contact],
        setback: i32,
        share: usize,
        danger: i32,
    ) -> Turn {
        let home = force.home;
        if !self.started {
            self.started = true;
            let objective = force.goal;
            let d2 = objective.distance2(home);
            let front = seen
                .iter()
                .filter(|c| c.at.distance2(home) < d2 && clearance(c.at, home, objective) <= 196)
                .min_by_key(|c| (c.at.distance2(home), c.at))
                .map_or(objective, |c| c.at);
            let len = home.distance2(front).isqrt().max(1);
            if len < setback + 12 || force.riflemen.len() < 8 {
                return Turn::Direct;
            }
            let dx = front.x - home.x;
            let dy = front.y - home.y;
            let via = front.shift(-dx * setback / len, -dy * setback / len);
            self.current = Some(Leg {
                begin: now,
                via,
                limit: 600 + 22 * (len - setback),
            });
            return Turn::Begin(via);
        }
        if let Some(l) = self.current {
            let near = force
                .riflemen
                .iter()
                .filter(|u| u.distance2(l.via) <= 36)
                .count();
            let elapsed = now - l.begin;
            let hot = seen
                .iter()
                .any(|v| v.at.distance2(l.via) <= danger * danger);
            if hot
                || elapsed >= l.limit
                || (elapsed >= 300 && force.idle * 2 >= force.live)
                || near * 100 >= force.riflemen.len().max(1) * share
            {
                self.current = None;
                return Turn::End(near, elapsed);
            }
            return Turn::Rally(l.via);
        }
        Turn::Direct
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_cluster_merits_a_wider_arc_only_without_visible_power() {
        let outpost = Contact {
            structure: true,
            ..Contact::default()
        };
        let second = Contact {
            at: Point::new(2, 2),
            ..outpost
        };
        let power = Contact {
            kind: Kind::Power,
            ..outpost
        };
        assert!(!obscured_power(&[]));
        assert!(!obscured_power(&[outpost]));
        assert!(obscured_power(&[outpost, second]));
        assert!(!obscured_power(&[outpost, second, power]));
    }

    #[test]
    fn muster_ends_on_contact_or_concentration() {
        use crate::assault::Force;
        let a = Point::new(20, 20);
        let b = Point::new(90, 20);
        let line = Contact {
            at: Point::new(60, 20),
            kind: Kind::Rifle,
            ..Contact::default()
        };
        let p = Point::new(49, 20);
        let units = [a; 18];
        let mut force = Force {
            home: a,
            goal: b,
            live: 18,
            idle: 0,
            riflemen: &units,
            attacks: 0,
            committed: false,
            found: true,
        };
        let mut wait = Muster::default();
        assert_eq!(wait.step(0, &force, &[line], 11, 50, 7), Turn::Begin(p));
        assert_eq!(wait.step(200, &force, &[], 11, 50, 7), Turn::Rally(p));
        let open = Contact {
            at: p.shift(5, 2),
            ..line
        };
        // The same visible contact is outside a close-only rally perimeter.
        assert_eq!(wait.step(210, &force, &[open], 11, 50, 5), Turn::Rally(p));
        assert_eq!(
            wait.step(220, &force, &[open], 11, 50, 7),
            Turn::End(0, 220)
        );
        assert_eq!(wait.step(232, &force, &[], 11, 50, 7), Turn::Direct);
        let mut regroup = Muster::default();
        regroup.step(20, &force, &[line], 11, 50, 7);
        let ready = [p; 18];
        force.riflemen = &ready;
        assert_eq!(
            regroup.step(530, &force, &[], 11, 50, 7),
            Turn::End(18, 510)
        );
    }
    #[test]
    fn the_approach_is_selected_from_the_observed_screen() {
        assert_eq!(entry(3, 1, &[]), 0);
        let mut c = Contact {
            structure: true,
            ..Contact::default()
        };
        assert_eq!(entry(3, 1, &[c]), 0);
        c.kind = Kind::Factory;
        assert_eq!(entry(3, 1, &[c]), 3);
        assert_eq!(entry(3, 0, &[]), 3);
    }
    #[test]
    fn finite_segments_ignore_terrain_outside_the_stream() {
        let a = Point::new(30, 20);
        let b = a.shift(50, 0);
        assert_eq!(clearance(a.shift(-3, 0), a, b), 9);
        assert_eq!(clearance(b.shift(2, 1), a, b), 5);
        assert_eq!(clearance(a.shift(9, 4), a, b), 16);
        let contact = Contact {
            at: a.shift(20, -8),
            structure: true,
            ..Contact::default()
        };
        assert_eq!(
            choose(a, b, &[contact], 20, 10, true),
            Some(b.shift(-10, 20))
        );
        assert_eq!(
            choose(a, b, &[contact], 20, 10, false),
            Some(b.shift(-10, 20))
        );
        let a = a.shift(0, 30);
        let b = b.shift(0, 30);
        let c = Contact {
            at: contact.at.shift(0, 30),
            ..contact
        };
        assert_eq!(choose(a, b, &[c], 20, 10, false), Some(b.shift(-10, -20)));
        assert_eq!(choose(a, b, &[c], 20, 10, true), Some(b.shift(-10, 20)));
    }
}
