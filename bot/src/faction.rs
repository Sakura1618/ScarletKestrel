//! Country technology is identified from an owned construction vehicle or yard.
//! Foreign unit roles are recognized solely while the unit can actually be seen.
use crate::economy::Kind;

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
        "E1",
    ],
    [
        "SMCV", "NACNST", "NAPOWR", "NAHAND", "NAREFN", "NAWEAP", "HARV", "DOG", "HTNK", "HTK",
        "E2",
    ],
    [
        "PCV", "YACNST", "YAPOWR", "YABRCK", "YAREFN", "YAWEAP", "SMIN", "BRUTE", "LTNK", "YTNK",
        "INIT",
    ],
];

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
