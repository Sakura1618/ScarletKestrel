//! Pick a small, relative step away from visible enemy infantry. No queries
//! are issued here. The observation adapter separately checks the destination.
use crate::{
    economy::Kind,
    strategy::{Contact, Point},
};

pub fn step(at: Point, home: Point, seen: &[Contact], radius2: i32, length: i32) -> Option<Point> {
    let mut force = (0, 0);
    let mut count = 0;
    for v in seen.iter().take(36) {
        if v.structure || !matches!(v.kind, Kind::Rifle | Kind::Scout | Kind::Specialist) {
            continue;
        }
        let d = v.at.distance2(at);
        if d > radius2 {
            continue;
        }
        let importance = 1 + (radius2 - d) / 3;
        force.0 += (at.x - v.at.x) * importance;
        force.1 += (at.y - v.at.y) * importance;
        count += 1;
    }
    if count == 0 {
        return None;
    }
    let fallback = (home.x - at.x, home.y - at.y);
    let extent = force.0.abs().max(force.1.abs());
    let mut direction = force;
    if extent == 0 {
        direction = fallback;
    }
    if direction.0 * fallback.0 + direction.1 * fallback.1 < 0 {
        return None;
    }
    let norm = direction.0.abs().max(direction.1.abs()).max(1);
    let point = at.shift(direction.0 * length / norm, direction.1 * length / norm);
    (point.x > 0 && point.y > 0 && point != at).then_some(point)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fallback_is_short_and_does_not_pursue_a_vanished_target() {
        let p = Point::new(40, 40);
        let home = p.shift(-20, 0);
        let c = Contact {
            kind: Kind::Rifle,
            at: p.shift(3, 0),
            ..Contact::default()
        };
        assert_eq!(step(p, home, &[c], 16, 2), Some(p.shift(-2, 0)));
        assert_eq!(step(p, home, &[], 16, 2), None);
        assert_eq!(
            step(
                p,
                home,
                &[Contact {
                    kind: Kind::Tank,
                    ..c
                }],
                16,
                2
            ),
            None
        );
        assert_eq!(
            step(
                p,
                home,
                &[Contact {
                    at: p.shift(-3, 0),
                    ..c
                }],
                16,
                2
            ),
            None
        );
        assert_eq!(step(p, home, &[c], 8, 2), None);
    }
}
