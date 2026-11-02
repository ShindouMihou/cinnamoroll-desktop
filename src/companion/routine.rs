use crate::behavior::Activity;

#[derive(Default)]
pub struct Routine {
    remaining: Vec<Activity>,
    last: Option<Activity>,
}

impl Routine {
    pub const COUNT: usize = 14;
    pub fn next_at(&mut self, hour: u32) -> Activity {
        if self.remaining.is_empty() {
            self.remaining.extend([
                Activity::TeaSip,
                Activity::PlushHug,
                Activity::EarWiggle,
                Activity::Read,
                Activity::Dance,
                Activity::Play,
                Activity::Wave,
                Activity::Stretch,
                Activity::Curious,
                Activity::Sneeze,
                Activity::Shy,
                Activity::Excited,
                Activity::Snack,
                Activity::LookAround,
            ]);
            fastrand::shuffle(&mut self.remaining);
            if self.remaining.last().copied() == self.last {
                self.remaining.swap(0, Self::COUNT - 1);
            }
        }
        let family = |activity| match activity {
            Activity::Read | Activity::TeaSip | Activity::PlushHug | Activity::Snack => 0,
            Activity::Dance | Activity::Play | Activity::Excited => 1,
            _ => 2,
        };
        let last_family = self.last.map(family);
        let varied = self
            .remaining
            .iter()
            .any(|activity| Some(family(*activity)) != last_family);
        let weights: Vec<u32> = self
            .remaining
            .iter()
            .map(|activity| {
                if varied && Some(family(*activity)) == last_family {
                    return 0;
                }
                if (!(7..20).contains(&hour) && family(*activity) == 0)
                    || ((7..11).contains(&hour) && *activity == Activity::Stretch)
                {
                    3
                } else {
                    1
                }
            })
            .collect();
        let mut roll = fastrand::u32(..weights.iter().sum::<u32>());
        let mut chosen = self.remaining.len() - 1;
        for (index, weight) in weights.into_iter().enumerate() {
            if roll < weight {
                chosen = index;
                break;
            }
            roll -= weight;
        }
        let activity = self.remaining.swap_remove(chosen);
        self.last = Some(activity);
        activity
    }

    pub fn delay(quiet_seconds: f64, first: bool) -> f64 {
        let minimum = if first { 45. } else { 120. };
        let spread = if first { 45. } else { 120. };
        quiet_seconds.max(minimum) + fastrand::f64() * spread
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shuffled_routines_exhaust_the_collection_and_avoid_boundary_repeats() {
        let mut routine = Routine::default();
        let mut last = None;
        for _ in 0..100 {
            let mut seen = std::collections::HashSet::new();
            for _ in 0..Routine::COUNT {
                let next = routine.next_at(12);
                assert_ne!(Some(next), last);
                assert!(seen.insert(next));
                last = Some(next);
            }
        }
    }

    #[test]
    fn routine_delays_respect_long_quiet_preferences() {
        for first in [true, false] {
            assert!(Routine::delay(600., first) >= 600.);
        }
    }
}
