use crate::{behavior::Activity, geometry::Bounds};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    ScentTrail,
    ReadingSpot,
    DanceSpot,
    CloudPlay,
    CuriousStroll,
}

impl Kind {
    pub const ALL: [Self; 5] = [
        Self::ScentTrail,
        Self::ReadingSpot,
        Self::DanceSpot,
        Self::CloudPlay,
        Self::CuriousStroll,
    ];

    pub fn for_activity(activity: Activity) -> Option<Self> {
        match activity {
            Activity::Curious | Activity::Sneeze => Some(Self::ScentTrail),
            Activity::Read => Some(Self::ReadingSpot),
            Activity::Dance => Some(Self::DanceSpot),
            Activity::Play => Some(Self::CloudPlay),
            Activity::Stretch | Activity::EarWiggle | Activity::LookAround => {
                Some(Self::CuriousStroll)
            }
            _ => None,
        }
    }

    pub fn beat(self, index: usize) -> Option<(Activity, f64)> {
        let beats = match self {
            Self::ScentTrail => [
                (Activity::Curious, 4.),
                (Activity::Sneeze, 2.),
                (Activity::Shy, 4.),
            ],
            Self::ReadingSpot => [
                (Activity::LookAround, 3.),
                (Activity::Read, 15.),
                (Activity::EarWiggle, 4.),
            ],
            Self::DanceSpot => [
                (Activity::Stretch, 4.),
                (Activity::Dance, 8.),
                (Activity::Happy, 4.),
            ],
            Self::CloudPlay => [
                (Activity::Curious, 3.),
                (Activity::Play, 10.),
                (Activity::PawPlay, 5.),
            ],
            Self::CuriousStroll => [
                (Activity::LookAround, 4.),
                (Activity::EarWiggle, 4.),
                (Activity::Wave, 4.),
            ],
        };
        beats.get(index).copied()
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Phase {
    Outbound,
    Moment(usize),
    Homebound,
}

pub struct Excursion {
    pub kind: Kind,
    pub destination: (f32, f32),
    pub home: (f32, f32),
    pub phase: Phase,
    pub due: f64,
    pub expires: f64,
}

impl Excursion {
    pub fn new(kind: Kind, destination: (f32, f32), home: (f32, f32), now: f64) -> Self {
        Self {
            kind,
            destination,
            home,
            phase: Phase::Outbound,
            due: now,
            expires: now + 100.,
        }
    }

    pub fn hold(&mut self, elapsed: f64) {
        self.due += elapsed;
        self.expires += elapsed;
    }
}

pub fn destination(
    origin: (f32, f32),
    size: (u32, u32),
    bounds: Bounds,
    angle: f32,
    distance: f32,
) -> (f32, f32) {
    bounds.clamp(
        (
            origin.0 + angle.cos() * distance,
            origin.1 + angle.sin() * distance * 0.55,
        ),
        size,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_outing_has_a_short_awake_sequence_and_a_finite_deadline() {
        for kind in Kind::ALL {
            let mut length = 0.;
            for beat in 0..3 {
                let (activity, seconds) = kind.beat(beat).unwrap();
                assert!(!matches!(
                    activity,
                    Activity::Nap | Activity::CozyNap | Activity::Drowsy
                ));
                length += seconds;
            }
            assert!(length <= 25.);
            assert!(kind.beat(3).is_none());
            let mut visit = Excursion::new(kind, (20., 30.), (0., 0.), 10.);
            visit.hold(20.);
            assert_eq!(visit.expires, 130.);
            assert_eq!(visit.due, 30.);
        }
    }

    #[test]
    fn destinations_stay_on_negative_coordinate_displays_without_crossing_to_another_monitor() {
        let bounds = Bounds {
            x: -1200,
            y: -200,
            width: 1200,
            height: 900,
        };
        for step in 0..100 {
            let point = destination((-1180., -180.), (128, 89), bounds, step as f32 * 0.1, 260.);
            assert_eq!(bounds.clamp(point, (128, 89)), point);
            assert!((point.0 + 1180.).hypot(point.1 + 180.) <= 261.);
        }
    }
}
