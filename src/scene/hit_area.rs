use crate::art::{self, Decoration};
use tiny_skia::{Pixmap, PixmapPaint, Transform};

pub(super) const ITEM_PADDING: u32 = 12;

pub(super) fn frame(
    kind: Decoration,
    size: (u32, u32),
    pixels: (u32, u32),
    padding: u32,
    tick: u64,
) -> Result<Pixmap, String> {
    let inset = (
        (padding as f64 * f64::from(pixels.0) / f64::from(size.0)).round() as u32,
        (padding as f64 * f64::from(pixels.1) / f64::from(size.1)).round() as u32,
    );
    let art_size = (pixels.0 - inset.0 * 2, pixels.1 - inset.1 * 2);
    let art = art::decoration(kind, art_size, tick as f32 / 10.)?;
    if padding == 0 {
        return Ok(art);
    }
    let mut image = Pixmap::new(pixels.0, pixels.1).ok_or("Cannot allocate item hit area")?;
    image.draw_pixmap(
        inset.0 as i32,
        inset.1 as i32,
        art.as_ref(),
        &PixmapPaint::default(),
        Transform::identity(),
        None,
    );
    // SDL treats alpha zero as click-through; one preserves the invisible grab margin on both platforms.
    let hit =
        tiny_skia::PremultipliedColorU8::from_rgba(1, 1, 1, 1).ok_or("Invalid hit-area alpha")?;
    for pixel in image.pixels_mut() {
        if pixel.alpha() == 0 {
            *pixel = hit;
        }
    }
    Ok(image)
}

pub(super) fn highlight(image: &mut Pixmap, logical: (u32, u32)) {
    let scale = image.width() as f32 / logical.0 as f32;
    if let Some(rect) = tiny_skia::Rect::from_xywh(
        3. * scale,
        3. * scale,
        image.width() as f32 - 6. * scale,
        image.height() as f32 - 6. * scale,
    ) && let Some(path) = tiny_skia::PathBuilder::from_oval(rect)
    {
        let mut paint = tiny_skia::Paint::default();
        paint.set_color_rgba8(126, 190, 222, 110);
        image.stroke_path(
            &path,
            &paint,
            &tiny_skia::Stroke {
                width: 1.5 * scale,
                ..Default::default()
            },
            Transform::identity(),
            None,
        );
    }
}

pub(super) fn hint_position(
    center: (f32, f32),
    size: (u32, u32),
    bounds: crate::geometry::Bounds,
) -> (f32, f32) {
    let below = (
        center.0 - 90.,
        center.1 + size.1 as f32 / 2. + ITEM_PADDING as f32 + 4.,
    );
    if bounds.clamp(below, (180, 24)) == below {
        return below;
    }
    crate::geometry::place_next_to(
        crate::geometry::Bounds {
            x: (center.0 - size.0 as f32 / 2. - ITEM_PADDING as f32).floor() as i32,
            y: (center.1 - size.1 as f32 / 2. - ITEM_PADDING as f32).floor() as i32,
            width: size.0 + ITEM_PADDING * 2,
            height: size.1 + ITEM_PADDING * 2,
        },
        (180, 24),
        bounds,
        4.,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hints_cannot_cover_the_grab_area_when_an_item_is_at_the_display_floor() {
        let bounds = crate::geometry::Bounds {
            x: -1000,
            y: -100,
            width: 1000,
            height: 800,
        };
        let center = (-500., 682.);
        let point = hint_position(center, (36, 36), bounds);
        assert!(
            point.0 + 180. <= center.0 - 30.
                || point.0 >= center.0 + 30.
                || point.1 + 24. <= center.1 - 30.
                || point.1 >= center.1 + 30.
        );
        assert_eq!(bounds.clamp(point, (180, 24)), point);
    }

    #[test]
    fn hover_feedback_changes_the_margin_without_changing_target_dimensions() {
        let mut image = frame(Decoration::Ball, (60, 60), (120, 120), ITEM_PADDING, 0).unwrap();
        let original = image.data().to_vec();
        highlight(&mut image, (60, 60));
        assert_eq!((image.width(), image.height()), (120, 120));
        assert_ne!(original, image.data());
    }

    #[test]
    fn non_item_overlays_keep_the_original_transparency() {
        let art = art::decoration(Decoration::Ball, (36, 36), 0.).unwrap();
        let image = frame(Decoration::Ball, (36, 36), (36, 36), 0, 0).unwrap();
        assert_eq!(art.data(), image.data());
        assert_eq!(image.pixels()[0].alpha(), 0);
    }

    #[test]
    fn small_items_accept_clicks_in_the_padding_and_transparent_gaps_at_every_scale() {
        for (pixels, art_pixels, inset) in [
            (60, 36, 12),
            (75, 45, 15),
            (90, 54, 18),
            (120, 72, 24),
            (180, 108, 36),
        ] {
            let image = frame(
                Decoration::Ball,
                (60, 60),
                (pixels, pixels),
                ITEM_PADDING,
                0,
            )
            .unwrap();
            assert!(
                image.pixels()[0].alpha() > 0,
                "Padded grab area still passes clicks through"
            );
            let art = art::decoration(Decoration::Ball, (art_pixels, art_pixels), 0.).unwrap();
            for y in 0..art_pixels {
                for x in 0..art_pixels {
                    let original = art.pixel(x, y).unwrap();
                    let actual = image.pixel(x + inset, y + inset).unwrap();
                    if original.alpha() != 0 {
                        assert_eq!(original, actual, "Visible artwork changed");
                    } else {
                        assert!(actual.alpha() > 0);
                    }
                }
            }
        }
    }
}
