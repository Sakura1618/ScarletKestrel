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

    pub fn deploy(&self, now: i32, at: Point, seen: &[Contact]) -> bool {
        seen.iter()
            .any(|c| (!c.structure || !self.advancing(now)) && c.at.distance2(at) <= DEPLOY_RADIUS2)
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
    pub fn observe(&mut self, now: i32, goal: Point, seen: &[Contact]) {
        if seen
            .iter()
            .any(|c| c.structure && !is_outpost(c) && c.at.distance2(goal) <= 225)
        {
            self.last_core = Some(now);
        }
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
    if matches!(c.kind, Kind::Tank | Kind::Ifv) {
        16
    } else {
        c.priority
    }
}

pub fn at_exit(at: Point, factory: Point) -> bool {
    at == factory.shift(2, 1)
}
