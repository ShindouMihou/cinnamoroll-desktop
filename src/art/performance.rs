use super::Animation;
use crate::{behavior::Activity, companion::preferences::Accessory};
use std::time::Instant;

pub(crate) fn run() -> Result<(), String> {
    let activities = [
        Activity::Idle,
        Activity::Walk,
        Activity::Read,
        Activity::Dance,
    ];
    let start = Instant::now();
    for _ in 0..12 {
        for activity in activities {
            let animation =
                Animation::new(activity, 1., (256, 178))?.with_accessory(Accessory::None)?;
            std::hint::black_box(animation.frame(0., false));
        }
    }
    println!(
        "48 uncached activity preparations: {:.2} ms",
        start.elapsed().as_secs_f64() * 1000.
    );
    let start = Instant::now();
    let mut cache = super::cache::AnimationCache::default();
    let mut animation = Animation::new(Activity::Idle, 1., (256, 178))?;
    for _ in 0..12 {
        for activity in activities {
            animation = cache.change(animation, activity, 1., (256, 178), Accessory::None)?;
            std::hint::black_box(animation.frame(0., false));
        }
    }
    println!(
        "48 cached activity preparations: {:.2} ms; retained frame cache: {} bytes",
        start.elapsed().as_secs_f64() * 1000.,
        cache.bytes()
    );
    Ok(())
}
