use sdl3::{EventPump, event::Event, video::Window};
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Default)]
pub(super) struct Demand {
    pub motion: bool,
    pub animated: bool,
    pub suspended: bool,
    pub limited: bool,
}

pub(super) fn refresh(window: &Window) -> f32 {
    window
        .get_display()
        .and_then(|display| display.get_mode())
        .map_or(60., |mode| valid_refresh(mode.refresh_rate))
}

fn valid_refresh(hz: f32) -> f32 {
    if hz.is_finite() && hz >= 24. {
        hz.min(240.)
    } else {
        60.
    }
}

pub(super) fn interval(hz: f32, demand: Demand) -> Duration {
    if demand.suspended {
        return Duration::from_millis(200);
    }
    if demand.motion {
        return Duration::from_secs_f64(
            1. / f64::from(if demand.limited {
                valid_refresh(hz).min(60.)
            } else {
                valid_refresh(hz)
            }),
        );
    }
    if demand.animated && !demand.limited {
        Duration::from_millis(33)
    } else {
        Duration::from_millis(100)
    }
}

pub(super) struct FramePacer {
    last: Instant,
    pub hz: f32,
}

impl FramePacer {
    pub fn new(hz: f32) -> Self {
        Self {
            last: Instant::now(),
            hz: valid_refresh(hz),
        }
    }

    pub fn wait(&mut self, events: &mut EventPump, demand: Demand) -> Option<Event> {
        let deadline = self.last + interval(self.hz, demand);
        let event = events.wait_event_timeout(deadline.saturating_duration_since(Instant::now()));
        let finish = if (demand.motion && !demand.suspended) || event.is_none() {
            deadline
        } else if matches!(event, Some(Event::MouseMotion { .. })) {
            self.last
                + interval(
                    self.hz,
                    Demand {
                        motion: true,
                        limited: demand.limited,
                        ..Demand::default()
                    },
                )
        } else {
            Instant::now()
        };
        let remaining = finish.saturating_duration_since(Instant::now());
        if !remaining.is_zero() {
            std::thread::sleep(remaining);
        }
        self.last = Instant::now();
        event.or_else(|| events.poll_event())
    }
}

pub(super) fn check() -> Result<(), String> {
    let sdl = sdl3::init().map_err(|e| e.to_string())?;
    let video = sdl.video().map_err(|e| e.to_string())?;
    let window = video
        .window("Cinnamoroll · Frame pacing check", 128, 89)
        .set_flags(
            sdl3::video::WindowFlags::BORDERLESS
                | sdl3::video::WindowFlags::TRANSPARENT
                | sdl3::video::WindowFlags::UTILITY
                | sdl3::video::WindowFlags::HIGH_PIXEL_DENSITY,
        )
        .position(20, 80)
        .build()
        .map_err(|e| e.to_string())?;
    let hz = refresh(&window);
    let mut canvas = sdl3::render::create_renderer(window, None).map_err(|e| e.to_string())?;
    let creator = canvas.texture_creator();
    let pixels = canvas.window().size_in_pixels();
    let animation = crate::art::Animation::new(crate::behavior::Activity::Walk, 1., pixels)?;
    let mut texture = super::window::create_texture(&creator, pixels)?;
    let mut uploaded = None;
    let mut events = sdl.event_pump().map_err(|e| e.to_string())?;
    let mut pacer = FramePacer::new(hz);
    let demand = Demand {
        motion: true,
        ..Demand::default()
    };
    let mut intervals = Vec::new();
    let mut last = Instant::now();
    for step in 0..(hz as usize * 2 + 30) {
        pacer.wait(&mut events, demand);
        for _ in events.poll_iter() {}
        let position = (20. + step as f32 * 0.43, 80.);
        canvas.window_mut().set_position(
            sdl3::video::WindowPos::Positioned(position.0.round() as i32),
            sdl3::video::WindowPos::Positioned(80),
        );
        let frame = animation.frame(step as f64 / f64::from(hz), false);
        if uploaded != Some(frame.data().as_ptr()) {
            texture
                .update(None, frame.data(), pixels.0 as usize * 4)
                .map_err(|e| e.to_string())?;
            uploaded = Some(frame.data().as_ptr());
        }
        let offset = crate::geometry::subpixel_offset(position, (128, 89), pixels);
        canvas.set_draw_color(sdl3::pixels::Color::RGBA(0, 0, 0, 0));
        canvas.clear();
        canvas
            .copy_ex(
                &texture,
                None,
                Some(sdl3::render::FRect::new(
                    offset.0,
                    offset.1,
                    pixels.0 as f32,
                    pixels.1 as f32,
                )),
                0.,
                None,
                false,
                false,
            )
            .map_err(|e| e.to_string())?;
        canvas.present();
        if step >= 30 {
            intervals.push(last.elapsed().as_secs_f64() * 1000.);
        }
        last = Instant::now();
    }
    let average = intervals.iter().sum::<f64>() / intervals.len() as f64;
    intervals.sort_by(f64::total_cmp);
    let p95 = intervals[(intervals.len() as f64 * 0.95) as usize];
    println!(
        "Native movement/render pacing: display {hz:.1} Hz, {:.1} updates/s, mean {average:.2} ms, p95 {p95:.2} ms",
        1000. / average
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn motion_follows_refresh_without_making_idle_or_sleep_busy() {
        for hz in [60., 120., 144., 240.] {
            let motion = Demand {
                motion: true,
                ..Demand::default()
            };
            assert!((interval(hz, motion).as_secs_f64() * f64::from(hz) - 1.).abs() < 0.0001);
            assert_eq!(interval(hz, Demand::default()), Duration::from_millis(100));
            assert_eq!(
                interval(
                    hz,
                    Demand {
                        suspended: true,
                        ..motion
                    }
                ),
                Duration::from_millis(200)
            );
            assert!(
                interval(
                    hz,
                    Demand {
                        limited: true,
                        ..motion
                    }
                ) >= Duration::from_secs_f64(1. / 60.)
            );
        }
        assert_eq!(valid_refresh(0.), 60.);
        assert_eq!(valid_refresh(f32::NAN), 60.);
        assert_eq!(valid_refresh(360.), 240.);
    }
}
