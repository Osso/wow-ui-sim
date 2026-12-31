//! A picture as the system pointer. This module is not in the published `iced_winit`.
//!
//! The picture replaces the hidden pointer: a widget that asks for
//! [`mouse::Interaction::Hidden`] shows it while one is set.
use std::sync::{Arc, Mutex, PoisonError};

use winit::event_loop::ActiveEventLoop;
use winit::window::{BadImage, CursorIcon, CustomCursor};

use crate::conversion;
use crate::core::mouse;

/// The picture of the pointer, in physical pixels (on macOS in points).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Picture {
    /// The pixels as RGBA with straight alpha.
    pub rgba: Vec<u8>,
    /// The width of the picture.
    pub width: u16,
    /// The height of the picture.
    pub height: u16,
    /// The pixel that points.
    pub hot_spot: (u16, u16),
}

static PICTURE: Mutex<Option<Arc<Picture>>> = Mutex::new(None);

/// Sets the picture that replaces the hidden pointer; `None` hides the pointer.
///
/// A window takes it with its next event or redraw.
pub fn set_picture(picture: Option<Picture>) {
    *PICTURE.lock().unwrap_or_else(PoisonError::into_inner) = picture.map(Arc::new);
}

/// What a window shows as its pointer.
#[derive(Debug, Clone)]
pub(crate) enum Pointer {
    Icon(CursorIcon),
    Picture(Arc<Picture>),
    Hidden,
}

impl Pointer {
    pub(crate) fn of(interaction: mouse::Interaction) -> Self {
        match conversion::mouse_interaction(interaction) {
            Some(icon) => Self::Icon(icon),
            None => PICTURE
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .clone()
                .map_or(Self::Hidden, Self::Picture),
        }
    }

    pub(crate) fn show(self, event_loop: &ActiveEventLoop, window: &winit::window::Window) {
        match self {
            Self::Icon(icon) => window.set_cursor(icon),
            Self::Picture(picture) => match create(event_loop, &picture) {
                Ok(cursor) => window.set_cursor(cursor),
                Err(error) => {
                    log::error!("Pointer picture: {error}");
                    return;
                }
            },
            Self::Hidden => {
                window.set_cursor_visible(false);
                return;
            }
        }
        window.set_cursor_visible(true);
    }
}

impl PartialEq for Pointer {
    fn eq(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Icon(a), Self::Icon(b)) => a == b,
            (Self::Picture(a), Self::Picture(b)) => Arc::ptr_eq(a, b),
            (Self::Hidden, Self::Hidden) => true,
            _ => false,
        }
    }
}

fn create(event_loop: &ActiveEventLoop, picture: &Picture) -> Result<CustomCursor, BadImage> {
    let mut rgba = picture.rgba.clone();
    if needs_premultiplied_alpha(event_loop) {
        premultiply(&mut rgba);
    }
    let (x, y) = picture.hot_spot;
    let source = CustomCursor::from_rgba(rgba, picture.width, picture.height, x, y)?;
    Ok(event_loop.create_custom_cursor(source))
}

/// Xcursor takes premultiplied pixels, and winit 0.30 gives it the pixels as they are. For the
/// other systems winit converts the alpha itself.
#[cfg(all(target_os = "linux", feature = "x11"))]
fn needs_premultiplied_alpha(event_loop: &ActiveEventLoop) -> bool {
    use winit::platform::x11::ActiveEventLoopExtX11;
    event_loop.is_x11()
}

#[cfg(not(all(target_os = "linux", feature = "x11")))]
fn needs_premultiplied_alpha(_event_loop: &ActiveEventLoop) -> bool {
    false
}

fn premultiply(rgba: &mut [u8]) {
    for pixel in rgba.chunks_exact_mut(4) {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel[..3] {
            *channel = (u16::from(*channel) * alpha / 255) as u8;
        }
    }
}
