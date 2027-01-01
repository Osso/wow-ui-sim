/// The count of letters before the next line break. A soft wrap is none.
pub fn line_break<'a>(mut letters: impl Iterator<Item = &'a char>) -> Option<usize> {
    letters.position(|&letter| letter == '\n')
}

/// Backward to the start of a word. INFERRED: space divides words; the exact bounds are UNKNOWN.
pub fn letters_to_word<'a>(letters: impl Iterator<Item = &'a char> + Clone) -> usize {
    let spaces = letters.clone().take_while(|c| c.is_whitespace()).count();
    let word = letters.skip(spaces).take_while(|c| !c.is_whitespace());
    spaces + word.count()
}

/// Forward to the start of the next word, INFERRED as above.
pub fn letters_past_word(letters: &[char]) -> usize {
    let word = letters.iter().take_while(|c| !c.is_whitespace()).count();
    let spaces = letters[word..].iter().take_while(|c| c.is_whitespace());
    word + spaces.count()
}
