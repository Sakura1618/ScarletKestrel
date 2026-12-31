//! Country technology is identified from an owned construction vehicle or yard.
//! Foreign unit roles are recognized solely while the unit can actually be seen.
use crate::economy::{Base, Kind};
use crate::tuning::*;

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq)]
pub enum Faction {
    #[default]
    Allied,
    Soviet,
    Yuri,
}

pub const ALL: [Faction; 3] = [Faction::Allied, Faction::Soviet, Faction::Yuri];
pub const TYPES: [[&str; Kind::ALL.len()]; 3] = [
    [
        "AMCV", "GACNST", "GAPOWR", "GAPILE", "GAREFN", "GAWEAP", "CMIN", "ADOG", "MTNK", "FV",
        "E1", "ENGINEER", "GAYARD", "DEST", "AMRADR", "GATECH", "CARRIER", "JUMPJET", "GGI",
        "ROBO", "SREF", "GHOST", "GAPILL", "BFRT", "GAOREP",
    ],
    [
        "SMCV",
        "NACNST",
        "NAPOWR",
        "NAHAND",
        "NAREFN",
        "NAWEAP",
        "HARV",
        "DOG",
        "HTNK",
        "HTK",
        "E2",
        "SENGINEER",
        "NAYARD",
        "SUB",
        "NARADR",
        "NATECH",
        "DRED",
        "ZEP",
        "SHK",
        "DRON",
        "V3",
        "BORIS",
        "NALASR",
        "APOC",
        "NANRCT",
    ],
    [
        "PCV",
        "YACNST",
        "YAPOWR",
        "YABRCK",
        "YAREFN",
        "YAWEAP",
        "SMIN",
        "BRUTE",
        "LTNK",
        "YTNK",
        "INIT",
        "YENGINEER",
        "YAYARD",
        "YHVR",
        "NAPSIS",
        "YATECH",
        "BSUB",
        "DISK",
        "YURI",
        "CAOS",
        "TELE",
        "VIRUS",
        "YAGGUN",
        "MIND",
        "NACLON",
    ],
];

impl Faction {
    /// The retail art definitions, in (rx, ry) order.
    pub fn foundation(self, k: Kind) -> Option<(i32, i32)> {
        Some(match k {
            Kind::Dock | Kind::Yard => (4, 4),
            Kind::Turret => (1, 1),
            Kind::Industry if self == Self::Yuri => (2, 2),
            Kind::Lab if self == Self::Soviet => (3, 3),
            Kind::Lab => (3, 2),
            Kind::Power if self == Self::Soviet => (3, 2),
            Kind::Barracks if self == Self::Yuri => (2, 3),
            Kind::Barracks | Kind::Radar if self == Self::Allied => (3, 2),
            Kind::Power | Kind::Barracks | Kind::Radar => (2, 2),
            Kind::Factory => (5, 3),
            Kind::Refinery if self == Self::Yuri => (2, 2),
            Kind::Refinery => (4, 3),
            _ => return None,
        })
    }

    pub fn rifle_limit(self, pressure: bool) -> i32 {
        match (self, pressure) {
            (Self::Allied, true) => WAVE_LIMIT,
            (Self::Allied, false) => RESERVE,
            (Self::Yuri, true) => YURI_FIELD,
            (Self::Yuri, false) => YURI_HOME,
            (_, true) => FIELD_RIFLES,
            (_, false) => HOME_RIFLES,
        }
    }

    pub fn wheel(self) -> i32 {
        match self {
            Self::Allied => WHEEL,
            Self::Soviet => SOVIET_WHEEL,
            Self::Yuri => YURI_WHEEL,
        }
    }

    pub fn push_until(self) -> i32 {
        match self {
            Self::Allied => ALLIED_PUSH,
            Self::Soviet => PUSH_UNTIL,
            Self::Yuri => YURI_PUSH,
        }
    }

    pub fn column(self) -> usize {
        if self == Self::Allied { ARMOR } else { COLUMN }
    }

    pub fn squad(self) -> usize {
        match self {
            Self::Allied => FIRST_GROUP,
            Self::Soviet => FIRST_SQUAD,
            Self::Yuri => YURI_SQUAD,
        }
    }

    pub fn scout_limit(self) -> i32 {
        if self == Self::Allied { 3 } else { SCOUTS }
    }

    pub fn building(self, b: Base, now: i32, pressure: bool, launched: bool) -> Option<Kind> {
        if self == Self::Allied {
            return b.building(b.prioritize_armor(now, pressure, launched));
        }
        let priority = !launched && now < EXPANSION_DEADLINE;
        if priority && b.refineries >= 1 && b.factories >= 1 && b.reserve >= 0 {
            return None;
        }
        b.construct(
            priority,
            if self == Self::Yuri {
                YURI_BARRACKS
            } else {
                BARRACKS
            },
        )
    }

    /// A refinery and a miner are separate assets in a truck economy.
    /// Yuri's mobile refinery changes form, so keep its normal construction plan.
    pub fn extension(self, base: Base, mixed: bool) -> Option<Kind> {
        if self == Self::Yuri {
            return None;
        }
        let retained = UNIT_BUFFER + if mixed { GUARD_CASH } else { 0 };
        base.industry(MOTOR_LIMIT, retained)
    }

    pub fn vehicle(
        self,
        b: Base,
        now: i32,
        pressure: bool,
        launched: bool,
        imminent: bool,
    ) -> Kind {
        if self == Self::Allied {
            return b.vehicle(imminent, b.prioritize_armor(now, pressure, launched));
        }
        if b.miners == 0 || (b.miners < MINERS && !imminent) {
            return Kind::Miner;
        }
        if b.supports < SCREEN && b.tanks < COLUMN as i32 {
            return Kind::Support;
        }
        if !launched && now < EXPANSION_DEADLINE {
            return Kind::Tank;
        }
        b.vehicle(imminent, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn optional_capacity_checks_actual_supply_and_economic_tree() {
        let base = Base {
            cash: 2000 + UNIT_BUFFER,
            power: 2,
            reserve: 50,
            factories: 2,
            miners: 4,
            ..Base::default()
        };
        for side in [Faction::Allied, Faction::Soviet] {
            assert_eq!(side.extension(base, false).is_some(), MOTOR_LIMIT > 2);
            assert_eq!(
                side.extension(base, true).is_some(),
                MOTOR_LIMIT > 2 && GUARD_CASH == 0
            );
            assert_eq!(
                side.extension(
                    Base {
                        cash: base.cash - 1,
                        ..base
                    },
                    false
                ),
                None
            );
            assert_eq!(
                side.extension(
                    Base {
                        cash: base.cash + GUARD_CASH,
                        ..base
                    },
                    true
                )
                .is_some(),
                MOTOR_LIMIT > 2
            );
        }
        assert_eq!(
            Faction::Yuri.extension(
                Base {
                    cash: 12000,
                    ..base
                },
                true
            ),
            None
        );
    }

    #[test]
    fn foundations_keep_public_axes_and_faction_variants() {
        assert_eq!(Faction::Allied.foundation(Kind::Barracks), Some((3, 2)));
        assert_eq!(Faction::Soviet.foundation(Kind::Barracks), Some((2, 2)));
        assert_eq!(Faction::Yuri.foundation(Kind::Barracks), Some((2, 3)));
        for f in ALL {
            assert_eq!(f.foundation(Kind::Factory), Some((5, 3)));
            assert_eq!(f.foundation(Kind::Dock), Some((4, 4)));
            assert_eq!(f.foundation(Kind::Rifle), None);
        }
    }
    #[test]
    fn role_lookup_covers_the_three_production_trees() {
        for f in ALL {
            let names = TYPES[f as usize];
            for (i, kind) in Kind::ALL.iter().enumerate() {
                assert_eq!(*kind as usize, i);
                assert!(!names[i].is_empty());
            }
        }
        assert_eq!(TYPES[Faction::Yuri as usize][Kind::Miner as usize], "SMIN");
        assert_eq!(TYPES[Faction::Soviet as usize][Kind::Tank as usize], "HTNK");
    }
}
