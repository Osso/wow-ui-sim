//! The markup that `CopyToClipboard(text, true)` (clean-room 426) and `GetDisplayText`
//! (clean-room 623) remove.

use crate::plural_words::color_code_length;

const SHORT_CODES: [(&str, &str); 7] = [
    ("||", "|"),
    ("|n", "\n"),
    ("\r\n", "\n"),
    ("\r", "\n"),
    ("|r", ""),
    ("|R", ""),
    ("|h", ""),
];

/// Remove colors, link data and textures. All other codes stay, also atlases, which
/// [`crate::strip_wow_markup`] removes.
pub fn strip_clipboard_markup(text: &str) -> String {
    replace_codes(text, read_clipboard_code)
}

/// The text without every code that the client knows; `||` and `|n` stay as they are. An
/// opener without its form is text, but its closer goes away: `|Aatlas:16:16|a` keeps
/// `|Aatlas:16:16`.
pub fn strip_display_markup(text: &str) -> String {
    replace_codes(text, read_display_code)
}

/// The codes and single characters of `text` in order. True for a part that
/// [`strip_display_markup`] keeps.
pub fn display_parts(text: &str) -> impl Iterator<Item = (&str, bool)> {
    let mut rest = text;
    std::iter::from_fn(move || {
        let plain = rest.chars().next()?.len_utf8();
        let (length, copied) = read_display_code(rest).unwrap_or((plain, &rest[..plain]));
        let (part, after) = rest.split_at(length);
        rest = after;
        Some((part, !copied.is_empty()))
    })
}

/// Replace each code by the text that `read` gives for it. `read` gives the length of the
/// code at the start of its argument, and the text it leaves.
fn replace_codes(text: &str, read: fn(&str) -> Option<(usize, &str)>) -> String {
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let plain = first.len_utf8();
        let (length, copied) = read(rest).unwrap_or((plain, &rest[..plain]));
        result.push_str(copied);
        rest = &rest[length..];
    }
    result
}

fn read_clipboard_code(text: &str) -> Option<(usize, &str)> {
    if let Some((code, copied)) = SHORT_CODES.iter().find(|(code, _)| text.starts_with(code)) {
        return Some((code.len(), *copied));
    }
    color_code_length(text)
        .or_else(|| span_length(text, "|H", "|h"))
        .or_else(|| span_length(text, "|T", "|t"))
        .map(|length| (length, ""))
}

/// `|W` and `|w` are INFERRED: answer 623 names every other code.
fn read_display_code(text: &str) -> Option<(usize, &str)> {
    let code = text.get(..2)?;
    match code {
        "||" | "|n" => Some((2, code)),
        "|r" | "|R" | "|h" | "|t" | "|a" | "|k" | "|W" | "|w" => Some((2, "")),
        _ => color_code_length(text)
            .or_else(|| span_length(text, "|H", "|h"))
            .or_else(|| closed_span_length(text, "|T", "|t", |_| true))
            .or_else(|| closed_span_length(text, "|A", "|a", |body| body.starts_with(':')))
            .or_else(|| closed_span_length(text, "|K", "|k", is_number))
            .map(|length| (length, "")),
    }
}

fn is_number(body: &str) -> bool {
    !body.is_empty() && body.bytes().all(|byte| byte.is_ascii_digit())
}

/// As [`span_length`], but the first bar after `open` must start `close`.
fn closed_span_length(
    text: &str,
    open: &str,
    close: &str,
    accepts: fn(&str) -> bool,
) -> Option<usize> {
    let (body, _) = text.strip_prefix(open)?.split_once('|')?;
    let length = open.len() + body.len();
    (accepts(body) && text[length..].starts_with(close)).then_some(length + close.len())
}

/// The length from `open` through `close`; `None` without a `close`.
fn span_length(text: &str, open: &str, close: &str) -> Option<usize> {
    let inside = text.strip_prefix(open)?.find(close)?;
    Some(open.len() + inside + close.len())
}
