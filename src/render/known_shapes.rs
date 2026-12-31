//! The texts that were shaped, so the same text is not shaped again.

use crate::render::letter_steps::{ShapeLimits, TextFace};
use cosmic_text::{Buffer, BufferLine};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;

/// The most shapes that are kept.
const MAX_SHAPES: usize = 2048;
/// The most bytes of text that are kept. A shaped letter needs some hundred bytes.
const MAX_BYTES: usize = 64 * 1024;

/// The arguments of `WowFontSystem::shape_text` that select the letters and
/// their steps: all but the limits, which only break the lines.
#[derive(PartialEq, Eq, Hash)]
pub(crate) struct LettersKey {
    text: String,
    after: Option<char>,
    path: Option<String>,
    /// The face without its path, which it only borrows.
    face: TextFace<'static>,
}

impl LettersKey {
    pub(crate) fn new((text, after): (&str, Option<char>), face: &TextFace<'_>) -> Self {
        Self {
            text: text.to_owned(),
            after,
            path: face.path.map(str::to_owned),
            face: face.with_path(None),
        }
    }
}

#[derive(Default)]
pub(crate) struct KnownShapes {
    /// The shapes of each text, the oldest first.
    shapes: HashMap<Rc<LettersKey>, Vec<(ShapeLimits, Rc<Buffer>)>>,
    /// The text of each shape, the oldest first.
    order: VecDeque<Rc<LettersKey>>,
    /// The bytes of text in `order`.
    bytes: usize,
}

impl KnownShapes {
    pub(crate) fn get(&self, key: &LettersKey, limits: ShapeLimits) -> Option<Rc<Buffer>> {
        let shapes = self.shapes.get(key)?;
        let (_, shape) = shapes.iter().find(|(known, _)| *known == limits)?;
        Some(shape.clone())
    }

    /// The lines of a text that was shaped with other limits: their letters
    /// are shaped, their line breaks are not set.
    pub(crate) fn unbroken_lines(&self, key: &LettersKey) -> Option<Vec<BufferLine>> {
        let (_, shape) = self.shapes.get(key)?.last()?;
        let mut lines = shape.lines.clone();
        for line in &mut lines {
            line.reset_layout();
        }
        Some(lines)
    }

    /// Keep a shape that `get` does not have. Forgets the oldest ones when it
    /// is full, and no more than needed: to free all at once takes long.
    pub(crate) fn insert(&mut self, key: LettersKey, limits: ShapeLimits, shape: Rc<Buffer>) {
        let bytes = key.text.len();
        if bytes > MAX_BYTES {
            return;
        }
        while self.order.len() == MAX_SHAPES || self.bytes + bytes > MAX_BYTES {
            self.forget_oldest();
        }
        let key = Rc::new(key);
        self.bytes += bytes;
        self.order.push_back(key.clone());
        self.shapes.entry(key).or_default().push((limits, shape));
    }

    fn forget_oldest(&mut self) {
        let Some(key) = self.order.pop_front() else {
            return;
        };
        self.bytes -= key.text.len();
        if let Some(shapes) = self.shapes.get_mut(&key) {
            shapes.remove(0);
            if shapes.is_empty() {
                self.shapes.remove(&key);
            }
        }
    }

    /// Shape again: a path can name another font.
    pub(crate) fn clear(&mut self) {
        *self = Self::default();
    }
}

#[cfg(test)]
#[path = "known_shapes_tests.rs"]
mod tests;
