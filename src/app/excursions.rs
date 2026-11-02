use super::*;
use crate::companion::excursion::{self, Excursion, Kind, Phase};

impl Pet {
    pub(super) fn start_excursion(&mut self, kind: Kind, now: f64, low_battery: bool) -> bool {
        if !self.settings.wandering
            || !self.settings.extras.ambient_surprises
            || self.settings.reduced_motion
            || low_battery
            || self.hidden
            || self.brain.paused
            || self.drag.is_some()
            || self.quiet_busy()
            || self.play.busy()
            || self.companion.item.is_some()
        {
            return false;
        }
        let size = self.size();
        let bounds = self.bounds();
        let radius = (size.0 as f32 * 2.).clamp(120., 260.);
        let angle = fastrand::f32() * std::f32::consts::TAU;
        let destination = (0..8).find_map(|index| {
            let point = excursion::destination(
                self.position,
                size,
                bounds,
                angle + index as f32 * 0.8,
                radius,
            );
            ((point.0 - self.position.0).hypot(point.1 - self.position.1) >= 60.
                && self.settings.extras.comfort.allows(point, size)
                && self
                    .settings
                    .extras
                    .comfort
                    .waypoint(self.position, point, size, bounds)
                    != self.position)
                .then_some(point)
        });
        let Some(destination) = destination else {
            return false;
        };
        let home = if self.settings.cozy_corner {
            crate::companion::corner_home(
                self.settings.corner_position,
                self.position,
                size,
                bounds,
            )
        } else {
            self.position
        };
        self.interact(Activity::Turn, now);
        self.companion.excursion = Some(Excursion::new(kind, destination, home, now));
        true
    }

    pub(super) fn advance_excursion(
        &mut self,
        now: f64,
        dt: f32,
        window: &mut Window,
        low_battery: bool,
    ) -> bool {
        let Some(mut trip) = self.companion.excursion.take() else {
            return false;
        };
        if !self.settings.wandering
            || !self.settings.extras.ambient_surprises
            || self.settings.reduced_motion
            || low_battery
            || now >= trip.expires
        {
            self.start(Activity::Idle, now);
            return true;
        }
        match trip.phase {
            Phase::Outbound => {
                if self.move_toward(trip.destination, now, dt * 0.85, window, false) {
                    trip.phase = Phase::Moment(0);
                    let (activity, duration) = trip.kind.beat(0).unwrap_or((Activity::Idle, 1.));
                    self.start(activity, now);
                    trip.due = now + duration;
                    self.brain.until = trip.due;
                }
            }
            Phase::Moment(index) if now >= trip.due => {
                if let Some((activity, duration)) = trip.kind.beat(index + 1) {
                    trip.phase = Phase::Moment(index + 1);
                    self.start(activity, now);
                    trip.due = now + duration;
                    self.brain.until = trip.due;
                } else {
                    trip.phase = Phase::Homebound;
                }
            }
            Phase::Homebound => {
                if self.move_toward(trip.home, now, dt * 0.65, window, false) {
                    self.settle_motion(now);
                    return true;
                }
            }
            Phase::Moment(_) => {}
        }
        self.companion.excursion = Some(trip);
        true
    }
}
