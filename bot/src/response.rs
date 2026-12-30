//! Attribute pressure to the visible fighting units, never to a country or
//! commander field on another house. Identifiers cannot be stored here.
use crate::{faction::Faction, tuning::*};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Response {
    pub line: Option<Faction>,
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
    pub fn squad(self, own: Faction) -> usize {
        if self.initiates(own) {
            INITIATE_GROUP
        } else if own == Faction::Yuri && self.line == Some(Faction::Soviet) {
            REINFORCED_SQUAD
        } else if self.conscripts(own) {
            RUSH_SQUAD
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
