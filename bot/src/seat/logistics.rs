//! Mineral routing, building priorities and legal placement.
use super::*;

/// Only an accepted optional order can enter Pending. No target or actor ID is retained.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Extension {
    Idle,
    Pending,
    Blocked,
}

impl Player {
    pub(super) fn mining(&mut self, now: i32, roster: &Roster, home: Point) {
        self.oil_plan(now, roster, home);
        let route =
            GROUND_MINES > 0 && self.extra_wave() && self.response.conscripts(self.view.side);
        if (self.view.side == Faction::Yuri && RICH_MINES > 0) || (route && GROUND_MINES != 2) {
            if now >= self.ore_survey || self.mines_seen != roster.base.refineries {
                self.ore_survey = now + 900;
                self.mines_seen = roster.base.refineries;
                if let Some((at, score)) = self.view.rich_ore(home, roster) {
                    self.ore = Some(at);
                    event("SK minerals", &[at.x, at.y, score, self.mines_seen]);
                } else {
                    self.ore = None;
                }
            }
        } else if self.ore.is_none_or(|p| !self.view.known_ore(p)) {
            self.ore = self.view.ore(home);
        }
        if route && GROUND_MINES >= 2 && now - self.last_mining >= 270 {
            let empty = roster
                .iter()
                .filter(|u| {
                    u.kind == Kind::Miner
                        && u.mission == Mission::Harvest as i64
                        && roster.iter().any(|b| {
                            b.kind == Kind::Refinery && b.at.shift(1, 2).distance2(u.at) <= 16
                        })
                        && self.view.empty_hold(u)
                })
                .min_by_key(|o| o.at.distance2(home));
            if let Some(m) = empty
                && let Some((near, value)) = self.view.load_site(m.at)
                && value >= HARVEST_MIN
                && self.submit(Order::harvest(&[m.actor], cell(near)))
            {
                self.last_mining = now;
                event("SK field", &[value, near.distance2(m.at)]);
            }
        }
        if self.view.side != Faction::Yuri
            && let Some(p) = self.ore
            && now - self.last_mining >= 90
        {
            for m in roster.iter().filter(|e| e.kind == Kind::Miner) {
                if (m.mission == Mission::Guard as i64 || m.mission == Mission::Sleep as i64)
                    && self.view.known_ore(p)
                    && self.submit(Order::harvest(&[m.actor], cell(p)))
                {
                    self.last_mining = now;
                    event("SK harvest", &[]);
                }
            }
        }
    }

    pub(super) fn extra_wave(&self) -> bool {
        self.infantry_pressure && (self.view.side != Faction::Allied || self.foreign_line)
    }

    pub(super) fn allied_screen(&self) -> bool {
        self.view.side == Faction::Allied
            && self.extra_wave()
            && self.response.line == Some(Faction::Soviet)
    }

    pub(super) fn early_mines(&self) -> i32 {
        if self.allied_screen() && self.oil.committed() {
            WELL_REFINERIES
        } else {
            self.response.mines(self.view.side)
        }
    }

    pub(super) fn rifles(&self) -> i32 {
        if self.retired_yard {
            // No new buildings can be ordered. Existing barracks are the only
            // reliable route to reinforcements as long as a miner returns.
            REPLACEMENT_CAP
        } else if self.response.conscripts(self.view.side) {
            RUSH_LIMIT
        } else if self.view.side == Faction::Allied && self.extra_wave() {
            FOREIGN_LIMIT
        } else {
            self.view.side.rifle_limit(self.infantry_pressure)
        }
    }

    fn fund_pressure(&self, roster: &Roster, now: i32) -> Option<Kind> {
        let b = roster.base;
        if self.view.side == Faction::Yuri
            && self.infantry_pressure
            && b.power > 0
            && b.refineries > 0
            && b.barracks > 0
            && b.barracks < YURI_REINFORCE
            && b.reserve >= 10
            && now < 5800
        {
            return Some(Kind::Barracks);
        }
        let mines = self.early_mines();
        if self.extra_wave()
            && b.barracks > 0
            && b.power > 0
            && b.refineries > 0
            && b.refineries < mines
            && now < self.response.deadline(self.view.side)
        {
            let power_need = if self.view.side == Faction::Yuri {
                0
            } else {
                50
            };
            return Some(if b.reserve < power_need {
                Kind::Power
            } else {
                Kind::Refinery
            });
        }
        None
    }

    pub(super) fn supply_front(&self, now: i32, b: economy::Base) -> bool {
        self.combined
            && self.supply_lock
            && now
                < match self.view.side {
                    Faction::Yuri => YURI_REPLACE,
                    Faction::Soviet => SOVIET_REPLACE,
                    Faction::Allied => REPLACE_BY,
                }
            && b.miners > 0
            && b.factories > 0
            && b.refineries > 0
            && b.reserve >= 0
    }

    pub(super) fn construct(&mut self, now: i32, roster: &Roster, home: Point) {
        if self.retired_yard {
            return;
        }
        // React to late discovery through an ordinary sidebar cancellation only.
        if (self.view.side == Faction::Yuri
            || (BRAWL_REPLAN > 0
                && self.view.side == Faction::Soviet
                && self.response.line == Some(Faction::Yuri)))
            && self.infantry_pressure
            && now < REPLAN_UNTIL
            && !self.replanned
            && self.view.own(Prop::Factory_Building_Ready) == 0
            && self.view.own(Prop::Factory_Building_Queued) > 0
            && self.view.kind(self.view.own(Prop::Factory_Building_Type)) == Kind::Factory
            && self.submit(Order::cancel_production(self.view.ty(Kind::Factory)))
        {
            self.replanned = true;
            event("SK replan", &[roster.base.cash]);
            return;
        }
        if self.view.own(Prop::Factory_Building_Ready) != 0 {
            let k = self.view.kind(self.view.own(Prop::Factory_Building_Type));
            if k != Kind::Factory && self.extension == Extension::Pending {
                self.extension = Extension::Idle;
            }
            if k == Kind::Other {
                return;
            }
            // An optional extension cannot permanently occupy the building queue.
            if k == Kind::Factory
                && roster.base.factories >= 2
                && self.place_failures >= 48
                && self.extension == Extension::Pending
            {
                self.extension = Extension::Blocked;
                if self.submit(Order::cancel_production(self.view.ty(k))) {
                    event("SK extension_cancel", &[roster.base.factories]);
                    return;
                }
            }
            if k == Kind::Dock && self.place_failures >= 24 {
                self.navy.retry = now + 1800;
                if self.submit(Order::cancel_production(self.view.ty(k))) {
                    event("SK dock_cancel", &[]);
                }
                return;
            }
            let mut sites = [0; 192];
            let anchor = if self.place_failures >= 4 {
                let choices = [Kind::Factory, Kind::Refinery, Kind::Power, Kind::Barracks];
                roster
                    .get(choices[(self.place_failures % 4) as usize])
                    .map_or(home, |o| o.at)
            } else {
                home
            };
            let n = self.view.sites(k, anchor, &mut sites);
            let mut selected = None;
            let mut best = i32::MAX;
            for &c in &sites[..n] {
                let p = point(Cell(c));
                if self.placement == Some((k, p)) && n > 1 {
                    continue;
                }
                let cost = economy::site_cost(k, p, home, self.ore, self.frontier.unwrap_or(home));
                if cost < best && self.view.foundation_known(k, p) {
                    selected = Some(p);
                    best = cost;
                }
            }
            if let Some(p) = selected {
                self.placement = Some((k, p));
                if self.submit(Order::place_ready_building(self.view.ty(k), cell(p))) {
                    event(
                        "SK place",
                        &[k as i32, p.x, p.y, self.place_failures as i32],
                    );
                }
            } else if self.place_failures.is_multiple_of(45) {
                event("SK blocked", &[k as i32, n as i32]);
            }
            self.place_failures = self.place_failures.saturating_add(1);
            return;
        }
        if self.extension == Extension::Pending
            && (self.view.own(Prop::Factory_Building_Queued) == 0
                || self.view.kind(self.view.own(Prop::Factory_Building_Type)) != Kind::Factory)
        {
            self.extension = Extension::Idle;
        }
        self.placement = None;
        self.place_failures = 0;
        // One-way commitment: give up construction to support existing production.
        // Never touch another player's buildings. The engine computes any refund,
        // surviving crew and buildability. There is no buy/sell loop.
        let b = roster.base;
        // A sustained visible armored counterattack may require paying for
        // another wave before the first breach. A lost sight resets the timer.
        let emergency = RELIEF_FUND > 0
            && self.response.siege_objective
            && self.engaged
            && !self.breached
            && b.cash < RELIEF_FUND
            && now < 10500
            && self
                .armor_pressure
                .is_some_and(|t| now - t >= ARMOR_CONFIRM);
        if LIQUIDATE > 0
            && match self.view.side {
                Faction::Allied => self.response.line == Some(Faction::Soviet),
                Faction::Soviet => {
                    emergency || matches!(self.response.line, Some(Faction::Allied | Faction::Yuri))
                }
                Faction::Yuri => {
                    matches!(self.response.line, Some(Faction::Yuri | Faction::Soviet))
                }
            }
            && self.extra_wave()
            && !self.intel.imminent
            && b.barracks >= 2
            && (self.view.side != Faction::Yuri || b.barracks >= YURI_REINFORCE)
            && b.power > 0
            && b.reserve >= 0
            && b.refineries >= self.early_mines()
            && b.miners > 0
            && b.factories == 0
            && self.infantry_orders >= LIQUIDATE
            && (now < 4800 || emergency)
            && self.view.own(Prop::Factory_Building_Queued) == 0
            && let Some(yard) = roster.get(Kind::Yard)
            && (!emergency || self.confirm_armor())
            && self.submit(Order::sell(&[yard.actor]))
        {
            self.retired_yard = true;
            event("SK sale", &[b.cash, self.infantry_orders, b.refineries]);
            return;
        }
        if !self.supply_front(now, roster.base)
            && self.view.own(Prop::Factory_Building_Queued) == 0
            && let Some(k) = self
                .fund_pressure(roster, now)
                .or_else(|| self.naval_plan(now, roster))
                .or_else(|| {
                    self.view.side.building(
                        roster.base,
                        now,
                        self.infantry_pressure,
                        self.attacks > 0,
                    )
                })
                .or_else(|| {
                    if self.fallbacks < 2
                        || self.infantry_pressure
                        || self.intel.imminent
                        || self.extension != Extension::Idle
                        || self.navy.investing
                    {
                        None
                    } else {
                        self.view.side.extension(b, self.combined)
                    }
                })
            && !(k == Kind::Factory
                && self.extra_wave()
                && now < self.response.deadline(self.view.side)
                && self.infantry_orders < self.rifles())
            && self.view.permitted(k)
            && self.submit(Order::queue_production(self.view.ty(k)))
        {
            if k == Kind::Factory && b.factories >= 2 {
                self.extension = Extension::Pending;
                event("SK extension", &[b.factories, b.cash]);
            }
            event("SK build", &[k as i32]);
        }
    }
}
