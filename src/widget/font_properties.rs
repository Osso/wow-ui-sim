//! Font property groups that a frame with text can own instead of inheriting.

use super::{Frame, WidgetType};
use crate::render::font::LineRule;

/// A set of font property groups.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FontProperties(u8);

impl FontProperties {
    /// Font file, height and flags.
    pub const FONT: Self = Self(1 << 0);
    pub const JUSTIFY_H: Self = Self(1 << 1);
    pub const JUSTIFY_V: Self = Self(1 << 2);
    pub const TEXT_COLOR: Self = Self(1 << 3);
    /// Shadow colour and offset share one group.
    pub const SHADOW: Self = Self(1 << 4);
    pub const SPACING: Self = Self(1 << 5);
    pub const INDENTED_WORD_WRAP: Self = Self(1 << 6);
    pub const ALL: Self = Self(0x7f);

    pub fn contains(self, group: Self) -> bool {
        self.0 & group.0 == group.0
    }

    pub fn insert(&mut self, group: Self) {
        self.0 |= group.0;
    }

    pub fn complement(self) -> Self {
        Self(Self::ALL.0 & !self.0)
    }
}

impl Frame {
    /// The line rule that measures the text of this frame, for a size in units
    /// of `px_per_unit` screen pixels.
    pub fn line_rule(&self, px_per_unit: f32) -> LineRule {
        let face_ratio = self
            .loaded_font_size
            .map_or(1.0, |loaded| f64::from(loaded) / f64::from(self.font_size));
        if self.font_string_smooth_scaling {
            LineRule::Smooth {
                px_per_unit,
                face_ratio,
                drawn: false,
            }
        } else if self.font_string_exact_line_height {
            LineRule::Exact {
                px_per_unit,
                face_ratio,
            }
        } else {
            LineRule::Pixel { px_per_unit }
        }
    }

    /// The line rule that draws the text of this frame. Only smooth scaling
    /// stops its rounding: a changed `SetTextHeight` value makes the measured
    /// line exact and leaves the drawn one on whole pixels (answer 289).
    pub fn drawn_line_rule(&self, px_per_unit: f32) -> LineRule {
        match self.line_rule(px_per_unit) {
            LineRule::Exact { face_ratio, .. } => LineRule::Scaled {
                px_per_unit,
                face_ratio,
            },
            LineRule::Smooth { face_ratio, .. } => LineRule::Smooth {
                px_per_unit,
                face_ratio,
                drawn: true,
            },
            rule => rule,
        }
    }

    /// Whether a font of `size` is another face than the loaded one. After a
    /// changed `SetTextHeight` value the size of the text is not that of its face.
    pub fn loads_font_size(&self, size: f32) -> bool {
        self.font_size != size || self.loaded_font_size.is_some()
    }

    /// Load a font of `size`.
    pub fn load_font_size(&mut self, size: f32) {
        self.font_size = size;
        self.loaded_font_size = None;
    }

    /// A changed `SetTextHeight` value: the loaded face stays (answer 288).
    pub fn scale_text_to_height(&mut self, height: f32) {
        let loaded = self.font_size;
        self.loaded_font_size.get_or_insert(loaded);
        self.font_size = height;
        self.font_string_exact_line_height = true;
    }

    /// `SetSmoothScaling` and XML `smoothScaling`. Only `true` changes the line
    /// rule: `false` does not turn the pixel rounding on again (answer 211).
    pub fn set_smooth_scaling(&mut self, enabled: bool) {
        self.font_string_smooth_scaling = enabled;
        self.font_string_exact_line_height |= enabled;
    }

    /// [`Self::line_rule`] for a size that is measured in frame units before
    /// the text scale, on a screen of `ppu` pixels per unit.
    pub fn measured_line_rule(&self, ppu: f32) -> LineRule {
        self.line_rule(ppu * self.effective_scale * self.text_scale as f32)
    }

    /// The spacing this widget stores for a given `spacing`. A FontString stores
    /// 0 for a negative one, also from its Font object, which keeps the negative
    /// value itself (answer 277 a).
    pub fn stored_line_spacing(&self, spacing: f32) -> f32 {
        match self.widget_type {
            WidgetType::FontString => spacing.max(0.0),
            _ => spacing,
        }
    }

    /// The line spacing in the units of measurement, which the text scale
    /// multiplies afterwards: the text scale does not apply to the spacing
    /// (answer 213).
    pub fn spacing_before_text_scale(&self) -> f32 {
        self.text_line_spacing / (self.text_scale as f32).max(f32::MIN_POSITIVE)
    }

    /// Record a direct setter call: the linked Font no longer supplies `group`.
    /// A message frame has one style group for both justifications, which
    /// `SetJustifyH` ends (VERIFIED for Retail and Mists MessageFrame).
    /// INFERRED: `SetJustifyV` ends it too.
    pub fn own_font_property(&mut self, group: FontProperties) {
        let justify = group == FontProperties::JUSTIFY_H || group == FontProperties::JUSTIFY_V;
        match self.widget_type {
            WidgetType::FontString | WidgetType::EditBox => {
                self.explicit_font_properties.insert(group);
            }
            WidgetType::MessageFrame if justify => {
                self.explicit_font_properties
                    .insert(FontProperties::JUSTIFY_H);
                self.explicit_font_properties
                    .insert(FontProperties::JUSTIFY_V);
            }
            _ => {}
        }
    }
}
