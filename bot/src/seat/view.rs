//! The only SDK read boundary. Never infer information from handle values,
//! operation counts, pagination cursors or refused reads.
use crate::catalog::Catalog;
use crate::economy::{Base, Kind};
use crate::faction::{ALL, Faction, TYPES};
use crate::strategy::{Contact, Point, building_score, scout_goal};
use vera20k_sdk::get;
use vera20k_sdk::prelude::*;

pub const MAX_OWN: usize = 96;
pub const MAX_SEEN: usize = 64;

#[derive(Copy, Clone)]
pub struct Own {
    pub actor: Techno,
    pub kind: Kind,
    pub at: Point,
    pub mission: i64,
}

pub struct Roster {
    pub base: Base,
    pub forward_asset: Option<Point>,
    pub wells: i32,
    entries: [Own; MAX_OWN],
    n: usize,
}

impl Roster {
    pub fn iter(&self) -> impl Iterator<Item = &Own> {
        self.entries[..self.n].iter()
    }
    pub fn get(&self, kind: Kind) -> Option<&Own> {
        self.iter().find(|e| e.kind == kind)
    }
}

#[derive(Copy, Clone)]
pub struct Live {
    pub underwater_type: bool,
    pub family: Option<Faction>,
    pub target: Techno,
    pub contact: Contact,
}

pub struct Sight {
    pub live: [Live; MAX_SEEN],
    pub n: usize,
}

pub struct View {
    pub me: House,
    types: [[TypeRef; Kind::ALL.len()]; 3],
    pub side: Faction,
    identified: bool,
    sites_of_interest: [TypeRef; 5],
    roles: Catalog<{ Kind::ALL.len() * ALL.len() }>,
    shelters: Catalog<{ super::shelters::TYPES.len() }>,
    fortifications: [TypeRef; 8],
    other_ships: [TypeRef; 6],
}

pub fn point(c: Cell) -> Point {
    Point::new(i32::from(c.x()), i32::from(c.y()))
}
pub fn cell(p: Point) -> Cell {
    Cell::at(p.x as u16, p.y as u16)
}

impl View {
    pub fn open() -> Option<Self> {
        let me = House(get(Global, Prop::SeatHouse).ok()?);
        // This runtime withholds even the seat's own controller metadata.
        // Never enumerate any objects on a compatibility seat.
        if me.is_none()
            || get(me, Prop::ControlDomains) != Err(Status::Refused)
            || get(me, Prop::Money).is_err()
        {
            return None;
        }
        let mut types = [[TypeRef(0); Kind::ALL.len()]; 3];
        for (tree, names) in types.iter_mut().zip(TYPES.iter()) {
            for (id, name) in tree.iter_mut().zip(names) {
                *id = TypeRef::techno_type(name).unwrap_or_default();
            }
        }
        Some(Self {
            me,
            types,
            side: Faction::Allied,
            identified: false,
            roles: Catalog::new(core::array::from_fn(|i| {
                types[i / Kind::ALL.len()][i % Kind::ALL.len()].0
            })),
            shelters: Catalog::new(super::shelters::TYPES.map(|(name, _, _)| {
                if crate::tuning::CLASSIFY > 0 {
                    TypeRef::techno_type(name).unwrap_or_default().0
                } else {
                    0
                }
            })),
            other_ships: ["SQD", "DLPH", "AEGIS", "LCRF", "SAPC", "HYD"]
                .map(|s| TypeRef::techno_type(s).unwrap_or_default()),
            fortifications: [
                "NABNKR", "NATBNK", "TESLA", "NAFLAK", "NAWALL", "GAWALL", "GASPYSAT", "ATESLA",
            ]
            .map(|s| {
                if crate::tuning::CLASSIFY > 0 {
                    TypeRef::techno_type(s).unwrap_or_default()
                } else {
                    TypeRef(0)
                }
            }),
            sites_of_interest: ["CAOILD", "CATHOSP", "CAMACH", "CAAIRP", "CAPOWR"]
                .map(|s| TypeRef::techno_type(s).unwrap_or_default()),
        })
    }

    pub fn own(&self, p: Prop) -> i64 {
        get(self.me, p).unwrap_or(0)
    }
    pub fn defeated(&self) -> bool {
        get(self.me, Prop::IsDefeated) != Ok(0)
    }
    pub fn ty(&self, k: Kind) -> TypeRef {
        self.types[self.side as usize]
            .get(k as usize)
            .copied()
            .unwrap_or_default()
    }
    pub fn kind(&self, ty: i64) -> Kind {
        self.role(ty).map_or(Kind::Other, |v| v.1)
    }
    fn role(&self, ty: i64) -> Option<(Faction, Kind)> {
        let i = self.roles.find(ty)?;
        Some((ALL[i / Kind::ALL.len()], Kind::ALL[i % Kind::ALL.len()]))
    }
    pub fn permitted(&self, k: Kind) -> bool {
        k != Kind::Other && !self.ty(k).is_none() && get(self.ty(k), Prop::Buildable) == Ok(1)
    }

    pub fn roster(&mut self, goal: Option<Point>) -> Roster {
        let mut out = Roster {
            forward_asset: None,
            wells: 0,
            base: Base {
                cash: self.own(Prop::Money) as i32,
                reserve: (self.own(Prop::PowerOutput) - self.own(Prop::PowerDrain)) as i32,
                ..Base::default()
            },
            entries: [Own {
                actor: Techno(0),
                kind: Kind::Other,
                at: Point::default(),
                mission: 0,
            }; MAX_OWN],
            n: 0,
        };
        let mut raw = [0; MAX_OWN];
        let mut query = Find::objects()
            .owned_by(self.me)
            .seen_by(self.me)
            .where_prop(Prop::OnMap, Op::Eq, 1);
        if let Ok((n, _)) = query.page(&mut raw, 0) {
            for &id in &raw[..n] {
                let actor = Techno(id);
                // An own-only property is required before accepting an actor.
                // A visible disguise cannot become one of our controllable actors.
                let Ok(mission) = get(actor, Prop::Mission) else {
                    continue;
                };
                let Ok(raw_cell) = get(actor, Prop::Cell) else {
                    continue;
                };
                let Ok(ty) = get(actor, Prop::Type) else {
                    continue;
                };
                if ty != 0 && ty == self.sites_of_interest[0].0 {
                    out.wells += 1;
                    continue;
                }
                let Some((side, kind)) = self.role(ty) else {
                    continue;
                };
                if !self.identified && matches!(kind, Kind::Mcv | Kind::Yard) {
                    self.side = side;
                    self.identified = true;
                }
                let pos = point(Cell(raw_cell));
                if matches!(
                    kind,
                    Kind::Yard | Kind::Power | Kind::Barracks | Kind::Factory | Kind::Refinery
                ) && goal.is_some_and(|p| pos.distance2(p) <= 225)
                {
                    out.forward_asset = Some(pos);
                    continue;
                }
                if side != self.side {
                    continue;
                }
                out.entries[out.n] = Own {
                    actor,
                    kind,
                    at: point(Cell(raw_cell)),
                    mission,
                };
                out.n += 1;
                out.base.add(kind);
                // A slave miner alternates between a vehicle and a processing building.
                if side == Faction::Yuri {
                    match kind {
                        Kind::Miner => out.base.refineries += 1,
                        Kind::Refinery => out.base.miners += 1,
                        _ => {}
                    }
                }
            }
        }
        out
    }

    pub fn public_goal(&self, home: Point) -> Option<Point> {
        let mut choices = [home; 2];
        for (n, p) in choices.iter_mut().enumerate() {
            if let Ok(c) = get(Waypoint::number(n as u32), Prop::Cell) {
                *p = point(Cell(c));
            }
        }
        scout_goal(home, &choices)
    }

    pub fn enemies(&self) -> Sight {
        let mut out = Sight {
            live: [Live {
                underwater_type: false,
                family: None,
                target: Techno(0),
                contact: Contact::default(),
            }; MAX_SEEN],
            n: 0,
        };
        let mut query = Find::objects()
            .seen_by(self.me)
            .where_prop(Prop::OnMap, Op::Eq, 1)
            .where_prop(Prop::Visible, Op::Eq, 1)
            .where_prop(Prop::Relation, Op::Eq, Relation::Enemy as i64)
            .where_prop(Prop::HealthPercent, Op::Gt, 0);
        let mut raw = [0; MAX_SEEN];
        if let Ok((n, _)) = query.page(&mut raw, 0) {
            for &id in &raw[..n] {
                let target = Techno(id);
                if !self.visible_enemy(target) {
                    continue;
                }
                let (Ok(c), Ok(category), Ok(t)) = (
                    get(target, Prop::Cell),
                    get(target, Prop::Category),
                    get(target, Prop::Type),
                ) else {
                    continue;
                };
                let role = self.role(t);
                let hull = if role.is_none() && t != 0 {
                    self.other_ships.iter().position(|id| id.0 == t)
                } else {
                    None
                };
                let underwater_type = matches!(
                    role,
                    Some((Faction::Soviet, Kind::Ship) | (Faction::Yuri, Kind::Heavy))
                ) || matches!(hull, Some(0 | 1));
                let kind = role.map_or(
                    if hull.is_some() {
                        Kind::Ship
                    } else {
                        Kind::Other
                    },
                    |(_, k)| if k == Kind::Turret { Kind::Other } else { k },
                );
                let structure = category == Category::Building as i64;
                let priority = if structure {
                    building_score(kind)
                } else {
                    match kind {
                        Kind::Tank => 8,
                        Kind::Support => 6,
                        Kind::Miner => 3,
                        _ => 2,
                    }
                };
                out.live[out.n] = Live {
                    underwater_type,
                    family: role.map(|v| v.0),
                    target,
                    contact: Contact {
                        kind,
                        at: point(Cell(c)),
                        structure,
                        priority,
                    },
                };
                out.n += 1;
            }
        }
        out
    }

    /// Report only the public role of a currently visible building.
    /// In particular we never inspect passengers of a foreign garrison.
    pub fn defenses(&self, visible: &Sight) -> [i32; 6] {
        let mut totals = [0; 6];
        for v in visible.live[..visible.n]
            .iter()
            .filter(|v| v.contact.structure && v.contact.kind == Kind::Other)
        {
            if !self.visible_enemy(v.target) {
                continue;
            }
            let Ok(ty) = get(v.target, Prop::Type) else {
                continue;
            };
            if ty == 0 {
                continue;
            }
            let kind = if v.family.is_some() {
                0
            } else if let Some(index) = self.fortifications.iter().position(|b| b.0 == ty) {
                match index {
                    0 | 1 => 1,
                    2 | 7 => 0,
                    4 | 5 => 4,
                    _ => 5,
                }
            } else if self.shelters.find(ty).is_some() {
                2
            } else if self.sites_of_interest.iter().any(|b| b.0 == ty) {
                3
            } else {
                5
            };
            totals[kind] += 1;
        }
        totals
    }

    pub fn shelter_size(&self, v: &Live) -> Option<(i32, i32)> {
        if !v.contact.structure || v.contact.kind != Kind::Other || !self.visible_enemy(v.target) {
            return None;
        }
        let code = get(v.target, Prop::Type).ok()?;
        if code == 0 {
            return None;
        }
        let index = self.shelters.find(code)?;
        let (_, width, height) = super::shelters::TYPES[index];
        Some((width, height))
    }

    pub fn neutral_sites(&self, home: Point) -> ([i32; 6], Option<Techno>) {
        let mut result = [0; 6];
        let mut nearest = None;
        let mut cells = [0; 64];
        let mut q = Find::objects()
            .seen_by(self.me)
            .where_prop(Prop::OnMap, Op::Eq, 1)
            .where_prop(Prop::Visible, Op::Eq, 1)
            .where_prop(Prop::Relation, Op::Eq, Relation::Neutral as i64)
            .where_prop(Prop::Category, Op::Eq, Category::Building as i64)
            .where_prop(Prop::HealthPercent, Op::Gt, 0);
        let n = q.page(&mut cells, 0).map_or(0, |t| t.0);
        for &id in &cells[..n] {
            let obj = Techno(id);
            if get(obj, Prop::Visible) != Ok(1)
                || get(obj, Prop::Relation) != Ok(Relation::Neutral as i64)
            {
                continue;
            }
            if let Ok(kind) = get(obj, Prop::Type)
                && kind != 0
                && let Some(i) = self.sites_of_interest.iter().position(|t| t.0 == kind)
            {
                result[i] += 1;
                if i == 0
                    && let Ok(c) = get(obj, Prop::Cell)
                {
                    let d = point(Cell(c)).distance2(home);
                    if result[5] == 0 || d < result[5] {
                        result[5] = d;
                        nearest = Some(obj);
                    }
                }
            }
        }
        (result, nearest)
    }

    pub fn eligible_well(&self, target: Techno) -> bool {
        get(target, Prop::Visible) == Ok(1)
            && get(target, Prop::Relation) == Ok(Relation::Neutral as i64)
            && get(target, Prop::Type) == Ok(self.sites_of_interest[0].0)
    }

    pub fn rearming(&self, o: &Own) -> bool {
        get(o.actor, Prop::WeaponReady) == Ok(0)
    }

    pub fn deployed(&self, o: &Own) -> bool {
        get(o.actor, Prop::Deployed) == Ok(1)
    }

    pub fn health_in_sight(&self, target: Techno) -> i32 {
        if !self.visible_enemy(target) {
            return 0;
        }
        get(target, Prop::Health).unwrap_or(0).clamp(0, 5000) as i32
    }

    pub fn visible_enemy(&self, t: Techno) -> bool {
        get(t, Prop::Visible) == Ok(1) && get(t, Prop::Relation) == Ok(Relation::Enemy as i64)
    }

    pub fn known_step(&self, p: Point) -> bool {
        get(cell(p), Prop::Revealed) == Ok(1)
            && get(cell(p), Prop::Passable_Foot) == Ok(1)
            && get(cell(p), Prop::Obstructed) == Ok(0)
    }

    pub fn rally(&self, home: Point, goal: Point) -> Point {
        let mut cells = [0; 196];
        let mut q = Find::cells()
            .seen_by(self.me)
            .near(cell(home), 8 * 256)
            .where_prop(Prop::Revealed, Op::Eq, 1)
            .where_prop(Prop::Passable_Track, Op::Eq, 1)
            .where_prop(Prop::Obstructed, Op::Eq, 0);
        let n = q.page(&mut cells, 0).map_or(0, |v| v.0);
        cells[..n]
            .iter()
            .map(|&c| point(Cell(c)))
            .min_by_key(|p| {
                (
                    p.distance2(goal) / 6 + (p.distance2(home) - 36).abs() * 4,
                    *p,
                )
            })
            .unwrap_or(home)
    }

    pub fn rich_ore(&self, home: Point, roster: &Roster) -> Option<(Point, i32)> {
        use crate::ore::{CELLS, field};
        let mut raw = [0; CELLS];
        let mut q = Find::cells()
            .near(cell(home), 14 * 256)
            .seen_by(self.me)
            .where_prop(Prop::Revealed, Op::Eq, 1)
            .where_prop(Prop::Ore, Op::Gt, 0);
        let (n, _) = q.page(&mut raw, 0).ok()?;
        let mut values = [(Point::default(), 0); CELLS];
        let mut count = 0;
        for &id in &raw[..n] {
            if let Ok(v) = get(Cell(id), Prop::Ore)
                && v > 0
            {
                values[count] = (point(Cell(id)), v.min(2048) as i32);
                count += 1;
            }
        }
        let mut mines = [Point::default(); 4];
        let mut m = 0;
        for u in roster
            .iter()
            .filter(|o| matches!(o.kind, Kind::Miner | Kind::Refinery))
            .take(4)
        {
            if u.kind == Kind::Refinery || self.side == Faction::Yuri {
                mines[m] = u.at.shift(1, 1);
                m += 1;
            }
        }
        field(home, &values[..count], &mines[..m], crate::tuning::OVERLAP)
    }

    pub fn ore(&self, home: Point) -> Option<Point> {
        let mut cells = [0; 160];
        let mut q = Find::cells()
            .near(cell(home), 14 * 256)
            .seen_by(self.me)
            .where_prop(Prop::Revealed, Op::Eq, 1)
            .where_prop(Prop::Ore, Op::Gt, 0);
        let (n, _) = q.page(&mut cells, 0).ok()?;
        cells[..n]
            .iter()
            .map(|&c| point(Cell(c)))
            .min_by_key(|p| (p.distance2(home), *p))
    }

    /// Only for a verified own miner at a known unloading site.
    pub fn empty_hold(&self, unit: &Own) -> bool {
        unit.kind == Kind::Miner
            && get(unit.actor, Prop::Mission).is_ok()
            && get(unit.actor, Prop::Storage) == Ok(0)
    }

    pub fn load_site(&self, origin: Point) -> Option<(Point, i32)> {
        let mut raw = [0; 72];
        let mut q = Find::cells()
            .near(cell(origin), 12 * 256)
            .seen_by(self.me)
            .where_prop(Prop::Revealed, Op::Eq, 1)
            .where_prop(Prop::Ore, Op::Gt, 0);
        let (n, _) = q.page(&mut raw, 0).ok()?;
        raw[..n]
            .iter()
            .filter_map(|&id| {
                let ore = get(Cell(id), Prop::Ore).ok()?.clamp(0, 2048) as i32;
                (ore > 0).then_some((point(Cell(id)), ore))
            })
            .max_by_key(|&(p, value)| {
                let travel = origin.distance2(p).isqrt();
                (value * 100 / (8 + travel), -travel, p)
            })
    }

    pub fn known_ore(&self, p: Point) -> bool {
        get(cell(p), Prop::Revealed) == Ok(1) && get(cell(p), Prop::Ore).is_ok_and(|v| v > 0)
    }

    pub fn sites(&self, k: Kind, center: Point, sites: &mut [i64]) -> usize {
        let mut q = Find::cells()
            .near(
                cell(center),
                if k == Kind::Dock { 21 * 256 } else { 11 * 256 },
            )
            .of_type(self.ty(k))
            .seen_by(self.me)
            .where_prop(Prop::Revealed, Op::Eq, 1)
            .where_prop(Prop::Placeable, Op::Eq, 1);
        q.page(sites, 0).map_or(0, |v| v.0)
    }

    pub fn coast(&self, home: Point) -> (usize, usize) {
        let mut water = [0; 96];
        let mut query = Find::cells()
            .near(cell(home), 21 * 256)
            .seen_by(self.me)
            .where_prop(Prop::Revealed, Op::Eq, 1)
            .where_prop(Prop::Passable_Float, Op::Eq, 1);
        let count = query.page(&mut water, 0).map_or(0, |r| r.0);
        if count < 16 {
            return (count, 0);
        }
        let n = self.sites(Kind::Dock, home, &mut water);
        let possible = water[..n]
            .iter()
            .take(24)
            .filter(|&&id| self.foundation_known(Kind::Dock, point(Cell(id))))
            .count();
        (count, possible)
    }

    pub fn sail(&self, from: Point, goal: Point, withdraw: bool) -> Option<Point> {
        self.channel(from, |p| {
            crate::seaborne::water_score(from, goal, p, withdraw)
        })
    }
    pub fn change_angle(&self, from: Point, site: Point) -> Option<Point> {
        self.channel(from, |p| crate::seaborne::turn_score(from, site, p))
    }
    fn channel(&self, from: Point, cost: impl Fn(Point) -> Option<(i32, Point)>) -> Option<Point> {
        let mut water = [0; 320];
        let mut query = Find::cells()
            .near(cell(from), 10 * 256)
            .seen_by(self.me)
            .where_prop(Prop::Revealed, Op::Eq, 1)
            .where_prop(Prop::Passable_Float, Op::Eq, 1)
            .where_prop(Prop::Obstructed, Op::Eq, 0);
        let count = query.page(&mut water, 0).map_or(0, |r| r.0);
        water[..count]
            .iter()
            .map(|&v| point(Cell(v)))
            .filter_map(cost)
            .min()
            .map(|v| v.1)
    }

    pub fn foundation_known(&self, k: Kind, p: Point) -> bool {
        let Some((w, h)) = self.side.foundation(k) else {
            return false;
        };
        for y in 0..h {
            for x in 0..w {
                if get(cell(p.shift(x, y)), Prop::Revealed) != Ok(1) {
                    return false;
                }
            }
        }
        true
    }
}
