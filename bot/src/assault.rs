//! Decisions on player observations. No host handles, scenario metadata or opponent state.
use crate::economy::Kind;
use crate::strategy::{Contact, Point};
use crate::tuning::*;

/// Track the fire of the *group*. Nothing here identifies individual enemy units.
#[derive(Clone, Copy, Debug, Default)]
pub struct Line {
    quiet_frames: i32,
    advance_until: i32,
}

impl Line {
    /// Called at the 12-frame maneuver cadence. Rearming is only a proxy for fire.
    pub fn sample(&mut self, now: i32, deployed: usize, rearming: usize) -> bool {
        if self.advancing(now) {
            return false;
        }
        if deployed < 4 || rearming * 5 > deployed {
            self.quiet_frames = 0;
            return false;
        }
        self.quiet_frames += 12;
        if self.quiet_frames < DRILL {
            return false;
        }
        self.quiet_frames = 0;
        self.advance_until = now + STEP;
        true
    }

    pub fn advancing(&self, now: i32) -> bool {
        now < self.advance_until
    }

    /// Approximate direct-fire reach with quarter cells and the visible
    /// building's public footprint. The host alone determines range and line of fire.
    pub fn reaches(
        &self,
        now: i32,
        at: Point,
        c: Contact,
        size: Option<(i32, i32)>,
        margin: i32,
    ) -> bool {
        if !c.structure {
            return at.distance2(c.at) <= DEPLOY_RADIUS2;
        }
        if self.advancing(now) {
            return false;
        }
        let (w, h) = size.unwrap_or((1, 1));
        let x = 4 * (c.at.x - at.x) + 2 * (w - 1);
        let y = 4 * (c.at.y - at.y) + 2 * (h - 1);
        let r = 20 + w + h - margin;
        x * x + y * y <= r * r
    }

    pub fn deploy(&self, now: i32, at: Point, seen: &[Contact]) -> bool {
        self.deploy_with_radius(now, at, seen, DEPLOY_RADIUS2)
    }

    pub fn deploy_with_radius(&self, now: i32, at: Point, seen: &[Contact], radius2: i32) -> bool {
        seen.iter()
            .any(|c| (!c.structure || !self.advancing(now)) && c.at.distance2(at) <= radius2)
    }
}

#[derive(Copy, Clone, Debug)]
struct Leg {
    bend: Point,
    since: i32,
}

#[derive(Debug, Default)]
pub struct Approach {
    active: Option<Leg>,
    closest: Option<(i32, i32)>,
    turned: bool,
    breached: bool,
    last_core: Option<i32>,
}

pub struct Force<'a> {
    pub home: Point,
    pub goal: Point,
    pub live: usize,
    pub idle: usize,
    pub riflemen: &'a [Point],
    pub attacks: i32,
    pub committed: bool,
    pub found: bool,
}

/// Signals travel out to the order scheduler and the diagnostic log.
pub struct Maneuver {
    pub destination: Point,
    pub flank: Option<(Point, Point, i32)>,
    pub turned: Option<(usize, i32)>,
    pub diverted: bool,
    pub breach: bool,
    pub search: Option<(bool, bool)>,
}

fn is_outpost(c: &Contact) -> bool {
    c.structure && c.kind == Kind::Other
}

fn flank(home: Point, goal: Point, seen: &[Contact]) -> Option<(Point, Point, i32)> {
    let (dx, dy) = (goal.x - home.x, goal.y - home.y);
    let len = home.distance2(goal).isqrt().max(1);
    // Dot and cross products give longitudinal and lateral distance along the approach.
    let threat = seen
        .iter()
        .filter(|c| {
            is_outpost(c)
                && (goal.x - c.at.x) * dx + (goal.y - c.at.y) * dy > 10 * len
                && c.at.distance2(home) < len * len
                && ((c.at.x - home.x) * dy - (c.at.y - home.y) * dx).abs() <= BAND * len
        })
        .min_by_key(|c| (c.at.distance2(home), c.at))?;
    let exposed = seen.iter().any(|c| {
        c.structure
            && matches!(c.kind, Kind::Barracks | Kind::Power)
            && (c.at.y - goal.y) * dx - (c.at.x - goal.x) * dy >= 3 * len
    });
    let (side, width, back) = if exposed {
        (1, TURN, DEPTH)
    } else {
        (-1, WIDTH, BACK)
    };
    let bend = goal.shift(
        (-dx * back - side * dy * width) / len,
        (-dy * back + side * dx * width) / len,
    );
    // This is a movement request. There is no query for unseen terrain on the route.
    (bend.x > 0 && bend.y > 0).then_some((bend, threat.at, side))
}

impl Approach {
    pub fn direct(&mut self) {
        self.active = None;
        self.turned = true;
    }

    pub fn observe(&mut self, now: i32, goal: Point, seen: &[Contact]) {
        if seen
            .iter()
            .any(|c| c.structure && !is_outpost(c) && c.at.distance2(goal) <= 225)
        {
            self.last_core = Some(now);
        }
    }

    /// Measure advance of the first group instead of trusting a lone scout.
    pub fn abort_stall(
        &mut self,
        now: i32,
        troops: &[Point],
        delay: i32,
        minimum: i32,
    ) -> Option<(i32, i32)> {
        let leg = self.active?;
        if delay == 0 || troops.len() < 4 {
            return None;
        }
        let mut near = [i32::MAX; 4];
        for at in troops {
            let distance = at.distance2(leg.bend);
            if let Some(i) = near.iter().position(|d| *d > distance) {
                near[i..].rotate_right(1);
                near[i] = distance;
            }
        }
        let left = near[3].isqrt();
        let (record, at) = self.closest.get_or_insert((left, now));
        if left < *record {
            *record = left;
            *at = now;
        }
        if now - leg.since < minimum || now - *at < delay || near[3] <= 49 {
            return None;
        }
        self.direct();
        self.closest = None;
        Some((left, now - leg.since))
    }

    pub fn plan(
        &mut self,
        now: i32,
        nominal: Point,
        seen: &[Contact],
        force: &Force<'_>,
    ) -> Maneuver {
        let home = force.home;
        let goal = force.goal;
        let mut out = Maneuver {
            destination: nominal,
            flank: None,
            turned: None,
            diverted: false,
            breach: false,
            search: None,
        };
        if self.active.is_none()
            && !self.turned
            && force.attacks < 7
            && let Some(start) = flank(home, goal, seen)
        {
            self.closest = None;
            self.active = Some(Leg {
                bend: start.0,
                since: now,
            });
            out.flank = Some(start);
        }
        if let Some(Leg { bend, since }) = self.active {
            let reached = force
                .riflemen
                .iter()
                .filter(|p| p.distance2(bend) <= 49)
                .count();
            let elapsed = now - since;
            let stalled = elapsed >= 120 && force.idle * 2 >= force.live;
            out.diverted = seen
                .iter()
                .any(|c| is_outpost(c) && c.at.distance2(bend) <= 64);
            if stalled || out.diverted || reached >= QUORUM || elapsed >= 2400 {
                self.active = None;
                self.turned = true;
                out.turned = Some((reached, elapsed));
            } else {
                out.destination = bend;
            }
        }
        if self.turned && nominal.distance2(goal) > 100 {
            out.destination = goal;
        }
        if !force.committed || !force.found {
            return out;
        }
        if !self.breached
            && force
                .riflemen
                .iter()
                .filter(|p| p.distance2(goal) <= 144)
                .count()
                >= 3
        {
            self.breached = true;
            out.breach = true;
        }
        if !self.breached {
            return out;
        }
        if seen.iter().any(|v| v.structure) {
            // Don't draw the whole force away after a brief gap in core sightings.
            if self.last_core.is_some_and(|t| now - t >= SECURE) {
                out.destination = nominal;
            }
            return out;
        }
        let threat = seen
            .iter()
            .filter(|v| v.at.distance2(home) < 900)
            .min_by_key(|v| (v.at.distance2(home), v.at));
        let economic = seen
            .iter()
            .filter(|v| matches!(v.kind, Kind::Miner | Kind::Mcv))
            .min_by_key(|v| (v.at.distance2(goal), v.at));
        if let Some(v) = threat.or(economic) {
            out.destination = v.at;
        } else {
            // Explore around the public objective without consulting a map file.
            let (x, y) = [(0, 1), (1, 0), (0, -1), (-1, 0)][((now / 540) % 4) as usize];
            let at = goal.shift(x * 14, y * 14);
            if at.x > 0 && at.y > 0 {
                out.destination = at;
            }
        }
        out.search = Some((threat.is_some(), economic.is_some()));
        out
    }
}

pub fn armor_priority(c: Contact) -> i32 {
    if matches!(c.kind, Kind::Tank | Kind::Support) {
        16
    } else {
        c.priority
    }
}

pub fn at_exit(at: Point, factory: Point) -> bool {
    at == factory.shift(2, 1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::strategy::building_score;

    const HOME: Point = Point::new(50, 60);
    const GOAL: Point = Point::new(110, 60);
    fn building(kind: Kind, at: Point) -> Contact {
        Contact {
            kind,
            at,
            structure: true,
            priority: building_score(kind),
        }
    }
    fn unit(kind: Kind, at: Point) -> Contact {
        Contact {
            kind,
            at,
            structure: false,
            priority: 2,
        }
    }
    fn force(riflemen: &[Point]) -> Force<'_> {
        Force {
            home: HOME,
            goal: GOAL,
            live: riflemen.len(),
            idle: 0,
            riflemen,
            attacks: 1,
            committed: true,
            found: true,
        }
    }
    fn obstacle() -> Contact {
        building(Kind::Other, HOME.shift(40, 0))
    }

    #[test]
    fn a_bend_requires_a_visible_obstacle_on_the_approach() {
        assert_eq!(flank(HOME, GOAL, &[]), None);
        assert_eq!(flank(HOME, GOAL, &[unit(Kind::Other, obstacle().at)]), None);
        assert_eq!(
            flank(HOME, GOAL, &[building(Kind::Power, obstacle().at)]),
            None
        );
        for p in [
            HOME.shift(40, BAND + 2),
            GOAL.shift(-3, 0),
            GOAL.shift(10, 0),
        ] {
            assert_eq!(flank(HOME, GOAL, &[building(Kind::Other, p)]), None);
        }
        assert_eq!(
            flank(HOME, GOAL, &[obstacle()]).unwrap().0,
            GOAL.shift(-BACK, -WIDTH)
        );
    }

    #[test]
    fn a_visible_utility_flank_rotates_and_translates_with_the_formation() {
        let exposed = building(Kind::Barracks, GOAL.shift(0, 6));
        let plan = flank(HOME, GOAL, &[exposed, obstacle()]).unwrap();
        assert_eq!(plan.0, GOAL.shift(-DEPTH, TURN));
        assert_eq!(flank(HOME, GOAL, &[obstacle(), exposed]).unwrap(), plan);
        // Rotate by 90 degrees, then translate. No absolute cell can select a route.
        let rotate = |p: Point| Point::new(177 - p.y, 43 + p.x);
        let rotated = [exposed, obstacle()].map(|s| Contact {
            at: rotate(s.at),
            ..s
        });
        assert_eq!(
            flank(rotate(HOME), rotate(GOAL), &rotated).unwrap().0,
            rotate(plan.0)
        );
    }

    #[test]
    fn new_outpost_at_bend_diverts_once() {
        let mut plan = Approach::default();
        let f = force(&[HOME; 20]);
        let bend = plan.plan(200, GOAL, &[obstacle()], &f).destination;
        assert_ne!(bend, GOAL);
        let new = building(Kind::Other, bend.shift(0, 5));
        let turn = plan.plan(212, new.at, &[new], &f);
        assert!(turn.diverted);
        assert_eq!(turn.turned, Some((0, 12)));
        assert_eq!(turn.destination, GOAL);
        let next = plan.plan(224, GOAL, &[obstacle()], &f);
        assert!(next.flank.is_none() && !next.diverted);
    }

    #[test]
    fn stalled_order_and_arrival_both_finish_the_turn() {
        let mut plan = Approach::default();
        let mut f = force(&[HOME; 20]);
        let bend = plan.plan(100, GOAL, &[obstacle()], &f).destination;
        f.idle = 10;
        assert_eq!(plan.plan(208, GOAL, &[], &f).destination, bend);
        let turn = plan.plan(220, GOAL, &[], &f);
        assert_eq!(turn.turned, Some((0, 120)));
        assert!(!turn.diverted);
        let mut plan = Approach::default();
        let arrived = [bend; QUORUM];
        let close = force(&arrived);
        let turn = plan.plan(100, GOAL, &[obstacle()], &close);
        assert_eq!(turn.turned, Some((QUORUM, 0)));
        assert_eq!(turn.destination, GOAL);
    }

    #[test]
    fn weak_fire_must_be_sustained_and_cannot_suppress_close_defense() {
        let mut line = Line::default();
        for t in (0..DRILL - 12).step_by(12) {
            assert!(!line.sample(t, 5, 0));
        }
        assert!(!line.sample(DRILL, 5, 2));
        let mut started = 0;
        for t in (DRILL + 12..=2 * DRILL).step_by(12) {
            if line.sample(t, 5, 1) {
                started = t;
            }
        }
        assert_eq!(started, 2 * DRILL);
        let at = HOME.shift(2, 2);
        assert!(!line.deploy(started, HOME, &[building(Kind::Power, at)]));
        assert!(line.deploy(started, HOME, &[unit(Kind::Tank, at)]));
        assert!(line.deploy(started + STEP, HOME, &[building(Kind::Power, at)]));
        assert!(!line.deploy(started + STEP, HOME, &[]));
    }

    #[test]
    fn short_gap_in_core_sight_does_not_pull_troops_back_to_an_outpost() {
        let mut plan = Approach {
            turned: true,
            ..Approach::default()
        };
        let f = force(&[GOAL; 6]);
        let far = obstacle();
        plan.observe(100, GOAL, &[building(Kind::Yard, GOAL)]);
        plan.observe(400, GOAL, &[far]);
        assert_eq!(
            plan.plan(100 + SECURE - 1, far.at, &[far], &f).destination,
            GOAL
        );
        assert_eq!(
            plan.plan(100 + SECURE, far.at, &[far], &f).destination,
            far.at
        );
        plan.observe(100 + SECURE, GOAL, &[building(Kind::Factory, GOAL)]);
        assert_eq!(
            plan.plan(101 + SECURE, far.at, &[far], &f).destination,
            GOAL
        );
    }

    #[test]
    fn search_reacts_only_to_current_threats_and_resumes_when_sight_is_lost() {
        let mut plan = Approach::default();
        let f = force(&[GOAL; 4]);
        let raid = unit(Kind::Tank, HOME.shift(5, -3));
        let miner = unit(Kind::Miner, GOAL.shift(-8, 3));
        let a = plan.plan(100, GOAL, &[miner, raid], &f);
        assert!(a.breach);
        assert_eq!(a.destination, raid.at);
        assert_eq!(plan.plan(112, GOAL, &[miner], &f).destination, miner.at);
        assert_eq!(plan.plan(124, GOAL, &[], &f).destination, GOAL.shift(0, 14));
        assert_eq!(plan.plan(540, GOAL, &[], &f).destination, GOAL.shift(14, 0));
    }

    #[test]
    fn armor_prefers_active_threats_and_waits_for_the_factory_exit() {
        assert!(at_exit(HOME.shift(2, 1), HOME));
        assert!(!at_exit(HOME.shift(4, 1), HOME));
        for kind in [Kind::Tank, Kind::Support] {
            assert!(
                armor_priority(unit(kind, GOAL)) > armor_priority(building(Kind::Factory, GOAL))
            );
        }
    }
}

#[cfg(test)]
mod mobility_tests {
    use super::*;

    #[test]
    fn a_single_forward_unit_does_not_conceal_a_stalled_group() {
        let p = Point::new(70, 70);
        let mut a = Approach {
            active: Some(Leg {
                bend: p,
                since: 400,
            }),
            ..Approach::default()
        };
        let mut units = [p.shift(15, 0); 6];
        units[0] = p;
        assert_eq!(a.abort_stall(600, &units, 288, 600), None);
        assert_eq!(a.abort_stall(910, &units, 288, 600), None);
        units[1..4].fill(p.shift(10, 0));
        assert_eq!(a.abort_stall(1000, &units, 288, 600), None);
        assert_eq!(a.abort_stall(1260, &units, 288, 600), None);
        assert_eq!(a.abort_stall(1300, &units, 288, 600), Some((10, 900)));
        assert_eq!(a.abort_stall(1600, &units, 288, 600), None);
        assert!(a.turned && a.active.is_none());
    }
}
