//! The steps between the letters of a text, the one place that shapes text for
//! measuring, drawing and the caret (docs/specs/fontstring-letter-steps.md).

use crate::font::{FontPixels, LineRule, WowFontSystem, font_pixels, line_height, line_metrics};
use crate::render::inline_markup::{IconMetrics, WindowShape};
use crate::render::known_shapes::LettersKey;
use crate::widget::TextOutline;
use cosmic_text::skrifa::raw::{FontRef, TableProvider, tables::kern::SubtableKind};
use cosmic_text::skrifa::{GlyphId, MetadataProvider, instance::LocationRef, instance::Size};
use cosmic_text::{
    Attrs, AttrsList, AttrsOwned, Buffer, BufferLine, CacheKeyFlags, FeatureTag, FontFeatures,
    LayoutRun, LineEnding, LineIter, Metrics, Shaping, Wrap, fontdb,
};
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::rc::Rc;

/// The font a text is shaped in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TextFace<'a> {
    /// WoW font path (e.g. `Fonts\\FRIZQT__.TTF`), or the default font.
    pub path: Option<&'a str>,
    pub size: f32,
    pub outline: TextOutline,
    /// [`shadow_room`] of the text.
    pub shadow_room: u32,
    pub rule: LineRule,
    /// The window the text is drawn in, for the size of inline icons.
    pub window: WindowShape,
}

/// The face pixels that a shadow at `SetShadowOffset(x, y)` takes before a line:
/// a positive `x`, rounded up. Its color and `y` do not matter (answer 444).
pub fn shadow_room((x, _): (f32, f32)) -> u32 {
    x.max(0.0).ceil() as u32
}

impl Hash for TextFace<'_> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        let look = (self.outline, self.shadow_room, self.rule, self.window);
        (self.path, self.size.to_bits(), look).hash(state);
    }
}

// Only a face with a finite, positive size is shaped and compared as a key.
impl Eq for TextFace<'_> {}

impl TextFace<'_> {
    /// The face with another path, which can live longer than the path of `self`.
    pub(crate) fn with_path<'a>(&self, path: Option<&'a str>) -> TextFace<'a> {
        let Self {
            path: _,
            size,
            outline,
            shadow_room,
            rule,
            window,
        } = *self;
        TextFace {
            path,
            size,
            outline,
            shadow_room,
            rule,
            window,
        }
    }

    /// What sizes inline icons in this font, in the units of the size.
    pub(crate) fn icon_metrics(&self) -> IconMetrics {
        IconMetrics {
            line_height: line_height(self.size, self.rule).unwrap_or(self.size),
            font_height: self.size,
            window: self.window,
        }
    }

    /// The room of the outline and the shadow before the first letter, in the
    /// units of the size (answers 214 and 444).
    pub(crate) fn line_start(&self) -> f32 {
        let Some(pixels) = font_pixels(self.size, self.rule) else {
            return 0.0;
        };
        let room = outline_pad(self.outline) as f32 + self.shadow_room as f32;
        room * pixels.drawn / pixels.face / self.rule.px_per_unit()
    }
}

/// How [`WowFontSystem::shape_text`] breaks lines.
#[derive(Clone, Copy)]
pub(crate) struct ShapeLimits {
    pub(crate) wrap: Wrap,
    pub(crate) width: Option<f32>,
    pub(crate) height: Option<f32>,
}

impl PartialEq for ShapeLimits {
    fn eq(&self, other: &Self) -> bool {
        self.wrap == other.wrap && self.size_bits() == other.size_bits()
    }
}

impl Eq for ShapeLimits {}

impl Hash for ShapeLimits {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::mem::discriminant(&self.wrap).hash(state);
        self.size_bits().hash(state);
    }
}

impl ShapeLimits {
    fn size_bits(&self) -> [Option<u32>; 2] {
        [self.width, self.height].map(|size| size.map(f32::to_bits))
    }

    /// Lines that end at `width`, or only at their newlines without one.
    pub(crate) fn wrapped(width: Option<f32>) -> Self {
        Self {
            wrap: Wrap::WordOrGlyph,
            width,
            height: None,
        }
    }
}

/// The pixels an outline adds before the first letter and after the last one.
fn outline_pad(outline: TextOutline) -> i64 {
    match outline {
        TextOutline::None => 0,
        TextOutline::Outline => 2,
        TextOutline::ThickOutline => 4,
    }
}

/// What the step of a letter depends on besides the letter and its neighbour.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct StepKey {
    font: fontdb::ID,
    /// Pixels of the face, a whole number.
    face: i64,
    drawn_bits: u32,
    whole_steps: bool,
    outline: TextOutline,
}

impl StepKey {
    fn new(font: fontdb::ID, pixels: FontPixels, face: &TextFace<'_>) -> Self {
        let measured = matches!(
            face.rule,
            LineRule::Exact { .. } | LineRule::Smooth { drawn: false, .. }
        );
        Self {
            font,
            face: pixels.face as i64,
            drawn_bits: pixels.drawn.to_bits(),
            whole_steps: !measured,
            outline: face.outline,
        }
    }

    /// A step of whole face pixels in the drawn size (answer 289).
    fn drawn_step(&self, face_step: i64) -> f32 {
        let step = face_step as f32 * f32::from_bits(self.drawn_bits) / self.face as f32;
        if self.whole_steps {
            (step + 0.5).floor()
        } else {
            step
        }
    }
}

/// The letter spacing, in em, that turns the advance of a letter into its
/// native step. The second letter is the next one of the paragraph.
#[derive(Default)]
pub(crate) struct LetterSteps {
    spacings: HashMap<StepKey, HashMap<(char, Option<char>), f32>>,
}

impl LetterSteps {
    /// The attributes of each letter of `line`, which `after` follows.
    fn line_attributes(
        &mut self,
        db: &fontdb::Database,
        key: StepKey,
        (line, after): (&str, Option<char>),
        attrs: &Attrs<'_>,
    ) -> AttrsList {
        let spacings = self.spacings.entry(key).or_default();
        let mut list = AttrsList::new(attrs);
        for (start, letter) in line.char_indices() {
            let end = start + letter.len_utf8();
            let next = line[end..].chars().next().or(after);
            let spacing = *spacings
                .entry((letter, next))
                .or_insert_with(|| letter_spacing(db, key, letter, next));
            list.add_span(start..end, &attrs.clone().letter_spacing(spacing));
        }
        list
    }
}

/// Zero for a letter the face does not have: it keeps the advance of the font
/// that draws it.
fn letter_spacing(db: &fontdb::Database, key: StepKey, letter: char, next: Option<char>) -> f32 {
    db.with_face_data(key.font, |data, index| {
        let font = FontRef::from_index(data, index).ok()?;
        FaceLetters::new(&font, key)?.spacing(letter, next)
    })
    .flatten()
    .unwrap_or(0.0)
}

/// The drawn width of a laid out line of `buffer`. A space at a break does not count, nor
/// does one that ends the text past the wrap limit (answer 291). cosmic-text
/// counts both, the first one before a word that is itself broken.
pub(crate) fn line_width(run: &LayoutRun<'_>, buffer: &Buffer) -> f32 {
    let end = run.glyphs.iter().map(|glyph| glyph.end).max();
    let ends_paragraph = end.is_none_or(|end| end == run.text.len());
    let limit = buffer.size().0.filter(|_| buffer.wrap() != Wrap::None);
    if ends_paragraph && limit.is_none_or(|limit| run.line_w <= limit) {
        return run.line_w;
    }
    let letters = run.glyphs.iter().rev();
    let spaces = letters.take_while(|glyph| &run.text[glyph.start..glyph.end] == " ");
    run.line_w - spaces.map(|glyph| glyph.w).sum::<f32>()
}

/// The letters that the client gives a width without a picture (answer 304).
fn is_white_space(letter: char) -> bool {
    matches!(
        letter,
        ' ' | '\u{a0}' | '\u{1680}' | '\u{2000}'
            ..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}'
    )
}

struct FaceLetters<'a> {
    font: &'a FontRef<'a>,
    key: StepKey,
    units_per_em: i64,
}

impl<'a> FaceLetters<'a> {
    fn new(font: &'a FontRef<'a>, key: StepKey) -> Option<Self> {
        let units_per_em = i64::from(font.head().ok()?.units_per_em());
        (units_per_em > 0).then_some(Self {
            font,
            key,
            units_per_em,
        })
    }

    fn spacing(&self, letter: char, next: Option<char>) -> Option<f32> {
        let glyph = self.font.charmap().map(letter)?;
        let advance = i64::from(self.font.hmtx().ok()?.advance(glyph)?);
        let step = match next {
            Some(next) => self.step(advance, self.kerning(glyph, next)),
            None => self
                .end_width(glyph, letter)
                .unwrap_or_else(|| self.step(advance, 0)),
        };
        let size = f32::from_bits(self.key.drawn_bits);
        Some(self.key.drawn_step(step) / size - advance as f32 / self.units_per_em as f32)
    }

    /// The whole pixels from a letter to the next one: the advance in 1/64
    /// pixel, cut and one more, and the negative kerning, rounded up once
    /// (answers 214 and 291).
    fn step(&self, advance: i64, kerning: i64) -> i64 {
        let sixty_fourths =
            (advance * self.key.face * 64 + self.units_per_em / 2) / self.units_per_em;
        let thick = i64::from(self.key.outline == TextOutline::ThickOutline);
        let closer = -kerning.min(0) * self.key.face / self.units_per_em;
        sixty_fourths / 64 + 1 + thick - closer
    }

    /// The pair value of the `kern` table in font units.
    fn kerning(&self, glyph: GlyphId, next: char) -> i64 {
        let Some(next) = self.font.charmap().map(next) else {
            return 0;
        };
        let Ok(kern) = self.font.kern() else {
            return 0;
        };
        let pairs = kern.subtables().flatten().filter(|table| {
            table.is_horizontal() && !table.is_cross_stream() && !table.is_state_machine()
        });
        let values = pairs.filter_map(|table| match table.kind().ok()? {
            SubtableKind::Format0(table) => table.kerning(glyph, next),
            SubtableKind::Format2(table) => table.kerning(glyph, next),
            _ => None,
        });
        values.map(i64::from).sum()
    }

    /// The width of the last letter of a paragraph, or of one before an icon:
    /// its bitmap, the pad of the outline and the bearing (answers 214 and
    /// 291). A white space without a picture has a quarter of the face as its
    /// bitmap (answer 304). None for another letter without a picture: INFERRED,
    /// it keeps its step.
    fn end_width(&self, glyph: GlyphId, letter: char) -> Option<i64> {
        let units = self
            .font
            .glyph_metrics(Size::unscaled(), LocationRef::default());
        let pad = outline_pad(self.key.outline);
        let ink = units
            .bounds(glyph)
            .filter(|bounds| bounds.x_max > bounds.x_min);
        let Some(bounds) = ink else {
            let bearing = self.outline_pixels(units.left_side_bearing(glyph).unwrap_or(0.0));
            let picture = (self.key.face + 3) / 4;
            return is_white_space(letter).then_some(picture + pad + bearing.ceil() as i64);
        };
        let [left, right] = [bounds.x_min, bounds.x_max].map(|x| self.outline_pixels(x));
        let bitmap = right.ceil() - left.floor();
        Some((bitmap + left.ceil()) as i64 + pad)
    }

    /// A position of an outline in pixels, as FreeType scales it: a 16.16 scale,
    /// then one rounding to 1/64 pixel. A value that is rounded before can come
    /// out 1/64 higher, and then a whole pixel wider.
    fn outline_pixels(&self, units: f32) -> f64 {
        let units = units as i64;
        let scale = (((self.key.face * 64) << 16) + self.units_per_em / 2) / self.units_per_em;
        let sixty_fourths = units.signum() * ((units.abs() * scale + 0x8000) >> 16);
        sixty_fourths as f64 / 64.0
    }
}

impl WowFontSystem {
    /// Shape a render request with the same word/glyph breaks as text measurement.
    pub fn shape_wrapped_text(
        &mut self,
        text: &str,
        face: &TextFace<'_>,
        width: Option<f32>,
        height: f32,
    ) -> Option<Rc<Buffer>> {
        let limits = ShapeLimits {
            height: Some(height),
            ..ShapeLimits::wrapped(width)
        };
        self.shape_text((text, None), face, limits)
    }

    /// Shape `text` with the native steps. `after` is the letter that follows
    /// it on its last line; without one that line ends with the width of its
    /// last letter. None without a positive size. The same arguments give the
    /// same buffer, so a caller that changes it needs its own copy.
    pub(crate) fn shape_text(
        &mut self,
        text: (&str, Option<char>),
        face: &TextFace<'_>,
        limits: ShapeLimits,
    ) -> Option<Rc<Buffer>> {
        let pixels = font_pixels(face.size, face.rule)?;
        let key = LettersKey::new(text, face);
        if let Some(shape) = self.known_shapes.get(&key, limits) {
            return Some(shape);
        }
        let lines = match self.known_shapes.unbroken_lines(&key) {
            Some(lines) => lines,
            None => {
                let attrs = letter_attributes(self.attrs_owned(face.path));
                self.text_lines(text, &attrs, (face, pixels))
            }
        };
        let shape = Rc::new(self.break_lines(lines, (face, pixels), limits)?);
        self.known_shapes.insert(key, limits, shape.clone());
        Some(shape)
    }

    /// Lay `lines` out within `limits`; shapes the letters of new lines.
    fn break_lines(
        &mut self,
        lines: Vec<BufferLine>,
        (face, pixels): (&TextFace<'_>, FontPixels),
        limits: ShapeLimits,
    ) -> Option<Buffer> {
        let line_height = line_metrics(face.size, 0.0, face.rule)?.height;
        let size = pixels.drawn / face.rule.px_per_unit();
        let mut buffer = Buffer::new_empty(Metrics::new(size, line_height));
        buffer.set_wrap(&mut self.font_system, limits.wrap);
        buffer.set_size(&mut self.font_system, limits.width, limits.height);
        buffer.lines = lines;
        buffer.shape_until_scroll(&mut self.font_system, true);
        Some(buffer)
    }

    /// The lines of `text` as `Buffer::set_text` splits them, with a spacing for
    /// each letter. `set_text` would shape them once without it.
    fn text_lines(
        &mut self,
        (text, after): (&str, Option<char>),
        attrs: &AttrsOwned,
        (face, pixels): (&TextFace<'_>, FontPixels),
    ) -> Vec<BufferLine> {
        let attrs = attrs.as_attrs();
        let key = self
            .face_id(&attrs)
            .map(|font| StepKey::new(font, pixels, face));
        let db = self.font_system.db();
        let steps = &mut self.letter_steps;
        let mut line = |text: &str, ending: LineEnding| {
            let after = after.filter(|_| ending == LineEnding::None);
            let list = match key {
                Some(key) => steps.line_attributes(db, key, (text, after), &attrs),
                None => AttrsList::new(&attrs),
            };
            BufferLine::new(text, ending, list, Shaping::Advanced)
        };
        let mut lines: Vec<_> = LineIter::new(text)
            .map(|(range, ending)| line(&text[range], ending))
            .collect();
        if lines
            .last()
            .is_none_or(|line| line.ending() != LineEnding::None)
        {
            lines.push(line("", LineEnding::None));
        }
        lines
    }
}

/// `attrs` without what the client does not do: it loads glyphs without hinting
/// (answer 213) and draws one glyph for each letter. The steps hold the kerning.
fn letter_attributes(attrs: AttrsOwned) -> AttrsOwned {
    let mut features = FontFeatures::new();
    features
        .disable(FeatureTag::KERNING)
        .disable(FeatureTag::STANDARD_LIGATURES)
        .disable(FeatureTag::CONTEXTUAL_LIGATURES)
        .disable(FeatureTag::CONTEXTUAL_ALTERNATES);
    let attrs = attrs.as_attrs();
    let flags = attrs.cache_key_flags | CacheKeyFlags::DISABLE_HINTING;
    AttrsOwned::new(&attrs.cache_key_flags(flags).font_features(features))
}

#[cfg(test)]
#[path = "letter_steps_tests.rs"]
mod tests;
