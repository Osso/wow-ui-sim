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
