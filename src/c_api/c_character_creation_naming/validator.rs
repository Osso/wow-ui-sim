//! The client's text checks of a character name, in native order (clean-room
//! answer 278). The first failure wins. The letter ranges are INFERRED.

use crate::client_profile::{ACTIVE, ClientProfile};
use std::collections::HashMap;

/// A data list that holds a name. The client cannot know this from the text,
/// and the simulator has no copy of the lists, so the host supplies it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameListMatch {
    Profane,
    Reserved,
}

/// Which name is checked. The joined Forever name has no three-letter check and
/// double length limits. A guild name has up to 24 letters of any script, and INFERRED: one
/// space between two words.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Subject {
    Part,
    Joined,
    Guild,
}

/// The permitted-script mask is 0, so every script is permitted.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Script {
    Latin,
    Cyrillic,
    Hangul,
    Han,
}

impl Script {
    fn of(letter: char) -> Option<Self> {
        match letter {
            'A'..='Z' | 'a'..='z' | 'À'..='Ö' | 'Ø'..='ö' | 'ø'..='ÿ' | 'Œ' | 'œ' | 'Ÿ' => {
                Some(Self::Latin)
            }
            'А'..='я' | 'Ё' | 'ё' => Some(Self::Cyrillic),
            '가'..='힣' => Some(Self::Hangul),
            '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' => Some(Self::Han),
            _ if is_bopomofo(letter) => Some(Self::Han),
            _ => None,
        }
    }

    fn minimum_length(self) -> usize {
        let single_letter_names =
            ACTIVE == ClientProfile::WowForever && matches!(self, Self::Hangul | Self::Han);
        if single_letter_names { 1 } else { 2 }
    }

    fn maximum_length(self, subject: Subject) -> usize {
        let part = match self {
            Self::Latin | Self::Cyrillic => 12,
            Self::Hangul => 8,
            Self::Han => 6,
        };
        match subject {
            Subject::Part => part,
            Subject::Joined => 2 * part,
            Subject::Guild => 24,
        }
    }
}

/// The decoded name, or the global string key that rejects it.
pub(super) fn check_name<'a>(
    bytes: &'a [u8],
    subject: Subject,
    listed: &HashMap<String, NameListMatch>,
) -> Result<&'a str, &'static str> {
    let name = std::str::from_utf8(bytes).map_err(|_| "CHAR_NAME_FAILURE")?;
    let letters: Vec<char> = name.chars().collect();
    let first = *letters.first().ok_or("CHAR_NAME_NO_NAME")?;
    if subject == Subject::Guild {
        check_spaces(&letters)?;
    }
    let script = Script::of(first).ok_or("CHAR_NAME_INVALID_CHARACTER")?;
    for index in 0..letters.len() {
        check_letter(&letters, index, script, subject)?;
    }
    if letters.len() < script.minimum_length() {
        return Err("CHAR_NAME_TOO_SHORT");
    }
    check_lists(name, listed)?;
    if letters.len() > script.maximum_length(subject) {
        return Err("CHAR_NAME_TOO_LONG");
    }
    Ok(name)
}

/// Forever's joined name: no separator, first letter upper case, rest lower.
pub(super) fn joined_name(name: &str, surname: &str) -> String {
    let mut letters = name.chars().chain(surname.chars());
    let first = letters.next().into_iter().flat_map(char::to_uppercase);
    first.chain(letters.flat_map(char::to_lowercase)).collect()
}

fn check_spaces(letters: &[char]) -> Result<(), &'static str> {
    if letters.first() == Some(&' ') || letters.last() == Some(&' ') {
        return Err("CHAR_NAME_INVALID_SPACE");
    }
    let has_double_space = letters.windows(2).any(|pair| pair == [' ', ' ']);
    if has_double_space {
        return Err("CHAR_NAME_CONSECUTIVE_SPACES");
    }
    Ok(())
}

fn check_letter(
    letters: &[char],
    index: usize,
    script: Script,
    subject: Subject,
) -> Result<(), &'static str> {
    let letter = letters[index];
    if subject == Subject::Guild && letter == ' ' {
        return Ok(());
    }
    match Script::of(letter) {
        Some(found) if found == script => {}
        Some(_) => return Err("CHAR_NAME_MIXED_LANGUAGES"),
        None => return Err("CHAR_NAME_INVALID_CHARACTER"),
    }
    if subject != Subject::Joined && ends_three_equal_letters(&letters[..=index]) {
        return Err("CHAR_NAME_THREE_CONSECUTIVE");
    }
    match script {
        Script::Cyrillic => check_silent_sign(letters, index),
        Script::Han if is_bopomofo(letter) => Err("CHAR_NAME_INVALID_CHARACTER"),
        _ => Ok(()),
    }
}

fn ends_three_equal_letters(letters: &[char]) -> bool {
    let same = |left: char, right: char| left.to_lowercase().eq(right.to_lowercase());
    matches!(letters, [.., first, second, third] if same(*first, *second) && same(*second, *third))
}

fn check_silent_sign(letters: &[char], index: usize) -> Result<(), &'static str> {
    let letter = letters[index];
    if !is_silent_sign(letter) {
        return Ok(());
    }
    let hard_at_end = index + 1 == letters.len() && matches!(letter, 'ъ' | 'Ъ');
    if index == 0 || hard_at_end {
        return Err("CHAR_NAME_RUSSIAN_SILENT_CHARACTER_AT_BEGINNING_OR_END");
    }
    if is_silent_sign(letters[index - 1]) {
        return Err("CHAR_NAME_RUSSIAN_CONSECUTIVE_SILENT_CHARACTERS");
    }
    Ok(())
}

fn is_silent_sign(letter: char) -> bool {
    matches!(letter, 'ь' | 'Ь' | 'ъ' | 'Ъ')
}

fn is_bopomofo(letter: char) -> bool {
    matches!(letter, '\u{3105}'..='\u{312F}' | '\u{31A0}'..='\u{31BF}')
}

fn check_lists(name: &str, listed: &HashMap<String, NameListMatch>) -> Result<(), &'static str> {
    match listed.get(name) {
        Some(NameListMatch::Profane) => Err("CHAR_NAME_PROFANE"),
        Some(NameListMatch::Reserved) => Err("CHAR_NAME_RESERVED"),
        None => Ok(()),
    }
}
