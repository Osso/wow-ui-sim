//! Normalize visible text and optional inline paint with the same escape scan.

use std::iter::Peekable;
use std::str::Chars;

use crate::{consume_escape, consume_plural_escape};

#[derive(Clone, Copy)]
pub struct InlineColorChange {
    pub scalar_position: usize,
    pub rgba: Option<[u8; 4]>,
}

pub fn strip_markup_with_colors(text: &str) -> (String, Vec<InlineColorChange>) {
    let mut paint = InlinePaint::default();
    let visible = strip_markup(text, Some(&mut paint));
    (visible, paint.changes)
}

pub(crate) fn strip_markup(text: &str, mut paint: Option<&mut InlinePaint>) -> String {
    let mut result = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        let start = result.len();
        if ch == '|' {
            if let Some(paint) = paint.as_deref_mut() {
                paint.read_color_change(&chars);
            }
            if !consume_plural_escape(&mut chars, &mut result)
                && !consume_escape(&mut chars, &mut result)
            {
                result.push(ch);
            }
        } else {
            result.push(ch);
        }
        if let Some(paint) = paint.as_deref_mut() {
            paint.position += result[start..].chars().count();
        }
    }
    result
}

#[derive(Default)]
pub(crate) struct InlinePaint {
    position: usize,
    colors: Vec<Option<[u8; 4]>>,
    changes: Vec<InlineColorChange>,
}

impl InlinePaint {
    /// Strip `raw` and split it where its color changes. Colors still open at
    /// the end carry over to the next call.
    pub(crate) fn colored_spans(&mut self, raw: &str) -> Vec<(String, Option<[u8; 4]>)> {
        let mut color = self.colors.last().copied().flatten();
        self.position = 0;
        self.changes.clear();
        let visible = strip_markup(raw, Some(self));
        let mut spans = Vec::new();
        let mut chars = visible.chars();
        let mut taken = 0;
        for change in &self.changes {
            let span: String = chars
                .by_ref()
                .take(change.scalar_position - taken)
                .collect();
            taken = change.scalar_position;
            if !span.is_empty() {
                spans.push((span, color));
            }
            color = change.rgba;
        }
        let rest: String = chars.collect();
        if !rest.is_empty() {
            spans.push((rest, color));
        }
        spans
    }

    fn read_color_change(&mut self, chars: &Peekable<Chars<'_>>) {
        let mut code = chars.clone();
        match code.next() {
            Some('c') => self.colors.push(read_argb(code)),
            Some('r') => {
                self.colors.pop();
            }
            _ => return,
        }
        self.changes.push(InlineColorChange {
            scalar_position: self.position,
            rgba: self.colors.last().copied().flatten(),
        });
    }
}

fn read_argb(mut digits: impl Iterator<Item = char>) -> Option<[u8; 4]> {
    let mut byte = || {
        let high = digits.next()?.to_digit(16)?;
        let low = digits.next()?.to_digit(16)?;
        Some(((high << 4) | low) as u8)
    };
    let alpha = byte()?;
    Some([byte()?, byte()?, byte()?, alpha])
}
