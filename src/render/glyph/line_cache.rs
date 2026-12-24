//! The drawn text of a FontString, cut once per text and limits.

use super::GlyphAtlas;
use crate::font::WowFontSystem;
use crate::render::single_line::{DrawnLine, Line, drawn_line};
use std::hash::{Hash, Hasher};
use std::sync::Arc;

/// The key: text, font, font size and the limits.
fn line_key(line: &Line<'_>) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    (line.text, line.font, line.font_size.to_bits()).hash(&mut hasher);
    (line.width.map(f32::to_bits), line.lines).hash(&mut hasher);
    (line.word_wrap, line.non_space_wrap, line.indent.to_bits()).hash(&mut hasher);
    hasher.finish()
}

impl GlyphAtlas {
    /// [`drawn_line`], cached as long as the text is drawn.
    pub fn drawn_line(&mut self, fonts: &mut WowFontSystem, line: &Line<'_>) -> Arc<DrawnLine> {
        let generation = self.shape_cache_generation;
        let entry = self
            .line_cache
            .entry(line_key(line))
            .or_insert_with(|| (Arc::new(drawn_line(fonts, line)), generation));
        entry.1 = generation;
        entry.0.clone()
    }
}
