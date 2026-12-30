//! Pure build decisions. Occupancy, cost and prerequisites stay with the host.
use crate::strategy::Point;

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Kind {
    Mcv,
    Yard,
    Power,
    Barracks,
    Refinery,
    Factory,
    Miner,
    Dog,
    Tank,
    Ifv,
    Gi,
    Air,
    Jet,
    Guardian,
    Patriot,
    Pill,
    Seal,
    Lab,
    Prism,
    Mirage,
    Fort,
    Engineer,
    Orca,
    Purifier,
    Other,
}

pub const TYPES: [&str; 24] = [
    "AMCV", "GACNST", "GAPOWR", "GAPILE", "GAREFN", "GAWEAP", "CMIN", "ADOG", "MTNK", "FV", "E1",
    "AMRADR", "JUMPJET", "GGI", "NASAM", "GAPILL", "GHOST", "GATECH", "SREF", "MGTK", "BFRT",
    "ENGINEER", "ORCA", "GAOREP",
];

impl Kind {
    pub const ALL: [Self; 24] = [
        Self::Mcv,
        Self::Yard,
        Self::Power,
        Self::Barracks,
        Self::Refinery,
        Self::Factory,
        Self::Miner,
        Self::Dog,
        Self::Tank,
        Self::Ifv,
        Self::Gi,
        Self::Air,
        Self::Jet,
        Self::Guardian,
        Self::Patriot,
        Self::Pill,
        Self::Seal,
        Self::Lab,
        Self::Prism,
        Self::Mirage,
        Self::Fort,
        Self::Engineer,
        Self::Orca,
        Self::Purifier,
    ];
}

#[derive(Default, Copy, Clone, Debug, PartialEq, Eq)]
pub struct Base {
    pub power: i32,
    pub barracks: i32,
    pub refineries: i32,
    pub factories: i32,
    pub miners: i32,
    pub tanks: i32,
    pub dogs: i32,
    pub ifvs: i32,
    pub air: i32,
    pub jets: i32,
    pub labs: i32,
    pub prisms: i32,
    pub mirages: i32,
    pub purifiers: i32,
    pub reserve: i32,
    pub cash: i32,
}

impl Base {
    pub fn add(&mut self, kind: Kind) {
        match kind {
            Kind::Power => self.power += 1,
            Kind::Barracks => self.barracks += 1,
            Kind::Refinery => self.refineries += 1,
            Kind::Factory => self.factories += 1,
            Kind::Miner => self.miners += 1,
            Kind::Tank => self.tanks += 1,
            Kind::Dog => self.dogs += 1,
            Kind::Ifv => self.ifvs += 1,
            Kind::Air => self.air += 1,
            Kind::Jet => self.jets += 1,
            Kind::Lab => self.labs += 1,
            Kind::Prism => self.prisms += 1,
            Kind::Mirage => self.mirages += 1,
            Kind::Purifier => self.purifiers += 1,
            _ => {}
        }
    }

    pub fn building(self) -> Option<Kind> {
        use Kind::*;
        if self.power == 0 || self.reserve < 0 {
            return Some(Power);
        }
        if self.barracks == 0 {
            return Some(Barracks);
        }
        if self.refineries == 0 {
            return Some(Refinery);
        }
        if self.factories == 0 {
            return Some(Factory);
        }
        if self.refineries < 2 {
            return Some(if self.reserve < 50 { Power } else { Refinery });
        }
        if self.air == 0 {
            return Some(Air);
        }
        if self.labs == 0 {
            return Some(if self.reserve < 100 { Power } else { Lab });
        }
        if self.refineries < 2 || (self.refineries < 3 && self.miners < 4 && self.cash >= 1200) {
            return Some(if self.reserve < 50 { Power } else { Refinery });
        }
        if self.miners >= 3 && self.factories < 2 && self.cash >= 1600 {
            return Some(if self.reserve < 25 { Power } else { Factory });
        }
        None
    }

    pub fn vehicle(self, imminent: bool) -> Kind {
        if self.miners == 0
            || (!imminent && self.miners < 2)
            || (!imminent && self.miners < 4 && self.tanks >= 3 && self.cash > 1100)
        {
            Kind::Miner
        } else if self.labs > 0 {
            if self.mirages < 2 * (self.prisms + 1) {
                Kind::Mirage
            } else {
                Kind::Prism
            }
        } else if self.tanks >= 6 && self.ifvs == 0 && self.cash > 600 {
            Kind::Ifv
        } else {
            Kind::Tank
        }
    }
}

/// Reward a short miner commute. Keep the central traffic lane open.
/// All coordinates come from revealed cells or the public starts.
pub fn site_cost(kind: Kind, at: Point, home: Point, ore: Option<Point>, outward: Point) -> i32 {
    let center = at.shift(1, 1);
    let d = center.distance2(home);
    let radial = (d - 22).abs();
    let ore_dist = ore.map_or(80, |p| p.distance2(at.shift(1, 2)));
    match kind {
        Kind::Refinery => ore_dist * 10 + radial,
        Kind::Factory => center.distance2(outward) / 8 + radial * 3 + (25 - ore_dist).max(0) * 5,
        Kind::Barracks => center.distance2(outward) / 12 + radial * 3 + (36 - ore_dist).max(0) * 4,
        _ => radial * 2 + (60 - ore_dist).max(0) * 5 - center.distance2(outward) / 24,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_repair_and_loss_of_power() {
        let mut b = Base {
            cash: 10000,
            reserve: 200,
            ..Base::default()
        };
        for item in [
            Kind::Power,
            Kind::Barracks,
            Kind::Refinery,
            Kind::Factory,
            Kind::Refinery,
            Kind::Air,
        ] {
            assert_eq!(b.building(), Some(item));
            b.add(item);
        }
        b.reserve = -1;
        assert_eq!(b.building(), Some(Kind::Power));
        b.reserve = 70;
        b.factories = 0;
        assert_eq!(b.building(), Some(Kind::Factory));
        b.miners = 0;
        assert_eq!(b.vehicle(true), Kind::Miner);
    }

    #[test]
    fn prefer_known_ore_for_refinery() {
        let h = Point::new(20, 30);
        let cost = |x| {
            site_cost(
                Kind::Refinery,
                h.shift(x, 0),
                h,
                Some(h.shift(8, 0)),
                h.shift(0, 40),
            )
        };
        assert!(cost(3) < cost(-3));
    }
}
