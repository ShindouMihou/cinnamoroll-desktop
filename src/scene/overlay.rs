use super::hit_area;
use crate::art::Decoration;
use sdl3::{
    VideoSubsystem,
    pixels::{Color, PixelFormat},
    render::{BlendMode, WindowCanvas},
    surface::Surface,
    video::{WindowFlags, WindowPos},
};

#[derive(Clone, Copy, PartialEq)]
struct RenderKey {
    decoration: Decoration,
    pixels: (u32, u32),
    tick: u64,
    padding: u32,
    hovered: bool,
}

pub(super) struct Overlay {
    pub canvas: WindowCanvas,
    visible: bool,
    key: Option<RenderKey>,
    hovered: bool,
    padding: u32,
    position: Option<(i32, i32)>,
}

impl Overlay {
    pub fn new(video: &VideoSubsystem, title: &str) -> Result<Self, String> {
        let window = video
            .window(title, 96, 80)
            .set_flags(
                WindowFlags::BORDERLESS
                    | WindowFlags::TRANSPARENT
                    | WindowFlags::ALWAYS_ON_TOP
                    | WindowFlags::UTILITY
                    | WindowFlags::HIGH_PIXEL_DENSITY
                    | WindowFlags::HIDDEN,
            )
            .build()
            .map_err(|e| e.to_string())?;
        let mut canvas = sdl3::render::create_renderer(window, None).map_err(|e| e.to_string())?;
        canvas.set_draw_color(Color::RGBA(0, 0, 0, 0));
        Ok(Self {
            canvas,
            visible: false,
            key: None,
            position: None,
            padding: 0,
            hovered: false,
        })
    }
    pub fn id(&self) -> u32 {
        self.canvas.window().id()
    }
    pub fn invalidate(&mut self) {
        self.key = None;
    }
    pub fn show(
        &mut self,
        kind: Decoration,
        size: (u32, u32),
        position: (f32, f32),
        tick: u64,
    ) -> Result<(), String> {
        self.show_padded(kind, size, position, tick, 0, false)
    }
    pub fn show_item(
        &mut self,
        kind: Decoration,
        size: (u32, u32),
        position: (f32, f32),
        tick: u64,
        interactive: bool,
    ) -> Result<(), String> {
        let pointer = crate::native::mouse_position();
        let padding = hit_area::ITEM_PADDING as f32;
        let hovered = interactive
            && pointer.0 >= position.0 - padding
            && pointer.1 >= position.1 - padding
            && pointer.0 < position.0 + size.0 as f32 + padding
            && pointer.1 < position.1 + size.1 as f32 + padding;
        self.show_padded(kind, size, position, tick, hit_area::ITEM_PADDING, hovered)
    }
    pub fn hovered(&self) -> bool {
        self.hovered
    }
    pub fn art_point(&self, point: (f32, f32)) -> (f32, f32) {
        (point.0 - self.padding as f32, point.1 - self.padding as f32)
    }
    fn show_padded(
        &mut self,
        kind: Decoration,
        size: (u32, u32),
        position: (f32, f32),
        tick: u64,
        padding: u32,
        hovered: bool,
    ) -> Result<(), String> {
        let size = (size.0 + padding * 2, size.1 + padding * 2);
        let position = (position.0 - padding as f32, position.1 - padding as f32);
        self.padding = padding;
        self.hovered = hovered;
        if self.canvas.window().size() != size {
            self.canvas
                .window_mut()
                .set_size(size.0, size.1)
                .map_err(|e| e.to_string())?;
            self.key = None;
        }
        let position = (position.0.round() as i32, position.1.round() as i32);
        if self.position != Some(position) {
            self.canvas.window_mut().set_position(
                WindowPos::Positioned(position.0),
                WindowPos::Positioned(position.1),
            );
            self.position = Some(position);
        }
        let pixels = self.canvas.window().size_in_pixels();
        let key = RenderKey {
            decoration: kind,
            pixels,
            tick,
            padding,
            hovered,
        };
        if self.key != Some(key) {
            let mut image = hit_area::frame(kind, size, pixels, padding, tick)?;
            if hovered {
                hit_area::highlight(&mut image, size);
            }
            {
                let surface = Surface::from_data(
                    image.data_mut(),
                    pixels.0,
                    pixels.1,
                    pixels.0 * 4,
                    PixelFormat::RGBA32,
                )
                .map_err(|e| e.to_string())?;
                self.canvas
                    .window()
                    .set_shape(surface)
                    .map_err(|e| e.to_string())?;
            }
            let creator = self.canvas.texture_creator();
            let mut texture = creator
                .create_texture_streaming(PixelFormat::RGBA32, pixels.0, pixels.1)
                .map_err(|e| e.to_string())?;
            texture.set_blend_mode(BlendMode::None);
            texture
                .update(None, image.data(), pixels.0 as usize * 4)
                .map_err(|e| e.to_string())?;
            self.canvas.clear();
            self.canvas
                .copy(&texture, None, None)
                .map_err(|e| e.to_string())?;
            self.canvas.present();
            self.key = Some(key);
        }
        if !self.visible {
            self.canvas.window_mut().show();
            self.visible = true;
        }
        Ok(())
    }
}
