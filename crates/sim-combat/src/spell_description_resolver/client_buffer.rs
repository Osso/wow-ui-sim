//! The client writes a description into a buffer with a fixed size and drops the bytes behind it. Each caller has its
//! own size. VERIFIED on Forever, Retail, PTR and Mists (answer 382), INFERRED on Wrath, Era and Anniversary.
//!
//! The client cuts the text of `$@spelldesc` and `$@spellaura` at 2,047 bytes before it adds it. No size here is
//! larger, so that cut does not change a result.

/// `C_Spell.GetSpellDescription`: 1,024 bytes with the end byte.
pub const API_BYTES: usize = 1023;
/// The description row of a spell tooltip: 2,048 bytes with the end byte.
pub const TOOLTIP_BYTES: usize = 2047;

/// The first `size` bytes. The cut can be inside a character or a colour code; the client does not repair it.
pub fn cut(text: &str, size: usize) -> &[u8] {
    &text.as_bytes()[..text.len().min(size)]
}

/// As [`cut`], in two parts: the whole characters, and the first bytes of the character that the cut breaks.
pub fn cut_characters(text: &str, size: usize) -> (&str, &[u8]) {
    let characters = &text[..text.floor_char_boundary(size)];
    (characters, &cut(text, size)[characters.len()..])
}

#[cfg(test)]
mod tests;
