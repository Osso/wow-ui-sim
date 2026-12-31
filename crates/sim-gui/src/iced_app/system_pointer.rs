//! Gives the pointer of the game to the window system, so that it moves without a redraw.
use std::cell::{Cell, RefCell};

use iced::mouse;
use iced_winit::pointer::{Picture, set_picture};
use image::{ImageBuffer, Rgba, imageops};
use wow_ui_sim::lua_api::{CursorPicture, cursor_picture};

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
    /// None hides the pointer.
    look: Option<CursorPicture>,
    interaction: mouse::Interaction,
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
    pub(super) fn game_pointer(&self) -> mouse::Interaction {
        let look = self.pointer_look();
        let mut shown = self.system_pointer.shown.borrow_mut();
        if let Some(shown) = shown.as_ref().filter(|shown| shown.look == look) {
            return shown.interaction;
        }
        let interaction = self.show_look(look.as_ref());
        *shown = Some(Shown { look, interaction });
        interaction
    }

    fn pointer_look(&self) -> Option<CursorPicture> {
        // macOS takes the size of a pointer in points, the other systems in physical pixels.
        let display_scale = if cfg!(target_os = "macos") {
            1.0
        } else {
            self.system_pointer.window_scale.get()
        };
        cursor_picture(&self.env.borrow().state().borrow(), display_scale)
    }

    /// `Hidden` shows the picture. Without the files of the game the pointer of the system stays,
    /// because the user cannot work without a pointer.
    fn show_look(&self, look: Option<&CursorPicture>) -> mouse::Interaction {
        let picture = match look {
            Some(look) => match self.load_picture(look) {
                Some(picture) => Some(picture),
                None => return mouse::Interaction::default(),
            },
            None => None,
        };
        set_picture(picture);
        mouse::Interaction::Hidden
    }

    fn load_picture(&self, look: &CursorPicture) -> Option<Picture> {
        let mut textures = self.texture_manager.borrow_mut();
        let mut loaded = Vec::with_capacity(look.paths.len());
        for path in &look.paths {
            let texture = load_texture_or_crop(&mut textures, path);
            if texture.is_none() {
                wow_ui_sim::logging::eprintln_elapsed(&format!("[pointer] no picture {path}"));
            }
            loaded.push(texture?);
        }
        Some(compose(&loaded, look.size))
    }
}

/// Puts the textures, the lowest first, into one picture. A pixel that is not clear replaces the
/// one below it, also when it is partly clear.
fn compose(textures: &[GpuTextureData], size: u32) -> Picture {
    let mut canvas = Pixels::new(size, size);
    for texture in textures {
        let filter = imageops::FilterType::Triangle;
        let scaled = imageops::resize(&premultiplied(texture), size, size, filter);
        for (under, over) in canvas.pixels_mut().zip(scaled.pixels()) {
            if over[3] > 0.0 {
                *under = *over;
            }
        }
    }
    Picture {
        rgba: straight_bytes(&canvas),
        width: size as u16,
        height: size as u16,
        hot_spot: (0, 0),
    }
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
