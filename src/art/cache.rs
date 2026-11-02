use super::Animation;
use crate::{behavior::Activity, companion::preferences::Accessory};
use std::collections::VecDeque;

const BUDGET: usize = 8 * 1024 * 1024;
const CAPACITY: usize = 4;

#[derive(Default)]
pub(crate) struct AnimationCache {
    entries: VecDeque<Animation>,
    bytes: usize,
}

fn matches(
    animation: &Animation,
    activity: Activity,
    facing: f32,
    size: (u32, u32),
    accessory: Accessory,
) -> bool {
    animation.activity() == activity
        && animation.matches_direction(facing)
        && animation.size() == size
        && animation.accessory() == accessory
}

fn bytes(animation: &Animation) -> usize {
    animation
        .frames
        .iter()
        .map(|frame| frame.data().len())
        .sum()
}

impl AnimationCache {
    pub fn change(
        &mut self,
        current: Animation,
        activity: Activity,
        facing: f32,
        size: (u32, u32),
        accessory: Accessory,
    ) -> Result<Animation, String> {
        if matches(&current, activity, facing, size, accessory) {
            return Ok(current);
        }
        let next = if let Some(index) = self
            .entries
            .iter()
            .position(|entry| matches(entry, activity, facing, size, accessory))
        {
            let entry = self
                .entries
                .remove(index)
                .ok_or("Missing cached animation")?;
            self.bytes -= bytes(&entry);
            entry
        } else {
            Animation::new(activity, facing, size)?.with_accessory(accessory)?
        };
        let cost = bytes(&current);
        if cost <= BUDGET {
            while self.bytes + cost > BUDGET || self.entries.len() >= CAPACITY {
                let Some(old) = self.entries.pop_front() else {
                    break;
                };
                self.bytes -= bytes(&old);
            }
            self.bytes += cost;
            self.entries.push_back(current);
        }
        Ok(next)
    }

    pub fn bytes(&self) -> usize {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn revisiting_an_activity_reuses_the_original_frames_and_obeys_memory_limits() {
        let mut cache = AnimationCache::default();
        let mut current = Animation::new(Activity::Idle, 1., (128, 89)).unwrap();
        let original = current.frame(0., false).data().as_ptr();
        current = cache
            .change(current, Activity::Walk, 1., (128, 89), Accessory::None)
            .unwrap();
        current = cache
            .change(current, Activity::Idle, 1., (128, 89), Accessory::None)
            .unwrap();
        assert_eq!(current.frame(0., false).data().as_ptr(), original);
        for activity in [
            Activity::Read,
            Activity::Dance,
            Activity::Play,
            Activity::Snack,
            Activity::Wave,
            Activity::Sneeze,
        ] {
            current = cache
                .change(current, activity, -1., (256, 178), Accessory::None)
                .unwrap();
            assert!(cache.bytes <= BUDGET);
            assert!(cache.entries.len() <= CAPACITY);
            assert_eq!(cache.bytes, cache.entries.iter().map(bytes).sum::<usize>());
        }
    }

    #[test]
    fn direction_size_and_accessory_changes_cannot_reuse_the_wrong_artwork() {
        let mut cache = AnimationCache::default();
        let right = Animation::new(Activity::Walk, 1., (128, 89)).unwrap();
        let original = right.frame(0., false).data().as_ptr();
        let left = cache
            .change(right, Activity::Walk, -1., (128, 89), Accessory::None)
            .unwrap();
        assert_ne!(left.frame(0., false).data().as_ptr(), original);
        let large = cache
            .change(left, Activity::Walk, -1., (256, 178), Accessory::None)
            .unwrap();
        assert_eq!(large.size(), (256, 178));
        let bow = cache
            .change(large, Activity::Walk, -1., (256, 178), Accessory::Bow)
            .unwrap();
        assert_eq!(bow.accessory(), Accessory::Bow);
    }
    #[test]
    fn large_frames_evict_by_bytes_and_oversized_animations_are_not_retained() {
        let mut cache = AnimationCache::default();
        let current = Animation::new(Activity::Idle, 1., (512, 358)).unwrap();
        let current = cache
            .change(current, Activity::Walk, 1., (512, 358), Accessory::None)
            .unwrap();
        let _current = cache
            .change(current, Activity::Read, 1., (512, 358), Accessory::None)
            .unwrap();
        assert_eq!(cache.entries.len(), 1);
        assert!(cache.bytes() <= BUDGET);
        let mut cache = AnimationCache::default();
        let large = Animation::new(Activity::Idle, 1., (640, 448)).unwrap();
        let _small = cache
            .change(large, Activity::Walk, 1., (128, 89), Accessory::None)
            .unwrap();
        assert_eq!(cache.bytes(), 0);
    }
}
