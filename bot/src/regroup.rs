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
        self.step_to(committed, live, nearby, 5)
    }

    pub fn step_to(self, committed: bool, live: usize, nearby: usize, wave: usize) -> Self {
        match self {
            _ if live == 0 => Self::Normal,
            Self::Normal if committed && live < 3 => Self::Returning,
            Self::Returning if nearby >= wave => Self::Normal,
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
