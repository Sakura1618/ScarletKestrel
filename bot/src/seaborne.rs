//! Known weapon envelopes in squared cells. The engine selects weapons,
//! validates the shot and enforces torpedo, aircraft and missile cooldowns.
use crate::{economy::Kind, faction::Faction, strategy::Point};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Vessel {
    Carrier,
    Dreadnought,
    Boomer,
    Destroyer,
    Submarine,
}
impl Vessel {
    pub fn for_hull(own: Faction, hull: Kind) -> Option<Self> {
        Some(match (own, hull) {
            (Faction::Allied, Kind::Heavy) => Self::Carrier,
            (Faction::Soviet, Kind::Heavy) => Self::Dreadnought,
            (Faction::Yuri, Kind::Heavy) => Self::Boomer,
            (Faction::Allied, Kind::Ship) => Self::Destroyer,
            (Faction::Soviet, Kind::Ship) => Self::Submarine,
            _ => return None,
        })
    }
    pub fn in_reach(self, kind: Kind, underwater_type: bool, d2: i32) -> bool {
        if kind == Kind::Aircraft {
            return false;
        }
        let sea = matches!(kind, Kind::Ship | Kind::Heavy | Kind::Dock);
        match self {
            Self::Carrier => !underwater_type && d2 <= 625,
            Self::Dreadnought => !underwater_type && (64..=625).contains(&d2),
            Self::Boomer if sea => d2 <= 49,
            Self::Boomer => (64..=400).contains(&d2),
            Self::Destroyer => d2 <= 64,
            Self::Submarine => sea && d2 <= 49,
        }
    }
    pub fn too_close(self, kind: Kind, d2: i32) -> bool {
        d2 < 64
            && kind != Kind::Aircraft
            && (self == Self::Dreadnought
                || (self == Self::Boomer && !matches!(kind, Kind::Dock | Kind::Ship | Kind::Heavy)))
    }
}

/// Prefer a firing position about eleven cells out when inside minimum range.
/// Only cells from a player-visible, navigable-water query may enter here.
pub fn water_score(at: Point, objective: Point, p: Point, withdraw: bool) -> Option<(i32, Point)> {
    let travel = at.distance2(p);
    if travel <= 4 {
        return None;
    }
    let d = p.distance2(objective);
    let old = at.distance2(objective);
    if withdraw {
        if d <= old + 2 {
            return None;
        }
        let penalty = if d < 64 {
            500 + 4 * (64 - d)
        } else {
            (d - 121).abs()
        };
        Some((penalty * 4 + travel, p))
    } else if d + 2 < old {
        Some((d, p))
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{Vessel::*, *};
    #[test]
    fn different_orders_for_submarines_and_land_targets() {
        assert!(Destroyer.in_reach(Kind::Ship, true, 64));
        assert!(!Carrier.in_reach(Kind::Ship, true, 16));
        assert!(!Dreadnought.in_reach(Kind::Heavy, true, 121));
        assert!(Dreadnought.in_reach(Kind::Yard, false, 625));
        assert!(Dreadnought.too_close(Kind::Power, 63));
        assert!(!Dreadnought.in_reach(Kind::Power, false, 63));
        assert!(Boomer.in_reach(Kind::Heavy, true, 49));
        assert!(!Boomer.in_reach(Kind::Heavy, false, 50));
        assert!(!Boomer.too_close(Kind::Heavy, 25));
        assert!(Boomer.too_close(Kind::Yard, 25));
        assert!(Boomer.in_reach(Kind::Yard, false, 400));
        assert!(!Submarine.in_reach(Kind::Factory, false, 25));
        assert!(Submarine.in_reach(Kind::Ship, false, 49));
        assert_eq!(Vessel::for_hull(Faction::Yuri, Kind::Ship), None);
    }
    #[test]
    fn a_missile_ship_can_back_out_or_continue_patrol() {
        let at = Point::new(20, 20);
        let target = at.shift(4, 0);
        let too_near = at.shift(-3, 0);
        let valid = at.shift(-7, 0);
        let choice = [too_near, valid, at.shift(3, 0), at]
            .into_iter()
            .filter_map(|p| water_score(at, target, p, true))
            .min();
        assert_eq!(choice.map(|x| x.1), Some(valid));
        assert_eq!(water_score(at, target, valid, false), None);
        assert!(water_score(at, target, at.shift(3, 0), false).is_some());
    }
}
