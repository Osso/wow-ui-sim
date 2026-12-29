//! The markup that `CopyToClipboard(text, true)` removes (clean-room 426).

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
    let mut result = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(first) = rest.chars().next() {
        let plain = first.len_utf8();
        let (length, copied) = read_code(rest).unwrap_or((plain, &rest[..plain]));
        result.push_str(copied);
        rest = &rest[length..];
    }
    result
}

/// The length of the code at the start of `text`, and the text it leaves.
fn read_code(text: &str) -> Option<(usize, &str)> {
    if let Some((code, copied)) = SHORT_CODES.iter().find(|(code, _)| text.starts_with(code)) {
        return Some((code.len(), *copied));
    }
    color_code_length(text)
        .or_else(|| span_length(text, "|H", "|h"))
        .or_else(|| span_length(text, "|T", "|t"))
        .map(|length| (length, ""))
}

/// The length from `open` through `close`; `None` without a `close`.
fn span_length(text: &str, open: &str, close: &str) -> Option<usize> {
    let inside = text.strip_prefix(open)?.find(close)?;
    Some(open.len() + inside + close.len())
}
