use super::*;
use crate::companion::world::Item;

impl Pet {
    pub(super) fn maybe_item(&mut self, now: f64, low_battery: bool) {
        if !self.settings.extras.surprise_items {
            return;
        }
        if self.companion.next_item == 0. {
            self.schedule_item(now);
        }
        if !self.companion.rhythm.ready(now)
            || now < self.companion.next_item
            || self.hidden
            || self.brain.paused
            || self.settings.reduced_motion
            || low_battery
            || self.drag.is_some()
            || self.quiet_busy()
            || self.companion.item.is_some()
            || self.play.busy()
            || self.brain.activity != Activity::Idle
            || now - self.brain.started < 15.
        {
            return;
        }
        self.schedule_item(now);
        let kind = self
            .settings
            .extras
            .favorites
            .choose(self.companion.last_surprise_item);
        let pet = self.size();
        let home = self.settings.cozy_corner.then(|| {
            crate::companion::corner_home(
                self.settings.corner_position,
                self.position,
                pet,
                self.bounds(),
            )
        });
        let point =
            crate::companion::placement::item_center(kind, self.position, pet, self.bounds(), home);
        let size = kind.size();
        let Some(top_left) = self.settings.extras.comfort.placement(
            (point.0 - size.0 as f32 / 2., point.1 - size.1 as f32 / 2.),
            size,
            self.bounds(),
        ) else {
            return;
        };
        let point = (
            top_left.0 + size.0 as f32 / 2.,
            top_left.1 + size.1 as f32 / 2.,
        );
        let mut item = Item::new(kind, point, now);
        item.spontaneous = true;
        item.expires = now + 120.;
        self.companion.item = Some(item);
        self.companion.last_surprise_item = Some(kind);
        self.companion.rhythm.settle(now, self.brain.quiet_seconds);
        self.start(Activity::Wave, now);
    }

    fn schedule_item(&mut self, now: f64) {
        let interval = f64::from(self.settings.extras.item_interval_minutes) * 60.;
        self.companion.next_item = now + interval * (0.8 + fastrand::f64() * 0.4);
    }
}
