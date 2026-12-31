//! Close armor response for a screened Soviet column. Every target and
//! every selected soldier belongs to the current view, never a prior frame.
use super::*;
use vera20k_sdk::Command;

impl Player {
    pub(super) fn avoid_tracks(
        &mut self,
        now: i32,
        r: &Roster,
        sight: &view::Sight,
        home: Point,
        goal: Point,
    ) {
        if TRACKS == 0
            || !self.response.covered_conscripts
            || !self.engaged
            || now % TRACK_PERIOD != 4
        {
            return;
        }
        let mut vehicles = [(Point::default(), Techno(0)); 8];
        let mut count = 0;
        for v in sight.live[..sight.n]
            .iter()
            .filter(|v| {
                !v.contact.structure
                    && (matches!(v.contact.kind, Kind::Tank | Kind::Advanced)
                        || (INCLUDE_MINERS > 0 && v.contact.kind == Kind::Miner))
            })
            .take(8)
        {
            vehicles[count] = (v.contact.at, v.target);
            count += 1;
        }
        if count == 0 {
            return;
        }
        let mut shooters = [Techno(0); 40];
        let mut at = [Point::default(); 40];
        let mut sidestep = [Techno(0); 16];
        let (mut na, mut nd) = (0, 0);
        let mut clusters = [0; 8];
        for u in r.iter().filter(|u| u.kind == Kind::Rifle).take(56) {
            let (mut best, mut gap) = (0, i32::MAX);
            for (i, &(p, _)) in vehicles[..count].iter().enumerate() {
                let d = u.at.distance2(p);
                if d < gap {
                    best = i;
                    gap = d
                }
            }
            if gap > TRACK_FOCUS.max(TRACK_DISTANCE) {
                continue;
            }
            if TRACKS != 3 && gap <= TRACK_DISTANCE && nd < sidestep.len() {
                if TRACKS == 1 {
                    sidestep[nd] = u.actor;
                    nd += 1;
                    continue;
                }
                let choices =
                    crate::spacing::options(home, goal, u.at, vehicles[best].0, TRACK_STEP);
                if let Some(p) = choices
                    .into_iter()
                    .find(|&p| p != u.at && self.view.known_step(p))
                    && self.submit(Order::move_to(&[u.actor], cell(p)))
                {
                    nd += 1;
                    continue;
                }
            }
            if TRACKS >= 3 && gap <= TRACK_FOCUS && na < shooters.len() {
                shooters[na] = u.actor;
                at[na] = u.at;
                na += 1;
                clusters[best] += 1;
            }
        }
        if nd > 0 && TRACKS == 1 {
            self.submit(Order::new(Command::Scatter, 0, 0, &sidestep[..nd]));
        }
        let mut held = 0;
        if na >= 4
            && let Some(i) = (0..count).max_by_key(|&j| clusters[j])
        {
            let (p, target) = vehicles[i];
            for j in 0..na {
                if p.distance2(at[j]) <= TRACK_FOCUS {
                    shooters[held] = shooters[j];
                    held += 1;
                }
            }
            if held >= 4 && self.view.visible_enemy(target) {
                self.submit(Order::attack(&shooters[..held], target));
            }
        }
        if (nd > 0 || held >= 4) && now % 120 == 4 {
            event("SK treads", &[count as i32, nd as i32, held as i32]);
        }
    }
}
