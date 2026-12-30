//! Rank revealed mineral patches, keeping separate routes to the existing mines.
use crate::strategy::Point;

pub const CELLS: usize = 64;
pub const CENTERS: usize = 22;

/// Select an anchor for the regular Placeable search. Input is a current,
/// finite stream of player-visible ore values, with no raw map information.
pub fn field(
    home: Point,
    samples: &[(Point, i32)],
    mines: &[Point],
    overlap: i32,
) -> Option<(Point, i32)> {
    let mut best = None;
    let mut best_score = i32::MIN;
    for &(p, amount) in samples.iter().take(CENTERS) {
        let distance = p.distance2(home);
        let weight: i32 = samples
            .iter()
            .take(CELLS)
            .map(|&(q, v)| {
                let d = q.distance2(p);
                if d > 25 {
                    0
                } else {
                    v.clamp(0, 2048) * (26 - d) / 8
                }
            })
            .sum();
        let busy = mines
            .iter()
            .map(|q| (50 - q.distance2(p)).max(0))
            .sum::<i32>();
        let score = weight + amount.clamp(0, 2048) - distance * 24 - busy * overlap;
        if score > best_score || score == best_score && best.is_some_and(|v| p < v) {
            best_score = score;
            best = Some(p);
        }
    }
    best.map(|p| (p, best_score))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn nearby_rich_patches_with_multiple_mines() {
        let h = Point::new(50, 50);
        let poor = h.shift(4, 0);
        let rich = h.shift(-6, 0);
        let seen = [(poor, 100), (rich, 400), (rich.shift(0, 1), 450)];
        assert_eq!(field(h, &[], &[], 100), None);
        assert_eq!(field(h, &seen, &[], 0).unwrap().0, rich.shift(0, 1));
        assert_eq!(field(h, &seen, &[rich], 160).unwrap().0, poor);
        assert_eq!(field(h, &seen[..1], &[], 100).unwrap().0, poor);
    }
}
