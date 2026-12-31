//! A short lateral move away from the current tank position. The caller
//! verifies that every possible step is explored, passable and unobstructed.
use crate::strategy::Point;

pub fn options(home: Point, forward: Point, at: Point, hazard: Point, distance: i32) -> [Point; 3] {
    let (x, y) = (at.x - hazard.x, at.y - hazard.y);
    let (dx, dy) = (forward.x - home.x, forward.y - home.y);
    let side = if x * (-dy) + y * dx >= 0 { 1 } else { -1 };
    let shift = |ux: i32, uy: i32| {
        let n = ux.abs().max(uy.abs()).max(1);
        let p = at.shift(ux * distance / n, uy * distance / n);
        if p.x > 0 && p.y > 0 && p.distance2(hazard) > at.distance2(hazard) {
            p
        } else {
            at
        }
    };
    [
        shift(-dy * side, dx * side),
        shift(x, y),
        shift(dy * side, -dx * side),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn choose_a_side_away_from_a_tank_with_no_absolute_coordinates() {
        let h = Point::new(30, 40);
        let goal = h.shift(40, 0);
        let v = h.shift(12, 1);
        let s = h.shift(10, 0);
        let first = options(h, goal, s, v, 3);
        assert_eq!(first[0], s.shift(0, -3));
        let rot = |v: Point| Point::new(100 - v.y, v.x);
        assert_eq!(
            options(rot(h), rot(goal), rot(s), rot(v), 3),
            first.map(rot)
        );
        assert!(
            first
                .iter()
                .all(|&p| p == s || p.distance2(v) > s.distance2(v))
        );
        assert_ne!(options(h, goal, s, s, 2)[0], s);
    }
}
