//! A routed platoon waits for nearby reinforcements instead of counting
//! replacements that are still far away.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    #[default]
    Normal,
    Returning,
}

impl Phase {
    pub fn step(self, committed: bool, live: usize, nearby: usize) -> Self {
        match self {
            _ if live == 0 => Self::Normal,
            Self::Normal if committed && live < 3 => Self::Returning,
            Self::Returning if nearby >= 5 => Self::Normal,
            other => other,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Phase::*;
    #[test]
    fn no_change_before_first_attack() {
        assert_eq!(Normal.step(false, 2, 2), Normal);
        assert_eq!(Normal.step(true, 3, 1), Normal);
    }
    #[test]
    fn wait_for_actual_reinforcements() {
        assert_eq!(Normal.step(true, 2, 0), Returning);
        assert_eq!(Returning.step(false, 6, 4), Returning);
        assert_eq!(Returning.step(false, 6, 5), Normal);
        assert_eq!(Returning.step(false, 0, 0), Normal);
    }
}

/// A depleted column needs replacements at its rally point. The fallback
/// must also end if production is lost or a fresh attack reaches the base.
#[derive(Debug, Default)]
pub struct Replacements {
    since: Option<i32>,
    last_release: Option<i32>,
}

pub struct Field {
    pub now: i32,
    pub committed: bool,
    pub live: usize,
    pub nearby: usize,
    pub threatened: bool,
    pub funded: bool,
    pub finishing: bool,
}

impl Replacements {
    pub fn phase(&mut self, field: Field, retreat: usize, wait_for: usize, limit: i32) -> Phase {
        let now = field.now;
        if let Some(since) = self.since {
            if !field.funded || field.threatened || field.nearby >= wait_for || now - since >= limit
            {
                self.since = None;
                self.last_release = Some(now);
                return Phase::Normal;
            }
            return Phase::Returning;
        }
        if field.committed
            && field.live <= retreat
            && field.funded
            && !field.finishing
            && !field.threatened
            && self.last_release.is_none_or(|t| now - t >= 720)
        {
            self.since = Some(now);
            return Phase::Returning;
        }
        Phase::Normal
    }
}

#[cfg(test)]
mod reinforcement_tests {
    use super::*;
    fn field(now: i32, live: usize, nearby: usize) -> Field {
        Field {
            now,
            live,
            nearby,
            committed: true,
            threatened: false,
            funded: true,
            finishing: false,
        }
    }
    #[test]
    fn a_wipe_does_not_send_the_first_replacement_alone() {
        let mut plan = Replacements::default();
        for v in [
            field(0, 6, 1),
            field(200, 0, 0),
            field(600, 9, 6),
            field(1800, 19, 8),
        ] {
            assert_eq!(plan.phase(v, 7, 12, 2400), Phase::Returning);
        }
        assert_eq!(plan.phase(field(2000, 13, 12), 7, 12, 2400), Phase::Normal);
        assert_eq!(plan.phase(field(2020, 5, 5), 7, 12, 2400), Phase::Normal);
    }
    #[test]
    fn stop_waiting_on_production_loss_timeout_and_real_home_contact() {
        for f in [
            Field {
                funded: false,
                ..field(50, 4, 4)
            },
            field(2400, 5, 5),
            Field {
                threatened: true,
                ..field(90, 6, 5)
            },
        ] {
            let mut r = Replacements::default();
            assert_eq!(r.phase(field(0, 7, 0), 7, 12, 2400), Phase::Returning);
            assert_eq!(r.phase(f, 7, 12, 2400), Phase::Normal);
        }
        let mut r = Replacements::default();
        assert_eq!(
            r.phase(
                Field {
                    finishing: true,
                    ..field(0, 5, 0)
                },
                7,
                12,
                2400
            ),
            Phase::Normal
        );
    }
}
