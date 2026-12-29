//! Normalize visible text and optional inline paint with the same escape scan.
//!
//! [`read_color_token`] is the one reader of `|c` and `|r` escapes. FontStrings,
//! the renderer, tooltip lines and the plain-text strip all use it.

use std::iter::Peekable;
use std::str::Chars;

use sim_data_profile::global_color_rows::{
    CLIENT_HAS_COLOR_ROWS, QUALITY_COLOR_TAGS, global_color_word,
};

use crate::consume_escape;

/// Packed override word of each item quality 0..=8, as the override provider
/// gives it for `|cnIQ<n>:`.
pub type QualityOverrides = [Option<u32>; 9];

/// One color escape.
pub enum ColorToken {
    /// `|cAARRGGBB` as RGB; `None` for a `|cn` name that does not end. The client
    /// reads AA and drops it (VERIFIED, clean room answer 334): the alpha of the text applies.
    Literal(Option<[u8; 3]>),
    /// `|cnNAME:`. The caller resolves the name, or rejects the escape.
    Named(String),
    /// `|r`.
    Reset,
}

/// What the name of a `|cn` escape refers to.
pub enum NamedColor<'a> {
    Row(&'a str),
    Quality(u8),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InlineColorChange {
    pub scalar_position: usize,
    pub rgb: Option<[u8; 3]>,
}

/// The bytes of a color, without its alpha.
pub fn color_bytes([r, g, b, _]: [f32; 4]) -> [u8; 3] {
    [r, g, b].map(|value| (value * f32::from(u8::MAX)).round() as u8)
}

/// Read the color escape at the start of `code`, the characters after a `|`.
/// Returns the number of characters it takes. `C`, `N` and `R` read as the small
/// letters; other escapes have a different meaning in capitals (answer 371).
pub fn read_color_token(mut code: impl Iterator<Item = char>) -> Option<(usize, ColorToken)> {
    match code.next()? {
        'r' | 'R' => Some((1, ColorToken::Reset)),
        'c' | 'C' => match code.next()? {
            'n' | 'N' => Some(read_named_token(code)),
            first => read_literal_token(std::iter::once(first).chain(code)),
        },
        _ => None,
    }
}

/// [`read_color_token`] for the escape at the start of `text`, with its length
/// in bytes.
pub fn read_color_escape(text: &str) -> Option<(usize, ColorToken)> {
    let code = text.strip_prefix('|')?;
    let (taken, token) = read_color_token(code.chars())?;
    let length = code
        .char_indices()
        .nth(taken)
        .map_or(code.len(), |(index, _)| index);
    Some(('|'.len_utf8() + length, token))
}

/// The part after `|cn`. A name ends at its colon and cannot hold a `|`: a code
/// with no colon costs the code only, and gives no color.
fn read_named_token(code: impl Iterator<Item = char>) -> (usize, ColorToken) {
    let mut name = String::new();
    for ch in code {
        match ch {
            ':' => return (name.chars().count() + 3, ColorToken::Named(name)),
            '|' => break,
            _ => name.push(ch),
        }
    }
    (name.chars().count() + 2, ColorToken::Literal(None))
}

/// The part after `|c`: eight hexadecimal digits. Other characters reject the
/// escape, which then stays as text (answer 371; INFERRED for the drawn text).
fn read_literal_token(mut code: impl Iterator<Item = char>) -> Option<(usize, ColorToken)> {
    let mut word = 0u32;
    for _ in 0..8 {
        word = (word << 4) | code.next()?.to_digit(16)?;
    }
    Some((9, ColorToken::Literal(Some(rgb_from_word(word)))))
}

/// `IQ<n>` names an item quality; every other name is a GlobalColor row. `None`
/// for an `IQ` name with no usable quality, which rejects the escape.
///
/// VERIFIED (answer 178, Retail and Mists): a nonempty suffix, converted in
/// decimal with the end ignored, and the low byte of the result at most 8.
pub fn read_named_color(name: &str) -> Option<NamedColor<'_>> {
    let Some(suffix) = name.strip_prefix("IQ") else {
        return Some(NamedColor::Row(name));
    };
    if suffix.is_empty() {
        return None;
    }
    let quality = read_decimal_prefix(suffix).to_le_bytes()[0];
    (usize::from(quality) < QUALITY_COLOR_TAGS.len()).then_some(NamedColor::Quality(quality))
}

/// `strtol` in base 10 with a 32-bit `long`: leading space, a sign, digits.
fn read_decimal_prefix(text: &str) -> i32 {
    let text = text.trim_start_matches(|ch: char| ch.is_ascii_whitespace() || ch == '\u{b}');
    let negative = text.starts_with('-');
    let digits = text.strip_prefix(['+', '-']).unwrap_or(text);
    digits
        .chars()
        .map_while(|ch| ch.to_digit(10))
        .fold(0i32, |value, digit| {
            let value = value.saturating_mul(10);
            if negative {
                value.saturating_sub(digit as i32)
            } else {
                value.saturating_add(digit as i32)
            }
        })
}

fn rgb_from_word(word: u32) -> [u8; 3] {
    let [_alpha, red, green, blue] = word.to_be_bytes();
    [red, green, blue]
}

/// Color of a `|cn` name at glyph build. `None` rejects the escape, which then
/// stays as text. `Some(None)` takes the escape and gives no color.
fn client_named_color(name: &str, overrides: &QualityOverrides) -> Option<Option<[u8; 3]>> {
    // UNKNOWN for Wrath 3.3.5a: no evidence for `|cn`. Its text loses the escape.
    if !CLIENT_HAS_COLOR_ROWS {
        return Some(None);
    }
    let word = match read_named_color(name)? {
        NamedColor::Row(name) => global_color_word(name),
        NamedColor::Quality(quality) => {
            let quality = usize::from(quality);
            overrides[quality].or_else(|| global_color_word(QUALITY_COLOR_TAGS[quality]))
        }
    };
    word.map(|word| Some(rgb_from_word(word)))
}

pub fn strip_markup_with_colors(
    text: &str,
    overrides: &QualityOverrides,
) -> (String, Vec<InlineColorChange>) {
    let mut paint = InlinePaint::default();
    let visible = strip_markup(text, overrides, Some(&mut paint));
    (visible, paint.changes)
}

pub(crate) fn strip_markup(
    text: &str,
    overrides: &QualityOverrides,
    mut paint: Option<&mut InlinePaint>,
) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        let start = result.len();
        if ch == '\r' {
            // VERIFIED (clean room answer 378, c): CR LF, CR, LF and `|n` are each one break.
            chars.next_if_eq(&'\n');
            result.push('\n');
        } else if ch != '|' {
            result.push(ch);
        } else if let Some((taken, step)) = read_paint_step(&chars, overrides) {
            chars.nth(taken - 1);
            if let Some(paint) = paint.as_deref_mut() {
                paint.apply(step);
            }
        } else if !consume_escape(&mut chars, &mut result) {
            result.push(ch);
        }
        if let Some(paint) = paint.as_deref_mut() {
            paint.position += result[start..].chars().count();
        }
    }
    result
}

enum PaintStep {
    Push(Option<[u8; 3]>),
    Pop,
}

/// The accepted color escape after a `|`.
fn read_paint_step(
    chars: &Peekable<Chars<'_>>,
    overrides: &QualityOverrides,
) -> Option<(usize, PaintStep)> {
    let (taken, token) = read_color_token(chars.clone())?;
    let step = match token {
        ColorToken::Literal(rgb) => PaintStep::Push(rgb),
        ColorToken::Named(name) => PaintStep::Push(client_named_color(&name, overrides)?),
        ColorToken::Reset => PaintStep::Pop,
    };
    Some((taken, step))
}

#[derive(Default)]
pub(crate) struct InlinePaint {
    position: usize,
    colors: Vec<Option<[u8; 3]>>,
    pub(crate) changes: Vec<InlineColorChange>,
}

impl InlinePaint {
    fn apply(&mut self, step: PaintStep) {
        match step {
            PaintStep::Push(rgb) => self.colors.push(rgb),
            PaintStep::Pop => {
                self.colors.pop();
            }
        }
        self.changes.push(InlineColorChange {
            scalar_position: self.position,
            rgb: self.colors.last().copied().flatten(),
        });
    }
}
