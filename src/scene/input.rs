use super::*;

pub(crate) struct InputPosition {
    pub pointer: (f32, f32),
    pub pet: (f32, f32),
}

impl Scene {
    pub fn handle(
        &mut self,
        event: &Event,
        c: &mut Companion,
        s: &mut Settings,
        now: f64,
        position: InputPosition,
        mouse: &MouseUtil,
    ) -> (Option<Activity>, bool) {
        let InputPosition { pointer, pet } = position;
        let learned_before = s.extras.favorites.clone();
        if self
            .hint
            .as_ref()
            .is_some_and(|hint| event.get_window_id() == Some(hint.id()))
        {
            return (None, false);
        }
        if self
            .dream
            .as_ref()
            .is_some_and(|w| event.get_window_id() == Some(w.id()))
        {
            if matches!(
                event,
                Event::MouseButtonDown {
                    mouse_btn: MouseButton::Left,
                    ..
                }
            ) {
                c.moments.dream = Some((now + 2., 3));
                c.moments.next_dream = now + 180.;
            }
            return (None, false);
        }
        let corner = self
            .corner
            .as_ref()
            .is_some_and(|w| event.get_window_id() == Some(w.id()));
        match event {
            Event::MouseButtonDown {
                mouse_btn: MouseButton::Left,
                x,
                y,
                ..
            } => {
                if corner {
                    if c.cozy_return.take().is_some() {
                        c.item = None;
                    }
                    c.paw_offer = None;
                    let cancelled_outing = c.excursion.take().is_some();
                    let Some(window) = self.corner.as_ref() else {
                        return (None, false);
                    };
                    self.pending_move = Some(crate::companion::comfort::MoveSnapshot {
                        pet,
                        corner: s.corner_position,
                    });
                    self.corner_drag = Some(CornerDrag::new(
                        pointer,
                        window.canvas.window().position(),
                        self.settled_offset,
                    ));
                    mouse.capture(true);
                    if cancelled_outing {
                        return (Some(Activity::Idle), false);
                    }
                } else if let Some(item) = c.item.as_mut() {
                    c.cozy_return = None;
                    c.after_action = None;
                    c.rhythm.settle(now, f64::from(s.idle_pause_seconds));
                    if !item.remembered {
                        item.remembered = true;
                        s.extras.favorites.remember(item.kind);
                    }
                    if item.kind == Kind::Plush {
                        item.carried = false;
                    }
                    if item.kind == Kind::KeepsakeBox {
                        item.stage ^= 128;
                        item.expires = now + 120.;
                        return (Some(Activity::GiftOpen), false);
                    }
                    if item.kind == Kind::Breathing {
                        return (None, false);
                    }
                    if item.kind == Kind::HideCups {
                        item.expires = now + 120.;
                        let size = item.kind.size();
                        let point = self
                            .item
                            .as_ref()
                            .map_or((*x, *y), |overlay| overlay.art_point((*x, *y)));
                        let chosen = item.cups.as_mut().is_some_and(|game| {
                            game.hit(point, size)
                                .is_some_and(|index| game.click(index, now))
                        });
                        return (chosen.then_some(Activity::CupPeek), false);
                    } else if item.kind == Kind::Parcel {
                        item.stage = 1;
                        item.activated = true;
                        item.last_pop = now;
                    } else if item.kind == Kind::Palette {
                        s.extras.palette.rotate_left(1);
                        item.activated = true;
                        return (Some(Activity::Curious), true);
                    } else if item.kind == Kind::Bubbles {
                        let point = self
                            .item
                            .as_ref()
                            .map_or((*x, *y), |overlay| overlay.art_point((*x, *y)));
                        if !item.pop_at(point) {
                            return (None, false);
                        }
                        let empty = item.bubbles == 0;
                        item.last_pop = now;
                        if empty {
                            c.item = None;
                            c.after_action = Some((now + 2., Activity::Happy));
                        }
                        return (Some(Activity::BubblePop), false);
                    } else if !item.carried {
                        self.item_offset =
                            (pointer.0 - item.position.0, pointer.1 - item.position.1);
                        item.grab(now);
                        mouse.capture(true);
                    }
                }
            }
            Event::MouseButtonDown {
                mouse_btn: MouseButton::Right,
                ..
            } => {
                if corner {
                    c.paw_offer = None;
                    c.excursion = None;
                    if c.cozy_return.take().is_some() {
                        c.item = None;
                    }
                    c.after_action = None;
                    c.resting = true;
                    c.study.paused = c.study.active();
                    return (Some(Activity::CozyNap), false);
                }
                let saved =
                    if let Some(item) = c.item.as_ref().filter(|i| i.kind == Kind::ClearZone) {
                        let size = item.size();
                        if s.extras.comfort.zones.len() < 8 {
                            s.extras.comfort.zones.push(Bounds {
                                x: (item.position.0 - size.0 as f32 / 2.).round() as i32,
                                y: (item.position.1 - size.1 as f32 / 2.).round() as i32,
                                width: size.0,
                                height: size.1,
                            });
                        }
                        true
                    } else {
                        false
                    };
                c.item = None;
                c.cozy_return = None;
                c.sniff_since = None;
                mouse.capture(false);
                return (None, saved);
            }
            Event::MouseWheel { y, .. } => {
                if let Some(item) = c.item.as_mut().filter(|i| i.kind == Kind::ClearZone) {
                    item.stage =
                        (i32::from(item.stage) + if *y > 0. { 1 } else { -1 }).clamp(0, 12) as u8;
                }
            }
            Event::MouseButtonUp {
                mouse_btn: MouseButton::Left,
                ..
            } => {
                mouse.capture(false);
                if let Some(drag) = self.corner_drag.take() {
                    self.pending_move = None;
                    let moved = drag.moved;
                    if !moved {
                        c.resting = true;
                        c.study.paused = c.study.active();
                    }
                    return (if moved { None } else { Some(Activity::CozyNap) }, moved);
                }
                if let Some(item) = c.item.as_mut() {
                    if item.held {
                        c.rhythm.settle(now, f64::from(s.idle_pause_seconds));
                    }
                    item.release_at(now);
                }
            }
            Event::Window {
                win_event: WindowEvent::FocusLost,
                ..
            } => {
                let save = self.corner_drag.take().is_some();
                if let Some(item) = c.item.as_mut() {
                    if item.held {
                        c.rhythm.settle(now, f64::from(s.idle_pause_seconds));
                    }
                    item.release_at(now);
                }
                mouse.capture(false);
                return (None, save);
            }
            Event::Window {
                win_event: WindowEvent::Exposed | WindowEvent::PixelSizeChanged(_, _),
                ..
            } => {
                if corner {
                    if let Some(w) = self.corner.as_mut() {
                        w.invalidate();
                    }
                } else if let Some(w) = self.item.as_mut() {
                    w.invalidate();
                }
            }
            Event::Window {
                win_event: WindowEvent::CloseRequested,
                ..
            } => {
                if corner {
                    s.cozy_corner = false;
                    c.resting = false;
                    return (None, true);
                } else {
                    c.item = None;
                }
            }
            Event::KeyDown {
                keycode: Some(sdl3::keyboard::Keycode::Escape),
                ..
            } => {
                let was_playing = c
                    .item
                    .as_ref()
                    .is_some_and(|item| item.kind != Kind::ClearZone);
                c.clear_play();
                c.rhythm.settle(now, f64::from(s.idle_pause_seconds));
                return (
                    Some(if was_playing {
                        Activity::Happy
                    } else {
                        Activity::Idle
                    }),
                    false,
                );
            }
            _ => {}
        }
        (None, s.extras.favorites != learned_before)
    }
}
