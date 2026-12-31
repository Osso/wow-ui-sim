//! Reusable markup and GPU/canvas primitives, below runtime composition.
pub use sim_texture::{self as texture_data, logging};
mod clipboard_markup;
pub mod font;
pub mod inline_markup;
mod plural_words;
pub mod wow_markup;
pub use crate as render;
pub use clipboard_markup::{display_parts, strip_clipboard_markup, strip_display_markup};
pub use plural_words::{PluralWords, choose_plural_words, with_plural_words};
#[cfg(feature = "gui")]
pub use shader::{QuadBatch, QuadVertex, TextureRequest};
pub use sim_widget::{BlendMode, widget};
#[cfg(feature = "gui")]
pub mod shader;
#[cfg(feature = "gui")]
pub mod texture;

/// Strip WoW markup from text: textures (`|T...|t`), atlases (`|A...|a`),
/// colors (`|cXXXXXXXX`/`|r`), and hyperlinks (`|H...|h`/`|h`).
/// Preserves plain text content visible to the player: `||` is one bar. A rejected
/// color escape stays.
pub fn strip_wow_markup(text: &str) -> String {
    wow_markup::strip_markup(text, &Default::default(), None)
}

/// Letters an alpha gradient counts: each visible character, spaces included.
/// Markup and line breaks do not count (answer 447).
pub fn letter_count(text: &str) -> i32 {
    strip_wow_markup(text)
        .chars()
        .filter(|&character| character != '\n')
        .count() as i32
}

/// Try to consume a WoW escape sequence after `|`. Returns true if consumed.
fn consume_escape(chars: &mut std::iter::Peekable<std::str::Chars>, result: &mut String) -> bool {
    let Some(&next) = chars.peek() else {
        return false;
    };
    match next {
        'T' | 'A' => skip_delimited_span(chars, if next == 'T' { 't' } else { 'a' }),
        'H' => skip_delimited_span(chars, 'h'),
        'h' => {
            chars.next();
            true
        }
        'n' => {
            chars.next();
            result.push('\n');
            true
        }
        '|' => {
            chars.next();
            result.push('|');
            true
        }
        _ => false,
    }
}

/// Skip from current position to `|{end_marker}` (e.g. `|T...|t`).
fn skip_delimited_span(chars: &mut std::iter::Peekable<std::str::Chars>, end_marker: char) -> bool {
    chars.next(); // consume the opening letter
    while let Some(ch) = chars.next() {
        if ch == '|' && chars.peek() == Some(&end_marker) {
            chars.next();
            return true;
        }
    }
    true
}
