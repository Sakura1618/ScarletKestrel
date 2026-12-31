//! Infantry, vehicle and ship queues. All orders still pass host prerequisites.
use super::*;

impl Player {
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
            // A specialist already took the infantry queue.
        } else if self.infantry_orders < self.rifles()
            && self.afford_recruits(now, base)
            && (!self.harbor_first(now) || self.infantry_orders < 12)
            && base.barracks > 0
            && (self.view.side != Faction::Allied
                || self.early_mines() <= 1
                || !self.extra_wave()
                || base.refineries >= self.early_mines()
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
            if self.order_mechanical(now, base) {
                return;
            }
            let choice = if self.supply_front(now, base) {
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
            if self.view.permitted(choice) {
                self.submit(Order::queue_production(self.view.ty(choice)));
            }
        }
    }
}
