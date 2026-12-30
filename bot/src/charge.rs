//! Short movement orders through a visible infantry screen. No hidden route data.
use crate::{
    economy::Kind,
    strategy::{Contact, Point},
};

pub fn pass(
    from: Point,
    goal: Point,
    contacts: &[Contact],
    taken: &mut u64,
    radius: i32,
) -> Option<Point> {
    let target = contacts
        .iter()
        .take(40)
        .enumerate()
        .filter(|(_, c)| c.kind == Kind::Rifle && !c.structure && from.distance2(c.at) <= radius)
        .min_by_key(|(i, c)| {
            (
                from.distance2(c.at) + 30 * i32::from(*taken & (1 << i) != 0),
                c.at.distance2(goal),
                c.at,
            )
        })?;
    *taken |= 1 << target.0;
    let p = target.1.at;
    let dx = p.x - from.x;
    let dy = p.y - from.y;
    let extent = dx.abs().max(dy.abs()).max(1);
    let forward = p.shift(dx * 2 / extent, dy * 2 / extent);
    (forward.x > 0 && forward.y > 0).then_some(forward)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clear_infantry_ahead_only() {
        let start = Point::new(10, 14);
        let mark = start.shift(30, 0);
        let mut busy = 0;
        let enemy = Contact {
            at: start.shift(2, 0),
            kind: Kind::Rifle,
            ..Contact::default()
        };
        let other = Contact {
            at: start.shift(0, 3),
            ..enemy
        };
        assert_eq!(
            pass(start, mark, &[enemy, other], &mut busy, 36),
            Some(start.shift(4, 0))
        );
        assert_eq!(
            pass(start, mark, &[enemy, other], &mut busy, 36),
            Some(start.shift(0, 5))
        );
        assert!(
            pass(
                start,
                mark,
                &[Contact {
                    kind: Kind::Specialist,
                    ..enemy
                }],
                &mut busy,
                36
            )
            .is_none()
        );
        assert!(pass(start, mark, &[], &mut busy, 36).is_none());
        assert!(pass(start, mark, &[enemy], &mut busy, 2).is_none());
    }
}
