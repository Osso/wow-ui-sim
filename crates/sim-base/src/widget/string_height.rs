//! The string height a FontString keeps between two measurements (answers 286
//! and 288).

use super::Frame;
use crate::render::font::{LineRule, line_height};

/// The screen a string height was measured on: canvas pixels per unit, and the
/// width and height of the window in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextScreen {
    pub px_per_unit: f32,
    pub window: (f32, f32),
}

/// A measured height and what it was measured with.
#[derive(Debug, Clone, Copy)]
pub struct StoredStringHeight {
    height: f64,
    /// Screen pixels per frame unit.
    px_per_unit: f64,
    /// The size of the loaded font in whole pixels.
    face: f32,
    window: (f32, f32),
}

impl StoredStringHeight {
    fn new(frame: &Frame, screen: TextScreen, height: f64) -> Option<Self> {
        let px_per_unit = f64::from(screen.px_per_unit) * f64::from(frame.effective_scale);
        let loaded = frame.loaded_font_size.unwrap_or(frame.font_size);
        let size = f64::from(loaded) * frame.text_scale * px_per_unit;
        let rule = LineRule::Pixel { px_per_unit: 1.0 };
        Some(Self {
            height,
            px_per_unit,
            face: line_height(size as f32, rule)?,
            window: screen.window,
        })
    }
}

impl Frame {
    /// Keep `height`, measured now on `screen`.
    pub fn store_string_height(&mut self, screen: TextScreen, height: f64) {
        self.string_height = StoredStringHeight::new(self, screen, height);
    }

    /// The kept height in the present frame units. Another face size or window
    /// needs a new measurement; the same face at another scale does not.
    pub fn stored_string_height(&self, screen: TextScreen) -> Option<f64> {
        let stored = self.string_height?;
        let now = StoredStringHeight::new(self, screen, stored.height)?;
        let same = stored.face == now.face && stored.window == now.window;
        same.then(|| stored.height * (stored.px_per_unit / now.px_per_unit))
    }

    /// The next read measures the text again.
    pub fn clear_string_height(&mut self) {
        self.string_height = None;
    }
}
