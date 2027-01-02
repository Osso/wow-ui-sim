//! The string width and height a FontString keeps between two measurements (answers 286
//! and 288).

use super::Frame;
use crate::render::font::{LineRule, line_height};

/// The screen a string size was measured on: canvas pixels per unit, and the
/// width and height of the window in pixels.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TextScreen {
    pub px_per_unit: f32,
    pub window: (f32, f32),
}

/// A measured width or height and what it was measured with.
#[derive(Debug, Clone, Copy)]
pub struct StoredStringExtent {
    extent: f64,
    /// Screen pixels per frame unit.
    px_per_unit: f64,
    /// The size of the loaded font in whole pixels.
    face: f32,
    window: (f32, f32),
}

impl StoredStringExtent {
    fn new(frame: &Frame, screen: TextScreen, extent: f64) -> Option<Self> {
        let px_per_unit = f64::from(screen.px_per_unit) * f64::from(frame.effective_scale);
        let loaded = frame.loaded_font_size.unwrap_or(frame.font_size);
        let size = f64::from(loaded) * frame.text_scale * px_per_unit;
        let rule = LineRule::Pixel { px_per_unit: 1.0 };
        Some(Self {
            extent,
            px_per_unit,
            face: line_height(size as f32, rule)?,
            window: screen.window,
        })
    }

    /// The kept extent in the present units of `frame`. Another face size or window
    /// needs a new measurement; the same face at another scale does not.
    fn read(self, frame: &Frame, screen: TextScreen) -> Option<f64> {
        let now = Self::new(frame, screen, self.extent)?;
        let same = self.face == now.face && self.window == now.window;
        same.then(|| self.extent * (self.px_per_unit / now.px_per_unit))
    }
}

impl Frame {
    /// Keep `height`, measured now on `screen`.
    pub fn store_string_height(&mut self, screen: TextScreen, height: f64) {
        self.string_height = StoredStringExtent::new(self, screen, height);
    }

    pub fn stored_string_height(&self, screen: TextScreen) -> Option<f64> {
        self.string_height?.read(self, screen)
    }

    /// Keep `width`, measured now on `screen`.
    pub fn store_string_width(&mut self, screen: TextScreen, width: f64) {
        self.string_width = StoredStringExtent::new(self, screen, width);
    }

    pub fn stored_string_width(&self, screen: TextScreen) -> Option<f64> {
        self.string_width?.read(self, screen)
    }

    /// The next read measures the text again.
    pub fn clear_string_size(&mut self) {
        self.string_height = None;
        self.string_width = None;
    }
}
