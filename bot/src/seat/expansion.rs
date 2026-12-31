//! Neutral oil derricks. No building ID or unseen position survives this callback.
use super::{Kind, Player, Point, Roster, event};
use crate::{
    faction::Faction,
    tuning::{BRAWL_OIL, CONSCRIPT_OIL, OIL_AFTER, OIL_HOLD, OIL_LIMIT, OIL_RANGE},
};
use vera20k_sdk::prelude::*;

#[derive(Default)]
pub(super) struct Expansion {
    count: i32,
    until: i32,
    next: i32,
    wells: i32,
}

impl Expansion {
    pub(super) fn committed(&self) -> bool {
        self.count > 0
    }

    pub(super) fn wants(&self, now: i32) -> bool {
        self.count < OIL_LIMIT && now < self.until && now >= self.next
    }

    pub(super) fn trained(&mut self, now: i32) {
        self.count += 1;
        self.next = now + 900;
        event("SK prospect", &[self.count]);
    }
}

impl Player {
    pub(super) fn oil_plan(&mut self, now: i32, roster: &Roster, home: Point) {
        if roster.wells != self.oil.wells {
            self.oil.wells = roster.wells;
            event("SK wells", &[roster.wells, roster.base.cash]);
        }
        if self.engineers.sent() || (self.oil.wells > 0 && self.oil.committed()) {
            return;
        }
        let engineer = roster.get(Kind::Engineer);
        if now >= 7200 && engineer.is_none() {
            return;
        }
        if OIL_LIMIT == 0 && now % 450 != 11 {
            return;
        }
        let (summary, target) = self.view.neutral_sites(home);
        if now % 450 == 11 {
            event("SK civic", &summary);
        }
        self.oil.until = 0;
        let Some(site) = target else {
            return;
        };
        let front = (self.view.side == Faction::Soviet
            || (self.view.side == Faction::Yuri && crate::tuning::YURI_WELL > 0))
            && self.response.line == Some(Faction::Soviet)
            && CONSCRIPT_OIL > 0;
        if !(front
            || self.view.side == Faction::Allied
            || ((self.view.side == Faction::Soviet
                || (BRAWL_OIL > 0 && self.view.side == Faction::Yuri))
                && self.response.line == Some(Faction::Yuri)))
        {
            return;
        }
        if summary[5] > OIL_RANGE
            || (self.view.side == Faction::Allied && !self.extra_wave())
            || (OIL_HOLD > 0 && !self.extra_wave())
        {
            return;
        }
        // Without an interrupted factory order, protect the first rifle
        // allocation. After a cancellation the queue is immediately free.
        let reserve = if self.view.side == Faction::Yuri && !self.replanned {
            crate::tuning::WELL_SCREEN
        } else {
            OIL_AFTER
        };
        if let Some(worker) = engineer {
            if worker.mission != Mission::Capture as i64
                && self.view.eligible_well(site)
                && self.submit(Order::capture_building(&[worker.actor], site))
            {
                event("SK claim", &[summary[5]]);
            }
        } else if !self.intel.imminent
            && now < 6200
            && (!front || (self.infantry_orders >= reserve && CONSCRIPT_OIL == 1))
        {
            self.oil.until = now + 90;
        }
    }
}
