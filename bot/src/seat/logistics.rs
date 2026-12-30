use super::*;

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

    pub(super) fn rifles(&self) -> i32 {
        if self.retired_yard
            && !(self.view.side == Faction::Yuri && self.response.line == Some(Faction::Soviet))
        {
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

    pub(super) fn joint_push(&self) -> bool {
        (ARMOR_LEAD > 0 && self.extra_wave()) || self.gatling()
    }
    pub(super) fn gatling(&self) -> bool {
        GUNS > 0
            && self.view.side == Faction::Yuri
            && self.response.line == Some(Faction::Soviet)
            && self.infantry_pressure
    }

    fn fund_pressure(&self, roster: &Roster, now: i32) -> Option<Kind> {
        let b = roster.base;
        if self.harbor_first(now) && b.barracks > 0 && b.power > 0 && b.reserve >= 0 {
            if b.refineries < 2 {
                return Some(if b.reserve < 50 && self.view.side != Faction::Yuri {
                    Kind::Power
                } else {
                    Kind::Refinery
                });
            }
            if b.factories == 0 {
                return Some(if b.reserve < 25 {
                    Kind::Power
                } else {
                    Kind::Factory
                });
            }
            return None;
        }
        if self.view.side == Faction::Yuri
            && ORE_FIRST > 0
            && b.power > 0
            && b.reserve >= 0
            && now < 6000
        {
            if b.refineries < ORE_FIRST && self.view.permitted(Kind::Refinery) {
                return Some(Kind::Refinery);
            }
            if b.barracks < YURI_BARRACKS {
                return Some(Kind::Barracks);
            }
        }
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
        if self.invest() && b.barracks > 0 && b.power > 0 && b.reserve >= 0 {
            return self.tech_next(roster);
        }
        let mines = self.response.mines(self.view.side);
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

    fn supply_front(&self, now: i32, b: economy::Base) -> bool {
        ((self.combined && self.supply_lock) || self.joint_push())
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
            && !self.harbor_first(now)
            && self.infantry_pressure
            && now < REPLAN_UNTIL
            && !self.gatling()
            && (!self.invest() || ECON_MINES > 1)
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
            if k == Kind::Other {
                return;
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
        self.placement = None;
        self.place_failures = 0;
        // One-way commitment: give up construction to support existing production.
        // Never touch another player's buildings. The engine computes any refund,
        // surviving crew and buildability. There is no buy/sell loop.
        let b = roster.base;
        if LIQUIDATE > 0
            && FLEET_FIRST == 0
            && match self.view.side {
                Faction::Allied => self.response.line == Some(Faction::Soviet),
                Faction::Soviet => {
                    matches!(self.response.line, Some(Faction::Allied | Faction::Yuri))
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
            && b.refineries >= self.response.mines(self.view.side)
            && b.miners > 0
            && b.factories == 0
            && self.infantry_orders >= LIQUIDATE
            && now < 4800
            && self.view.own(Prop::Factory_Building_Queued) == 0
            && let Some(yard) = roster.get(Kind::Yard)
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
                .or_else(|| self.special_tech(roster))
                .or_else(|| self.naval_plan(now, roster))
                .or_else(|| {
                    self.view.side.building(
                        roster.base,
                        now,
                        self.infantry_pressure,
                        self.attacks > 0,
                    )
                })
            && !(k == Kind::Factory
                && self.view.side == Faction::Yuri
                && ORE_FIRST > 0
                && !self.infantry_pressure
                && self.industry.is_none_or(|t| now - t < 240)
                && now < SCOUT_DEADLINE)
            && !(k == Kind::Factory
                && !self.joint_push()
                && !self.harbor_first(now)
                && !self.invest()
                && self.extra_wave()
                && now < self.response.deadline(self.view.side)
                && self.infantry_orders < self.rifles())
            && self.view.permitted(k)
            && self.submit(Order::queue_production(self.view.ty(k)))
        {
            event("SK build", &[k as i32]);
        }
    }

    pub(super) fn train(&mut self, now: i32, roster: &Roster) {
        let base = roster.base;
        self.produce_ship(now, roster);
        if self.view.own(Prop::Factory_Infantry_Ready) != 0 {
            self.submit(Order::take_product(2));
        } else if base.barracks > 0
            && base.scouts == 0
            && self.scouts_trained < self.view.side.scout_limit()
            && !self.found_base
            && now >= self.next_scout
            && now - self.last_train > 180
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Scout)
            && self.submit(Order::queue_production(self.view.ty(Kind::Scout)))
        {
            self.last_train = now;
            self.scouts_trained += 1;
        } else if self.oil.wants(now)
            && base.barracks > 0
            && roster.get(Kind::Engineer).is_none()
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Engineer)
            && self.submit(Order::queue_production(self.view.ty(Kind::Engineer)))
        {
            self.oil.trained(now);
        } else if self.extra_wave()
            && self.response.conscripts(self.view.side)
            && self.screen.trained < FAST_SCREEN
            && self.infantry_orders >= FAST_AFTER
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Scout)
            && self.submit(Order::queue_production(self.view.ty(Kind::Scout)))
        {
            self.screen.trained += 1;
            event("SK runner", &[self.screen.trained]);
        } else if self.detach(now, roster) {
            // The infantry factory is now occupied by the engineer.
        } else if self.need_support(now, roster) {
            self.recruit(roster);
        } else if self.infantry_orders < self.rifles()
            && self.fund_infantry(now, roster)
            && (!self.harbor_first(now) || self.infantry_orders < 12)
            && (!self.joint_push()
                || self.infantry_orders < FOOT_SCREEN
                || base.tanks >= SUPPORT_RESUME
                || self.attacks > 0
                || now > 8800)
            && base.barracks > 0
            && (self.view.side != Faction::Allied
                || ALLIED_MINES <= 1
                || !self.extra_wave()
                || base.refineries >= ALLIED_MINES
                || self.infantry_orders < GI_RESERVE
                || now >= ALLIED_RESUME
                || self.intel.imminent)
            && (self.view.side != Faction::Yuri
                || base.refineries >= WAIT_MINES
                || now >= 5300
                || self.intel.imminent
                || self.infantry_orders < 7)
            && (self.infantry_orders < 60
                || roster.iter().filter(|u| u.kind == Kind::Rifle).count() < 60)
            && self.view.own(Prop::Factory_Infantry_Queued) == 0
            && self.view.permitted(Kind::Rifle)
            && self.submit(Order::queue_production(self.view.ty(Kind::Rifle)))
        {
            self.infantry_orders += 1;
            if self.retired_yard && self.infantry_orders % 30 == 0 {
                event(
                    "SK replacements",
                    &[self.infantry_orders, base.cash, base.miners],
                );
            }
        }
        if base.factories > 0 {
            self.queue_checks += 1;
            if self.view.own(Prop::Factory_Vehicle_Queued) == 0
                && self.view.own(Prop::Factory_Vehicle_Ready) == 0
            {
                self.production_idle += 1;
            }
        }
        if self.view.own(Prop::Factory_Vehicle_Ready) != 0 {
            self.submit(Order::take_product(3));
        } else if base.factories > 0 && self.view.own(Prop::Factory_Vehicle_Queued) == 0 {
            if self.harbor_first(now)
                && base.miners >= 2
                && base.cash < 3500
                && roster.get(Kind::Heavy).is_none()
            {
                return;
            }
            if LATE_PRESSURE == 2
                && self.view.side == Faction::Yuri
                && self.infantry_pressure
                && self.supply_front(now, base)
                && base.miners > 0
                && base.cash < 1300
            {
                return;
            }
            let choice = if self.invest() {
                let Some(ty) = self.reserve_vehicle(now, roster) else {
                    return;
                };
                ty
            } else if self.gatling() && base.miners > 0 && base.supports < GUNS && now < GUN_END {
                Kind::Support
            } else if self.supply_front(now, base) {
                Kind::Tank
            } else {
                self.view.side.vehicle(
                    base,
                    now,
                    self.infantry_pressure,
                    self.attacks > 0,
                    self.intel.imminent,
                )
            };
            let queued = self.view.permitted(choice)
                && self.submit(Order::queue_production(self.view.ty(choice)));
            if queued && self.gatling() && choice == Kind::Support {
                event("SK rapid", &[base.supports, base.tanks, base.cash]);
            }
        }
    }
}
