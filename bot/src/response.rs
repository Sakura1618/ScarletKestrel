//! Attribute pressure to the visible fighting units, never to a country or
//! commander field on another house. Identifiers cannot be stored here.
use crate::{faction::Faction, tuning::*};

/// Snapshot of the visible front at first readiness. Never stores a target
/// reference or presumes that a missing enemy asset does not exist.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Town {
    Light,
    Crowded(usize),
    ArmedMine,
    ArmorScreen,
}

/// Who assigns the next target, and whether a reloading unit can be redirected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fire {
    Local,
    Coordinated,
    HoldReload,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Response {
    pub line: Option<Faction>,
    production_seen: Option<bool>,
    soviet_column: Option<usize>,
    pub covered_conscripts: bool,
    pub siege_objective: bool,
    town: Option<Town>,
}

impl Response {
    pub fn identify(&mut self, visible: [usize; 3]) {
        if self.line.is_some() {
            return;
        }
        // A mixed army may change look as it moves through sight. Commit to
        // the plurality at first pressure and never chase a vanished actor.
        self.line = crate::faction::ALL
            .into_iter()
            .filter(|f| visible[*f as usize] > 0)
            .max_by_key(|f| visible[*f as usize]);
    }

    pub fn conscripts(self, own: Faction) -> bool {
        own == Faction::Soviet && self.line == Some(Faction::Soviet)
    }

    /// The trigger is a known type of visible fighter, even in mixed armies.
    pub fn initiates(self, own: Faction) -> bool {
        own == Faction::Yuri && self.line == Some(Faction::Yuri)
    }
    /// Choose once, when the smaller column can depart. An early vehicle
    /// factory or armor sighting is a reason to disrupt its defenses now.
    /// Otherwise build up a larger force before exposing our front line.
    pub fn commit_initiates(&mut self, own: Faction, live: usize, orders: i32, seen: bool) -> bool {
        if !self.initiates(own)
            || self.production_seen.is_some()
            || (live < INITIATE_GROUP && orders < INITIATE_GROUP as i32 + 4)
        {
            return false;
        }
        self.production_seen = Some(seen);
        true
    }
    pub fn initiate_fire(self) -> i32 {
        if self.production_seen == Some(false) {
            BUILDUP_FIRE
        } else {
            INITIATE_FIRE
        }
    }

    pub fn facing_psychic_infantry(self, own: Faction) -> bool {
        own == Faction::Soviet && self.line == Some(Faction::Yuri)
    }

    /// A screened position changes the size of the ground assault. An exposed
    /// power source can compensate when we are facing conscripts.
    /// Commit once rather than changing the departure target as sight fluctuates.
    pub fn note_objective(&mut self, contacts: &[crate::strategy::Contact]) {
        use crate::economy::Kind;
        self.siege_objective = self.covered_conscripts
            && contacts.iter().any(|c| {
                c.structure
                    && matches!(
                        c.kind,
                        Kind::Yard | Kind::Refinery | Kind::Factory | Kind::Barracks
                    )
            });
    }

    pub fn screen(&mut self, own: Faction, live: usize, screen: bool, power: bool) -> bool {
        let threshold = if self.conscripts(own) {
            RUSH_SQUAD
        } else if self.facing_psychic_infantry(own) {
            ADVANCE_GROUP
        } else {
            return false;
        };
        if live < threshold || self.soviet_column.is_some() {
            return false;
        }
        self.covered_conscripts = self.conscripts(own) && screen && !power;
        self.soviet_column = Some(if self.conscripts(own) {
            if screen && !power {
                COVERED_GROUP
            } else {
                RUSH_SQUAD
            }
        } else if screen {
            // Deny new hostile posts while retaining a short infantry screen.
            REINFORCED_GROUP
        } else if power {
            // With an exposed base and no immediate post, group the full siege wave.
            PIVOT_GROUP
        } else {
            // No target behind the visible fighters yet: scout in force.
            ADVANCE_GROUP
        });
        true
    }
    /// A screened industrial area can support armored defenders and armed
    /// miners. Base this choice on the contacts seen when the first group is ready.
    pub fn assess_cover(
        &mut self,
        own: Faction,
        urban: bool,
        live: usize,
        seen: &[crate::strategy::Contact],
    ) -> bool {
        use crate::economy::Kind;
        if own != Faction::Yuri
            || self.line != Some(Faction::Soviet)
            || !urban
            || self.town.is_some()
            || live < URBAN_SQUAD
        {
            return false;
        }
        let sites = seen
            .iter()
            .filter(|c| c.kind == Kind::Other && c.structure)
            .count();
        let mining = seen
            .iter()
            .any(|c| matches!(c.kind, Kind::Miner | Kind::Refinery));
        let armor = seen
            .iter()
            .any(|c| matches!(c.kind, Kind::Tank | Kind::Support | Kind::Factory));
        // A visible mining line can absorb sustained damage. Keep the full
        // column together. Against armor or a factory behind a screen, take
        // the short route before more vehicles can reach the front.
        self.town = Some(if mining {
            Town::ArmedMine
        } else if armor && sites >= 2 {
            Town::ArmorScreen
        } else {
            let foes = seen
                .iter()
                .filter(|c| {
                    !c.structure && matches!(c.kind, Kind::Rifle | Kind::Scout | Kind::Specialist)
                })
                .count();
            let desired = (foes * MASS_PERCENT as usize).div_ceil(100).min(44);
            if desired > URBAN_SQUAD {
                Town::Crowded(desired)
            } else {
                Town::Light
            }
        });
        true
    }
    pub fn peer_force(self) -> Option<usize> {
        if let Some(Town::Crowded(size)) = self.town {
            Some(size)
        } else {
            None
        }
    }
    pub fn guarded_mine(self) -> bool {
        self.town == Some(Town::ArmedMine)
    }
    pub fn disrupt_armor(self) -> bool {
        self.town == Some(Town::ArmorScreen)
    }
    pub fn fire(self, own: Faction) -> Fire {
        if self.siege_objective && COLUMN_AIM > 0 || self.initiates(own) && self.initiate_fire() > 0
        {
            return Fire::Coordinated;
        }
        if own == Faction::Yuri && self.line == Some(Faction::Soviet) {
            return match self.town {
                Some(Town::ArmorScreen) => Fire::Local,
                Some(Town::ArmedMine) => Fire::Coordinated,
                _ => Fire::HoldReload,
            };
        }
        Fire::Local
    }

    pub fn gather(self, own: Faction) -> bool {
        own == Faction::Yuri && self.line == Some(Faction::Soviet) && !self.disrupt_armor()
    }

    pub fn town_size(self) -> usize {
        match self.town {
            Some(Town::ArmorScreen) => RAID_GROUP,
            Some(Town::ArmedMine) => HARD_GROUP,
            Some(Town::Crowded(size)) => size,
            // Includes a town where an engineer took priority over extra rifles.
            Some(Town::Light) | None => URBAN_SQUAD,
        }
    }

    pub fn squad(self, own: Faction) -> usize {
        if self.initiates(own) {
            if self.production_seen == Some(false) {
                BUILDUP_GROUP
            } else {
                INITIATE_GROUP
            }
        } else if own == Faction::Yuri && self.line == Some(Faction::Soviet) {
            REINFORCED_SQUAD
        } else if self.facing_psychic_infantry(own) {
            self.soviet_column.unwrap_or(ADVANCE_GROUP)
        } else if self.conscripts(own) {
            self.soviet_column.unwrap_or(RUSH_SQUAD)
        } else {
            own.squad()
        }
    }

    pub fn deadline(self, own: Faction) -> i32 {
        if self.conscripts(own) {
            RUSH_END
        } else {
            own.push_until()
        }
    }

    pub fn mines(self, own: Faction) -> i32 {
        match own {
            Faction::Allied => ALLIED_MINES,
            Faction::Yuri => YURI_MINES,
            _ if self.conscripts(own) => RUSH_MINES,
            _ => EARLY_REFINERIES,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ignore_a_picket_without_a_visible_production_objective() {
        use crate::{economy::Kind, strategy::Contact};
        let mut c = Response::default();
        c.identify([0, 2, 0]);
        c.screen(Faction::Soviet, 40, true, false);
        let position = Contact {
            structure: true,
            ..Contact::default()
        };
        c.note_objective(&[position]);
        assert!(!c.siege_objective);
        c.note_objective(&[Contact {
            kind: Kind::Yard,
            ..position
        }]);
        assert!(c.siege_objective);
    }

    #[test]
    fn distinguish_forward_posts_from_a_known_exposed_base() {
        for (screen, power, expected) in [
            (false, false, ADVANCE_GROUP),
            (false, true, PIVOT_GROUP),
            (true, false, REINFORCED_GROUP),
            (true, true, REINFORCED_GROUP),
        ] {
            let mut plan = Response::default();
            plan.identify([0, 0, 3]);
            assert!(plan.screen(Faction::Soviet, ADVANCE_GROUP, screen, power));
            assert!(!plan.screen(Faction::Soviet, 42, !screen, !power));
            assert_eq!(plan.squad(Faction::Soviet), expected);
        }
    }
    #[test]
    fn formation_choice_depends_on_recon_at_readiness() {
        let mut early = Response::default();
        early.identify([0, 0, 3]);
        let mut prepared = early;
        assert!(!early.commit_initiates(Faction::Yuri, INITIATE_GROUP - 1, 0, false));
        assert!(early.commit_initiates(Faction::Yuri, INITIATE_GROUP, 0, true));
        assert!(prepared.commit_initiates(Faction::Yuri, INITIATE_GROUP, 0, false));
        assert!(!prepared.commit_initiates(Faction::Yuri, INITIATE_GROUP + 1, 0, true));
        assert_eq!(early.squad(Faction::Yuri), INITIATE_GROUP);
        assert_eq!(early.initiate_fire(), INITIATE_FIRE);
        assert_eq!(prepared.squad(Faction::Yuri), BUILDUP_GROUP);
        assert_eq!(prepared.initiate_fire(), BUILDUP_FIRE);
        assert_eq!(prepared.squad(Faction::Allied), FIRST_GROUP);
    }
    #[test]
    fn reinforcements_scale_with_the_current_rifle_line_and_are_bounded() {
        use crate::{economy::Kind, strategy::Contact};
        let mut plan = Response::default();
        plan.identify([0, 2, 0]);
        let force = [Contact {
            kind: Kind::Rifle,
            ..Contact::default()
        }; 64];
        let mut light = plan;
        assert!(light.assess_cover(Faction::Yuri, true, URBAN_SQUAD, &force[..4]));
        assert_eq!(light.peer_force(), None);
        assert!(plan.assess_cover(Faction::Yuri, true, URBAN_SQUAD, &force));
        assert_eq!(plan.peer_force(), Some(44));
        assert!(!plan.assess_cover(Faction::Yuri, true, URBAN_SQUAD, &[]));
        assert_eq!(plan.peer_force(), Some(44));
    }

    #[test]
    fn a_visible_mine_takes_precedence_over_a_factory_raid() {
        use crate::{economy::Kind, strategy::Contact};
        let mut scout = Response::default();
        scout.identify([0, 3, 0]);
        let post = Contact {
            structure: true,
            ..Contact::default()
        };
        let factory = Contact {
            kind: Kind::Factory,
            ..post
        };
        let ore = Contact {
            kind: Kind::Refinery,
            ..post
        };
        for (seen, expected) in [
            (&[factory, post][..], Town::Light),
            (&[factory, post, post][..], Town::ArmorScreen),
            (&[ore, post, post, factory][..], Town::ArmedMine),
            (&[post, ore, factory, post][..], Town::ArmedMine),
        ] {
            let mut plan = scout;
            assert!(!plan.assess_cover(Faction::Yuri, true, URBAN_SQUAD - 1, seen));
            assert!(plan.assess_cover(Faction::Yuri, true, URBAN_SQUAD, seen));
            assert!(!plan.assess_cover(Faction::Yuri, true, URBAN_SQUAD + 3, &[ore]));
            assert_eq!(plan.town, Some(expected));
            let (formation, fire, gather) = match expected {
                Town::Light => (URBAN_SQUAD, Fire::HoldReload, true),
                Town::ArmorScreen => (RAID_GROUP, Fire::Local, false),
                Town::ArmedMine => (HARD_GROUP, Fire::Coordinated, true),
                Town::Crowded(_) => unreachable!(),
            };
            assert_eq!(plan.town_size(), formation);
            assert_eq!(plan.fire(Faction::Yuri), fire);
            assert_eq!(plan.gather(Faction::Yuri), gather);
            assert!(!plan.gather(Faction::Soviet));
        }
    }

    #[test]
    fn a_late_miner_cannot_rewrite_a_committed_route() {
        use crate::{economy::Kind, strategy::Contact};
        let mut reply = Response::default();
        reply.identify([0, 3, 0]);
        let visible = [Contact {
            kind: Kind::Miner,
            ..Contact::default()
        }];
        assert!(!reply.assess_cover(Faction::Allied, true, 42, &visible));
        assert!(!reply.assess_cover(Faction::Yuri, false, 42, &visible));
        assert!(reply.assess_cover(Faction::Yuri, true, URBAN_SQUAD, &[]));
        assert!(!reply.assess_cover(Faction::Yuri, true, URBAN_SQUAD + 2, &visible));
        assert!(!reply.guarded_mine());
    }
    #[test]
    fn different_screens_do_not_affect_other_sides() {
        let mut c = Response::default();
        c.identify([0, 0, 2]);
        assert_eq!(c.squad(Faction::Soviet), ADVANCE_GROUP);
        assert!(!c.screen(Faction::Allied, 40, true, true));
        assert!(c.screen(Faction::Soviet, ADVANCE_GROUP, true, true));
        assert_eq!(c.squad(Faction::Soviet), REINFORCED_GROUP);
        assert_eq!(c.squad(Faction::Allied), FIRST_GROUP);
        assert_eq!(c.squad(Faction::Yuri), INITIATE_GROUP);
    }
    #[test]
    fn an_exposed_power_plant_leaves_the_soviet_rush_open() {
        let mut c = Response::default();
        c.identify([0, 2, 0]);
        let mut rush = c;
        let mut plain = c;
        assert!(!c.screen(Faction::Soviet, RUSH_SQUAD - 1, true, false));
        assert!(c.screen(Faction::Soviet, RUSH_SQUAD, true, false));
        assert_eq!(c.squad(Faction::Soviet), COVERED_GROUP);
        assert!(!c.screen(Faction::Soviet, COVERED_GROUP, true, true));
        assert!(rush.screen(Faction::Soviet, RUSH_SQUAD, true, true));
        assert!(plain.screen(Faction::Soviet, RUSH_SQUAD, false, false));
        assert_eq!(rush.squad(Faction::Soviet), RUSH_SQUAD);
        assert_eq!(plain.squad(Faction::Soviet), RUSH_SQUAD);
    }
    #[test]
    fn observations_do_not_change_other_trees() {
        let mut c = Response::default();
        c.identify([0; 3]);
        assert_eq!(c.line, None);
        assert!(!c.conscripts(Faction::Soviet));
        c.identify([0, 3, 1]);
        assert!(c.conscripts(Faction::Soviet));
        assert!(!c.conscripts(Faction::Allied));
        assert_eq!(c.squad(Faction::Allied), FIRST_GROUP);
        assert_eq!(c.squad(Faction::Yuri), REINFORCED_SQUAD);
        c.identify([4, 0, 0]);
        assert_eq!(c.line, Some(Faction::Soviet));
    }
}
