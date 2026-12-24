//! Font property groups that a frame with text can own instead of inheriting.

use super::{Frame, WidgetType};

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
    /// Record a direct setter call: the linked Font no longer supplies `group`.
    /// A message frame has one style group for both justifications, which
    /// `SetJustifyH` ends (VERIFIED for Retail and Mists MessageFrame).
    /// INFERRED: `SetJustifyV` ends it too.
    pub fn own_font_property(&mut self, group: FontProperties) {
        let justify = group == FontProperties::JUSTIFY_H || group == FontProperties::JUSTIFY_V;
        match self.widget_type {
            WidgetType::FontString => self.explicit_font_properties.insert(group),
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
