//! Spread a long march over three approach lanes and rejoin near the objective.
//! Orders use only own current positions and a public or observed destination.
use crate::strategy::Point;

pub struct Formation {
    pub lanes: [u8; 64],
    pub points: [Point; 3],
}

impl Formation {
    pub fn plan(
        home: Point,
        goal: Point,
        positions: &[Point],
        width: i32,
        rejoin: i32,
        shares: usize,
    ) -> Self {
        let (dx, dy) = (goal.x - home.x, goal.y - home.y);
        let len = home.distance2(goal).isqrt().max(1);
        let flank = |sign: i32| {
            let p = goal.shift(-sign * width * dy / len, sign * width * dx / len);
            if p.x > 0 && p.y > 0 { p } else { goal }
        };
        let mut result = Self {
            lanes: [1; 64],
            points: [flank(-1), goal, flank(1)],
        };
        let mut by_side = [(0, 0usize); 64];
        let mut n = 0;
        for (i, p) in positions.iter().enumerate().take(64) {
            if p.distance2(goal) <= rejoin * rejoin {
                continue;
            }
            by_side[n] = ((p.y - home.y) * dx - (p.x - home.x) * dy, i);
            n += 1;
        }
        let count = n / shares.max(2);
        if count >= 2 {
            by_side[..n].sort_unstable();
            for j in 0..count {
                result.lanes[by_side[j].1] = 0;
                result.lanes[by_side[n - j - 1].1] = 2;
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn approach_is_relative_and_does_not_pull_back_the_lead() {
        let h = Point::new(20, 30);
        let g = h.shift(50, 0);
        let pos = [
            g,
            h.shift(0, 4),
            h.shift(0, 8),
            h.shift(0, 0),
            h.shift(0, -4),
            h.shift(0, -6),
            h.shift(0, -1),
        ];
        let plan = Formation::plan(h, g, &pos, 8, 12, 3);
        assert_eq!(&plan.lanes[..7], &[1, 2, 2, 1, 0, 0, 1]);
        assert_eq!(plan.points, [g.shift(0, -8), g, g.shift(0, 8)]);
        let rot = |p: Point| Point::new(100 - p.y, p.x);
        let b = Formation::plan(rot(h), rot(g), &pos.map(rot), 8, 12, 3);
        assert_eq!(plan.lanes, b.lanes);
        assert_eq!(plan.points.map(rot), b.points);
    }
}
