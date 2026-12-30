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
        "E1", "ENGINEER", "GAYARD", "DEST", "AMRADR", "GATECH", "CARRIER", "SHAD", "GGI", "ROBO",
        "SREF", "GHOST",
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
        "HYD",
        "NARADR",
        "NATECH",
        "DRED",
        "ZEP",
        "SHK",
        "DRON",
        "V3",
        "BORIS",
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
    ],
];

impl Faction {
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
        b.construct(priority, BARRACKS)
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
