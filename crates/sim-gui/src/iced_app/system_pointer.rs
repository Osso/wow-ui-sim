//! Gives the pointer of the game to the window system, so that it moves without a redraw.
use std::cell::{Cell, RefCell};

use iced::{Rectangle, mouse};
use iced_winit::pointer::{Picture, set_picture};
use image::{ImageBuffer, Rgba, imageops};
use wow_ui_sim::lua_api::{CursorLayer, cursor_layers};

use super::app::App;
use crate::render::GpuTextureData;
use crate::render::shader::primitive::load_texture_or_crop;

/// Colors with premultiplied alpha, from 0 to 1.
type Pixels = ImageBuffer<Rgba<f32>, Vec<f32>>;

pub(crate) struct SystemPointer {
    /// Physical pixels of the window for one logical pixel.
    pub(crate) window_scale: Cell<f32>,
    shown: RefCell<Option<Shown>>,
}

/// What the window system has now.
struct Shown {
    look: Look,
    interaction: mouse::Interaction,
}

/// All that the picture depends on.
#[derive(Debug, Clone, PartialEq)]
struct Look {
    layers: Vec<CursorLayer>,
    /// Pixels of the pointer for one pixel of the game display.
    scale: f32,
}

impl SystemPointer {
    pub(crate) fn new() -> Self {
        Self {
            window_scale: Cell::new(1.0),
            shown: RefCell::new(None),
        }
    }
}

impl App {
    /// The pointer over the game. Only a changed look makes a new picture, not a move.
    pub(super) fn game_pointer(&self, bounds: Rectangle) -> mouse::Interaction {
        let look = self.pointer_look(bounds);
        let mut shown = self.system_pointer.shown.borrow_mut();
        if let Some(shown) = shown.as_ref().filter(|shown| shown.look == look) {
            return shown.interaction;
        }
        let interaction = self.show_look(&look);
        *shown = Some(Shown { look, interaction });
        interaction
    }

    fn pointer_look(&self, bounds: Rectangle) -> Look {
        let canvas_scale = self
            .fixed_canvas_size()
            .map_or(1.0, |scene| bounds.width / scene.width);
        // macOS takes the size of a pointer in points, the other systems in physical pixels.
        let window_scale = if cfg!(target_os = "macos") {
            1.0
        } else {
            self.system_pointer.window_scale.get()
        };
        Look {
            layers: cursor_layers(&self.env.borrow().state().borrow()),
            scale: canvas_scale * window_scale,
        }
    }

    /// `Hidden` shows the picture. Without the files of the game the pointer of the system stays,
    /// because the user cannot work without a pointer.
    fn show_look(&self, look: &Look) -> mouse::Interaction {
        let mut textures = self.texture_manager.borrow_mut();
        let mut loaded = Vec::with_capacity(look.layers.len());
        for layer in &look.layers {
            let Some(texture) = load_texture_or_crop(&mut textures, &layer.path) else {
                wow_ui_sim::logging::eprintln_elapsed(&format!(
                    "[pointer] no picture {}",
                    layer.path
                ));
                return mouse::Interaction::default();
            };
            loaded.push((layer, texture));
        }
        set_picture(compose(&loaded, look.scale));
        mouse::Interaction::Hidden
    }
}

/// Puts the layers into one picture. None for no layers.
fn compose(layers: &[(&CursorLayer, GpuTextureData)], scale: f32) -> Option<Picture> {
    let left = layers
        .iter()
        .map(|(layer, _)| layer.left)
        .reduce(f32::min)?;
    let top = layers.iter().map(|(layer, _)| layer.top).reduce(f32::min)?;
    let placed: Vec<_> = layers
        .iter()
        .map(|(layer, texture)| {
            let place = |offset: f32| (offset * scale).round() as u32;
            let size = place(layer.size).max(1);
            let pixels = imageops::resize(
                &premultiplied(texture),
                size,
                size,
                imageops::FilterType::Triangle,
            );
            (place(layer.left - left), place(layer.top - top), pixels)
        })
        .collect();
    let width = placed.iter().map(|(x, _, image)| x + image.width()).max()?;
    let height = placed
        .iter()
        .map(|(_, y, image)| y + image.height())
        .max()?;

    let mut canvas = Pixels::new(width, height);
    for (x, y, image) in &placed {
        for (image_x, image_y, over) in image.enumerate_pixels() {
            let under = canvas.get_pixel_mut(x + image_x, y + image_y);
            let rest = 1.0 - over[3];
            *under = Rgba(std::array::from_fn(|i| over[i] + under[i] * rest));
        }
    }
    Some(Picture {
        rgba: straight_bytes(&canvas),
        width: u16::try_from(width).ok()?,
        height: u16::try_from(height).ok()?,
        hot_spot: (
            (-left * scale).round() as u16,
            (-top * scale).round() as u16,
        ),
    })
}

fn premultiplied(texture: &GpuTextureData) -> Pixels {
    Pixels::from_fn(texture.width, texture.height, |x, y| {
        let start = (y * texture.width + x) as usize * 4;
        let channel = |i: usize| f32::from(texture.rgba[start + i]) / 255.0;
        let alpha = channel(3);
        Rgba([
            channel(0) * alpha,
            channel(1) * alpha,
            channel(2) * alpha,
            alpha,
        ])
    })
}

fn straight_bytes(pixels: &Pixels) -> Vec<u8> {
    let byte = |value: f32| (value * 255.0).round() as u8;
    pixels
        .pixels()
        .flat_map(|&Rgba([red, green, blue, alpha])| {
            let straight = |color: f32| if alpha > 0.0 { color / alpha } else { 0.0 };
            [
                byte(straight(red)),
                byte(straight(green)),
                byte(straight(blue)),
                byte(alpha),
            ]
        })
        .collect()
}

#[cfg(test)]
#[path = "system_pointer_tests.rs"]
mod tests;
