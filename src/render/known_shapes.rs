//! The texts that were shaped, so the same text is not shaped again.

use crate::render::letter_steps::{ShapeLimits, TextFace};
use cosmic_text::Buffer;
use std::collections::HashMap;
use std::rc::Rc;

/// The most texts that are kept.
const MAX_TEXTS: usize = 2048;
/// The most bytes of text that are kept. A shaped letter needs some hundred bytes.
const MAX_BYTES: usize = 64 * 1024;

/// All arguments of `WowFontSystem::shape_text`.
#[derive(PartialEq, Eq, Hash)]
pub(crate) struct ShapeKey {
    text: String,
    after: Option<char>,
    path: Option<String>,
    /// The face without its path, which it only borrows.
    face: TextFace<'static>,
    limits: ShapeLimits,
}

impl ShapeKey {
    pub(crate) fn new(
        (text, after): (&str, Option<char>),
        face: &TextFace<'_>,
        limits: ShapeLimits,
    ) -> Self {
        Self {
            text: text.to_owned(),
            after,
            path: face.path.map(str::to_owned),
            face: face.with_path(None),
            limits,
        }
    }
}

#[derive(Default)]
pub(crate) struct KnownShapes {
    shapes: HashMap<ShapeKey, Rc<Buffer>>,
    /// The bytes of text in `shapes`.
    bytes: usize,
}

impl KnownShapes {
    pub(crate) fn get(&self, key: &ShapeKey) -> Option<Rc<Buffer>> {
        self.shapes.get(key).cloned()
    }

    /// Keep the shape of a text that `get` does not have. Forgets all others
    /// when it is full.
    pub(crate) fn insert(&mut self, key: ShapeKey, shape: Rc<Buffer>) {
        let bytes = key.text.len();
        if bytes > MAX_BYTES {
            return;
        }
        if self.shapes.len() == MAX_TEXTS || self.bytes + bytes > MAX_BYTES {
            self.clear();
        }
        self.bytes += bytes;
        self.shapes.insert(key, shape);
    }

    /// Shape again: a path can name another font.
    pub(crate) fn clear(&mut self) {
        self.shapes.clear();
        self.bytes = 0;
    }
}

#[cfg(test)]
#[path = "known_shapes_tests.rs"]
mod tests;
