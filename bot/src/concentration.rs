//! A volley is planned once per observation. Every bit in a shooter mask
//! refers to a current owned rifle's slot, never a game or target identifier.
use crate::{
    economy::Kind,
    faction::Faction,
    strategy::{Contact, Point},
    volley::{SHOOTERS, TARGETS},
};

#[derive(Clone, Copy, Default)]
struct Opportunity {
    ready: u64,
    close: u64,
    threat: i32,
    shots: usize,
    centre: Point,
    index: usize,
}

#[derive(Default)]
pub struct Volley {
    table: [Opportunity; TARGETS],
    count: usize,
}

#[derive(Clone, Copy)]
pub struct Policy {
    pub formation: Faction,
    pub style: i32,
    pub reach: i32,
    pub margin: i32,
}

fn priority(foe: Contact, side: Option<Faction>, style: i32) -> (i32, i32) {
    match foe.kind {
        Kind::Rifle | Kind::Scout | Kind::Marksman | Kind::Specialist => (
            if style == 2 { 130 } else { 90 },
            if side == Some(Faction::Soviet) {
                20
            } else {
                25
            },
        ),
        Kind::Miner if side == Some(Faction::Soviet) => (if style == 3 { 159 } else { 75 }, 6),
        Kind::Tank | Kind::Support | Kind::Drone => (if style == 4 { 153 } else { 65 }, 6),
        Kind::Yard | Kind::Factory | Kind::Barracks => (if style == 5 { 155 } else { 32 }, 7),
        Kind::Power => (33, 18),
        Kind::Other if foe.structure => (if style == 6 { 158 } else { 82 }, 12),
        _ if foe.structure => (30, 8),
        _ => (20, 14),
    }
}
impl Volley {
    pub fn add(
        &mut self,
        units: &[Point],
        enemy: (usize, Contact, Option<Faction>, i32),
        policy: Policy,
    ) {
        self.add_shaped(units, enemy, policy, None);
    }
    pub fn add_shaped(
        &mut self,
        units: &[Point],
        enemy: (usize, Contact, Option<Faction>, i32),
        policy: Policy,
        occupied: Option<(i32, i32, i32)>,
    ) {
        let (index, c, tree, hp) = enemy;
        if hp <= 0 || index >= TARGETS || self.count >= TARGETS || c.kind == Kind::Aircraft {
            return;
        }
        let (w, h) = if c.structure {
            occupied
                .map(|v| (v.0, v.1))
                .or_else(|| tree.and_then(|s| s.foundation(c.kind)))
                .unwrap_or((1, 1))
        } else {
            (1, 1)
        };
        let center = Point::new(c.at.x * 2 + w - 1, c.at.y * 2 + h - 1);
        // Half-cell units, M1 Carbine and Psychic Jab respectively.
        let radius = if policy.formation == Faction::Soviet {
            8
        } else {
            9
        };
        let r = radius + if c.structure { (w + h) / 2 } else { 0 };
        let reach = r + policy.reach;
        let (mut ready, mut close) = (0u64, 0u64);
        for (i, p) in units.iter().take(SHOOTERS).enumerate() {
            let d = center.distance2(Point::new(2 * p.x, 2 * p.y));
            if d <= reach * reach {
                close |= 1 << i;
                if d <= r * r {
                    ready |= 1 << i;
                }
            }
        }
        if close == 0 {
            return;
        }
        let (weight, hit) = occupied
            .map(|v| (v.2, 12))
            .unwrap_or_else(|| priority(c, tree, policy.style));
        let hit = if policy.formation == Faction::Soviet {
            (hit * 3 / 5).max(1)
        } else {
            hit
        };
        let shots =
            ((100 * hp + hit * policy.margin - 1) / (hit * policy.margin).max(1)).max(1) as usize;
        let available = ready.count_ones() as usize;
        let killable = available >= shots;
        let bonus = if policy.style == 7 { 65 } else { 16 };
        let threat = weight + i32::from(killable) * bonus + (available.min(12) as i32)
            - (shots.min(22) as i32);
        self.table[self.count] = Opportunity {
            ready,
            close,
            centre: center,
            threat,
            index,
            shots,
        };
        self.count += 1;
    }
    pub fn assign(&mut self) -> [u64; TARGETS] {
        let mut result = [0u64; TARGETS];
        let mut free = !0u64;
        let rows = &mut self.table[..self.count];
        rows.sort_unstable_by_key(|o| (-o.threat, o.centre, o.index));
        // First distribute shooters who can already fire. Then close gaps and
        // allocate any excess in-range fire, without sacrificing another shot.
        for phase in 0..4 {
            for o in rows.iter() {
                let mut choices = free
                    & if phase == 0 || phase == 2 {
                        o.ready
                    } else {
                        o.close
                    };
                let given = result[o.index].count_ones() as usize;
                let n = if phase >= 2 {
                    SHOOTERS
                } else {
                    o.shots.saturating_sub(given)
                };
                for _ in 0..n {
                    if choices == 0 {
                        break;
                    }
                    let bit = choices.isolate_lowest_one();
                    result[o.index] |= bit;
                    free &= !bit;
                    choices &= !bit;
                }
            }
        }
        result
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const RULE: Policy = Policy {
        formation: Faction::Yuri,
        style: 1,
        reach: 6,
        margin: 100,
    };
    #[test]
    fn conscripts_reserve_more_shots_for_the_same_armored_trooper() {
        let at = Point::new(40, 30);
        let troops = [at; 12];
        let target = Contact {
            kind: Kind::Rifle,
            at: at.shift(4, 0),
            ..Contact::default()
        };
        let mut fire = Volley::default();
        fire.add(
            &troops,
            (0, target, Some(Faction::Soviet), 120),
            Policy {
                formation: Faction::Soviet,
                ..RULE
            },
        );
        fire.add(&troops, (1, target, Some(Faction::Soviet), 120), RULE);
        assert_eq!(fire.table[0].shots, 10);
        assert_eq!(fire.table[1].shots, 6);
    }
    #[test]
    fn reserves_finishing_fire_then_fills_open_slots() {
        let p = Point::new(14, 20);
        let c = Contact {
            kind: Kind::Rifle,
            at: p.shift(3, 0),
            ..Contact::default()
        };
        let troops = [p; 6];
        let mut fire = Volley::default();
        fire.add(&troops, (0, c, Some(Faction::Soviet), 18), RULE);
        fire.add(&troops, (1, c, Some(Faction::Soviet), 120), RULE);
        let orders = fire.assign();
        assert_eq!(orders[0].count_ones(), 1);
        assert_eq!(orders[1].count_ones(), 5);
        assert_eq!(orders[0] & orders[1], 0);
    }
    #[test]
    fn no_shooters_reserved_for_unseen_or_distant_objects() {
        let p = Point::new(14, 20);
        let troops = [p; 3];
        let mut v = Volley::default();
        let c = Contact {
            kind: Kind::Tank,
            at: p.shift(18, 0),
            ..Contact::default()
        };
        v.add(&troops, (3, c, None, 100), RULE);
        v.add(&troops, (1, Contact { at: p, ..c }, None, 0), RULE);
        assert_eq!(v.assign(), [0; TARGETS]);
    }
}
