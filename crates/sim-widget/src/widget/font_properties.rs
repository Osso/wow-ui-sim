//! Font property groups that text can own instead of inheriting.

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
    /// The style group of both justifications and the indent of a SimpleHTML text type.
    pub const JUSTIFICATION: Self = Self(1 << 1 | 1 << 2 | 1 << 6);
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
