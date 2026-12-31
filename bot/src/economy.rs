//! Pure build decisions. Occupancy, cost and prerequisites stay with the host.
use crate::strategy::Point;
use crate::tuning::{ARMOR, EXPANSION_DEADLINE};

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum Kind {
    Mcv,
    Yard,
    Power,
    Barracks,
    Refinery,
    Factory,
    Miner,
    Scout,
    Tank,
    Support,
    Rifle,
    Engineer,
    Dock,
    Ship,
    Radar,
    Lab,
    Heavy,
    Aircraft,
    Specialist,
    Drone,
    Siege,
    Marksman,
    Turret,
    Advanced,
    Industry,
    #[default]
    Other,
}

impl Kind {
    pub const ALL: [Self; 25] = [
        Self::Mcv,
        Self::Yard,
        Self::Power,
        Self::Barracks,
        Self::Refinery,
        Self::Factory,
        Self::Miner,
        Self::Scout,
        Self::Tank,
        Self::Support,
        Self::Rifle,
        Self::Engineer,
        Self::Dock,
        Self::Ship,
        Self::Radar,
        Self::Lab,
        Self::Heavy,
        Self::Aircraft,
        Self::Specialist,
        Self::Drone,
        Self::Siege,
        Self::Marksman,
        Self::Turret,
        Self::Advanced,
        Self::Industry,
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
    pub scouts: i32,
    pub supports: i32,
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
            Kind::Scout => self.scouts += 1,
            Kind::Support => self.supports += 1,
            _ => {}
        }
    }

    /// Keep funding the first armor group without suppressing the opening refinery,
    /// emergency power or replacement miners. A stalled offensive cannot block expansion forever.
    pub fn prioritize_armor(self, now: i32, infantry: bool, launched: bool) -> bool {
        !infantry && !launched && self.tanks < ARMOR as i32 && now < EXPANSION_DEADLINE
    }

    pub fn building(self, prioritize_armor: bool) -> Option<Kind> {
        self.construct(prioritize_armor, 3)
    }

    pub fn construct(self, prioritize_armor: bool, barracks: i32) -> Option<Kind> {
        use Kind::*;
        if self.power == 0 || self.reserve < 0 {
            return Some(Power);
        }
        if self.barracks < barracks && (self.refineries == 0 || self.barracks == 0) {
            return Some(Barracks);
        }
        if self.refineries == 0 {
            return Some(Refinery);
        }
        if self.factories == 0 {
            return Some(Factory);
        }
        if self.refineries < 2 || (self.refineries < 3 && self.miners < 4 && self.cash >= 1200) {
            if self.reserve < 50 {
                return Some(Power);
            }
            return (!prioritize_armor).then_some(Refinery);
        }
        if self.miners >= 3 && self.factories < 2 && self.cash >= 1600 {
            return Some(if self.reserve < 25 { Power } else { Factory });
        }
        None
    }

    /// Only spend surplus cash on extra capacity, after established production.
    pub fn industry(self, limit: i32, reserve: i32) -> Option<Kind> {
        if self.miners < 3
            || self.factories < 2
            || self.factories >= limit
            || self.power == 0
            || self.reserve < 0
            || self.cash < 2000 + reserve
        {
            return None;
        }
        Some(if self.reserve < 25 {
            Kind::Power
        } else {
            Kind::Factory
        })
    }

    pub fn vehicle(self, imminent: bool, prioritize_armor: bool) -> Kind {
        if self.miners == 0
            || (!imminent && self.miners < 2)
            || (!prioritize_armor
                && !imminent
                && self.miners < 4
                && self.tanks >= 3
                && self.cash > 1100)
        {
            Kind::Miner
        } else if self.tanks >= 6 && self.supports == 0 && self.cash > 600 {
            Kind::Support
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
        Kind::Dock => center.distance2(outward) + radial / 3,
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
    fn a_factory_extension_respects_reserve_and_power() {
        let b = Base {
            cash: 3500,
            miners: 3,
            power: 2,
            factories: 2,
            reserve: 25,
            ..Base::default()
        };
        assert_eq!(b.industry(3, 1500), Some(Kind::Factory));
        assert_eq!(b.industry(2, 1000), None);
        assert_eq!(b.industry(3, 1501), None);
        assert_eq!(
            Base { reserve: 24, ..b }.industry(3, 1500),
            Some(Kind::Power)
        );
        assert_eq!(Base { miners: 2, ..b }.industry(3, 1500), None);
        assert_eq!(Base { factories: 1, ..b }.industry(3, 0), None);
    }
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
            Kind::Barracks,
            Kind::Barracks,
            Kind::Refinery,
            Kind::Factory,
            Kind::Refinery,
        ] {
            assert_eq!(b.building(false), Some(item));
            b.add(item);
        }
        b.reserve = -1;
        assert_eq!(b.building(false), Some(Kind::Power));
        b.reserve = 70;
        b.factories = 0;
        assert_eq!(b.building(false), Some(Kind::Factory));
        b.miners = 0;
        assert_eq!(b.vehicle(true, false), Kind::Miner);
    }

    #[test]
    fn armor_reserve_has_a_clear_end_and_recovery_path() {
        let mut b = Base {
            cash: 3200,
            reserve: 100,
            power: 1,
            barracks: 3,
            refineries: 1,
            factories: 1,
            miners: 2,
            tanks: 3,
            ..Base::default()
        };
        assert!(b.prioritize_armor(5000, false, false));
        assert!(!b.prioritize_armor(5000, true, false));
        assert!(!b.prioritize_armor(5000, false, true));
        assert!(!b.prioritize_armor(EXPANSION_DEADLINE, false, false));
        assert_eq!(b.building(true), None);
        assert_eq!(b.vehicle(false, true), Kind::Tank);
        assert_eq!(b.vehicle(false, false), Kind::Miner);
        b.tanks = ARMOR as i32;
        assert!(!b.prioritize_armor(5000, false, false));
        assert_eq!(b.building(false), Some(Kind::Refinery));
        b.tanks = 0;
        b.miners = 1;
        assert_eq!(b.vehicle(false, true), Kind::Miner);
        b.miners = 0;
        assert_eq!(b.vehicle(true, true), Kind::Miner);
        b.refineries = 0;
        assert_eq!(b.building(true), Some(Kind::Refinery));
        b.reserve = -1;
        assert_eq!(b.building(true), Some(Kind::Power));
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
