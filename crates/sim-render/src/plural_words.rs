//! The `|4singular:plural;` codes of a text (`docs/specs/plural-words.md`).

use std::borrow::Cow;

use crate::wow_markup::{ColorToken, read_color_escape};

/// `text` with the word of each `|4` code, as the client stores it.
pub fn choose_plural_words(text: &str) -> Cow<'_, str> {
    if !text.contains("|4") {
        return Cow::Borrowed(text);
    }
    Cow::Owned(PluralWords::default().choose(text))
}

/// `choose_plural_words` for an owned text: without a code, `text` itself comes back.
pub fn with_plural_words(text: String) -> String {
    if let Cow::Owned(chosen) = choose_plural_words(&text) {
        chosen
    } else {
        text
    }
}

/// Chooses the words in the pieces of one text, in reading order.
#[derive(Default)]
pub struct PluralWords {
    /// The last run of digits; 0 before the first one.
    number: i32,
}

impl PluralWords {
    pub fn choose(&mut self, text: &str) -> String {
        let mut chosen = String::with_capacity(text.len());
        let mut rest = text;
        while let Some(first) = rest.chars().next() {
            if let Some(code) = plural_code(rest) {
                let (word, after) = choose_form(code, self.number == 1);
                chosen.push_str(word);
                rest = after;
                continue;
            }
            let length = if first.is_ascii_digit() {
                self.read_number(rest)
            } else {
                copied_length(rest, first)
            };
            chosen.push_str(&rest[..length]);
            rest = &rest[length..];
        }
        chosen
    }

    /// Read the run of digits at the start of `text` and return its length.
    /// INFERRED: a run above 32 bits wraps.
    fn read_number(&mut self, text: &str) -> usize {
        let digits = text.bytes().take_while(u8::is_ascii_digit);
        let (length, number) = digits.fold((0, 0_i32), |(length, number), digit| {
            let number = number
                .wrapping_mul(10)
                .wrapping_add(i32::from(digit - b'0'));
            (length + 1, number)
        });
        self.number = number;
        length
    }
}

/// The part after `|4`. A digit there makes it plain text.
fn plural_code(text: &str) -> Option<&str> {
    text.strip_prefix("|4")
        .filter(|code| !code.starts_with(|next: char| next.is_ascii_digit()))
}

/// The bytes at the start of `text` that are copied without a look for digits or codes.
fn copied_length(text: &str, first: char) -> usize {
    if text.starts_with("||") {
        return 2;
    }
    color_code_length(text).unwrap_or(first.len_utf8())
}

/// The length of a complete color code: `|c` with 8 hex digits, or `|cnNAME:`.
pub(crate) fn color_code_length(text: &str) -> Option<usize> {
    let code = text
        .strip_prefix("|c")
        .or_else(|| text.strip_prefix("|C"))?;
    if code.starts_with(['n', 'N']) {
        return match read_color_escape(text)? {
            (length, ColorToken::Named(_)) => Some(length),
            _ => None,
        };
    }
    let color = code.as_bytes().get(..8)?;
    color.iter().all(u8::is_ascii_hexdigit).then_some(10)
}

/// The chosen form of the code, and the text after the code. The client does not test the
/// code: without its `;` the text after a `:` that ends the chosen form is lost.
fn choose_form(code: &str, singular: bool) -> (&str, &str) {
    let (first, end) = split_form(code);
    let (form, end) = match end {
        _ if singular => (first, end),
        Some((':', second)) => split_form(second),
        _ => ("", end),
    };
    let after = match end {
        Some((';', after)) => after,
        Some((_, forms)) => forms.split_once(';').map_or("", |(_, after)| after),
        None => "",
    };
    (form.trim_start_matches(' '), after)
}

/// A form, with the character that ends it and the text after that.
fn split_form(forms: &str) -> (&str, Option<(char, &str)>) {
    match forms.find([':', ';']) {
        Some(end) => {
            let mark = if forms[end..].starts_with(':') {
                ':'
            } else {
                ';'
            };
            (&forms[..end], Some((mark, &forms[end + 1..])))
        }
        None => (forms, None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_words(rows: &[(&str, &str)]) {
        for (raw, stored) in rows {
            assert_eq!(choose_plural_words(raw), *stored, "{raw}");
        }
    }

    /// Clean room answer 423, part B.
    #[test]
    fn the_last_run_of_digits_is_the_number() {
        assert_words(&[
            ("1.5 |4hour:hrs;", "1.5 hrs"),
            ("0.1 |4hour:hrs;", "0.1 hour"),
            ("1,000 |4day:days;", "1,000 days"),
            ("-1 |4day:days;", "-1 day"),
            ("0 |4day:days;", "0 days"),
            ("|4day:days;", "days"),
            ("1 task |4a:b;", "1 task a"),
            ("1|n|4a:b;", "1|na"),
            ("1 |4a:b; 5 |4c:d;", "1 a 5 d"),
            ("1 |4a:b; |4c:d;", "1 a c"),
            ("1 |4a5:b; |4c:d;", "1 a5 c"),
        ]);
    }

    /// Clean room answer 423, part B 2.
    #[test]
    fn only_complete_color_codes_hide_their_digits() {
        assert_words(&[
            ("3 |cffff1919|4day:days;", "3 |cffff1919days"),
            ("1 |cffff1919|4day:days;", "1 |cffff1919day"),
            ("1 |cnCOLOR_5:|4day:days;", "1 |cnCOLOR_5:day"),
            ("1 |cff19|4day:days;", "1 |cff19days"),
            (
                "1 |TInterface\\X:16|t |4day:days;",
                "1 |TInterface\\X:16|t days",
            ),
            ("5 |Hitem:1|hx|h |4day:days;", "5 |Hitem:1|hx|h day"),
        ]);
    }

    /// Clean room answer 423, part C.
    #[test]
    fn bad_codes_lose_the_text_that_the_client_loses() {
        assert_words(&[
            ("1 |4day; left", "1 day left"),
            ("2 |4day; left", "2  left"),
            ("1 |4day:days left", "1 day"),
            ("2 |4day:days left", "2 days left"),
            ("2 |4day:days:x left", "2 days"),
            ("1 |4day left", "1 day left"),
            ("2 |4day left", "2 "),
            ("1 |4:days;!", "1 !"),
            ("2 |4:days;!", "2 days!"),
            ("1 |4a:b:c;!", "1 a!"),
            ("2 |4a:b:c;!", "2 b!"),
            ("1 |4  day:  days;", "1 day"),
            ("2 |4  day:  days;", "2 days"),
            ("1 |45:b;", "1 |45:b;"),
        ]);
    }

    /// Clean room answer 423, part D.
    #[test]
    fn a_doubled_bar_hides_the_code_but_not_its_digit() {
        assert_words(&[
            ("1 ||4a:b;", "1 ||4a:b;"),
            ("1 ||4a:b; |4c:d;", "1 ||4a:b; d"),
            ("1 |||4a:b;", "1 ||a"),
        ]);
    }

    #[test]
    fn a_text_without_a_code_is_not_copied() {
        assert!(matches!(choose_plural_words("2 days"), Cow::Borrowed(_)));
        let text = String::from("2 days");
        let place = text.as_ptr();
        let shown = with_plural_words(text);
        assert_eq!(shown, "2 days");
        assert_eq!(shown.as_ptr(), place, "the text keeps its memory");
    }

    #[test]
    fn the_number_goes_on_to_the_next_piece() {
        let mut words = PluralWords::default();
        assert_eq!(words.choose("1"), "1");
        assert_eq!(words.choose(" |4day:days;"), " day");
    }
}
