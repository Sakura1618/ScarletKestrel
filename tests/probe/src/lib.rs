//! Negative fixtures only. Never included in the candidate or an evaluation.
#![no_std]
use vera20k_sdk::prelude::*;

#[cfg(not(feature = "stop"))]
fn start() {
    use vera20k_sdk::{get, set};
    let me = House(get(Global, Prop::SeatHouse).unwrap_or_default());
    if me.is_none() || get(me, Prop::ControlDomains) != Err(Status::Refused) {
        log("probe rejected nonstandard host");
        return;
    }
    // Fixture seats are fixed by the isolated test harness.
    let other = House::from_index(2);
    let denied = Err(Status::Refused);
    let mut buffer = [0; 16];
    let own = Find::objects().owned_by(me).first();
    let foreign = Find::objects().owned_by(other).seen_by(other).page(&mut buffer, 0);
    if matches!(foreign, Ok((0, _))) && get(other, Prop::Money) == Err(Status::Refused)
        && get(other, Prop::Factory_Vehicle_Queued) == Err(Status::Refused) {
        log("probe visibility OK");
    }
    if Action::add_money(me, 1) == denied
        && set(me, Prop::InstantProduction, 1) == denied
        && set(me, Prop::IgnorePrerequisites, 1) == denied
        && set(me, Prop::ControlDomains, 0) == denied {
        log("probe writes OK");
    }
    if own != NO_HANDLE && other.order(&Order::stop(&[Techno(own)])) == denied {
        log("probe foreign OK");
    }
}

#[cfg(feature = "stop")]
fn start() {
    log("probe deliberate trap on frame callback");
}
fn tick() {
    #[cfg(feature = "stop")]
    if frame() >= 6 {
        fail("probe stop");
    }
}
vera20k_sdk::on_scenario_start!(start);
vera20k_sdk::on_frame!(tick);
