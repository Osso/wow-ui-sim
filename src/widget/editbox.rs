//! EditBox presentation retained between dirty-state flushes.

use super::{Color, Frame, TextJustify, TextOutline};
use crate::render::editbox_layout::caret_on_adjacent_row;
use crate::render::font::{LineRule, line_metrics, shadow_room};

/// The color behind selected text before `SetHighlightColor` (answer 495).
pub const EDITBOX_HIGHLIGHT_COLOR: Color = Color {
    r: 96.0 / 255.0,
    g: 96.0 / 255.0,
    b: 96.0 / 255.0,
    a: 1.0,
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EditBoxLayoutSettings {
    pub font_size: f32,
    pub outline: TextOutline,
    pub shadow_room: u32,
    pub width: f32,
    pub height: f32,
    pub insets: (f32, f32, f32, f32),
    pub word_wrap: bool,
    pub justify_h: TextJustify,
    pub justify_v: TextJustify,
    pub spacing: f32,
    pub rule: LineRule,
    pub scale: f32,
    pub password: bool,
}

impl EditBoxLayoutSettings {
    fn from_frame(frame: &Frame, size: (f32, f32), ppu: f32) -> Self {
        let font_size = frame.font_size * frame.effective_scale;
        let rule = frame.drawn_line_rule(ppu);
        let spacing = frame.text_line_spacing * frame.effective_scale;
        let line = line_metrics(font_size, spacing, rule);
        Self {
            font_size,
            outline: frame.font_outline,
            shadow_room: shadow_room(frame.shadow_offset),
            width: size.0,
            height: size.1,
            insets: frame.editbox_text_insets,
            word_wrap: frame.editbox_multi_line && frame.word_wrap && !frame.width_is_text_auto,
            justify_h: frame.justify_h,
            justify_v: frame.justify_v,
            spacing: line.map_or(0.0, |line| line.spacing),
            rule,
            scale: frame.effective_scale,
            password: frame.editbox_password,
        }
    }

    /// Preserve the existing EditBox content padding used by the renderer.
    pub fn content_bounds(self) -> (f32, f32, f32, f32) {
        let (_, _, top, bottom) = self.insets;
        let (left, right) = side_padding(self.insets);
        (
            left,
            top,
            (self.width - left - right).max(0.0),
            (self.height - top - bottom).max(0.0),
        )
    }
}

/// The space left and right of the drawn text: the text insets, and 4 for an
/// inset that is not above 0.
fn side_padding((left, right, _, _): (f32, f32, f32, f32)) -> (f32, f32) {
    let padding = |inset| if inset > 0.0 { inset } else { 4.0 };
    (padding(left), padding(right))
}

/// The width of the drawn content of an EditBox of `width` frame units, in
/// frame units. The padding is in screen units, as [`content_bounds`] draws it.
///
/// [`content_bounds`]: EditBoxLayoutSettings::content_bounds
pub(crate) fn content_width(width: f32, insets: (f32, f32, f32, f32), scale: f32) -> f32 {
    let (left, right) = side_padding(insets);
    width - (left + right) / scale
}

#[derive(Debug)]
pub struct EditBoxLayoutInput {
    pub text: Option<String>,
    pub font: Option<String>,
    pub cursor: usize,
    pub settings: EditBoxLayoutSettings,
}

impl EditBoxLayoutInput {
    pub fn from_frame(frame: &Frame, size: (f32, f32), ppu: f32) -> Self {
        Self {
            text: editbox_display_text(frame),
            font: frame.font.clone(),
            cursor: editbox_display_cursor(frame),
            settings: EditBoxLayoutSettings::from_frame(frame, size, ppu),
        }
    }

    pub fn matches_frame(&self, frame: &Frame, size: (f32, f32), ppu: f32) -> bool {
        let same_text = self.text == editbox_display_text(frame);
        let same_font = self.font == frame.font;
        let same_cursor = self.cursor == editbox_display_cursor(frame);
        let same_settings = self.settings == EditBoxLayoutSettings::from_frame(frame, size, ppu);
        same_text && same_font && same_cursor && same_settings
    }

    pub fn storage_estimate_bytes(&self) -> usize {
        self.text.as_ref().map_or(0, String::capacity)
            + self.font.as_ref().map_or(0, String::capacity)
    }
}

#[derive(Debug, Default)]
pub struct EditBoxPresentation {
    pub input: Option<EditBoxLayoutInput>,
    pub shaped_text: Option<cosmic_text::Buffer>,
    /// Intrinsic multiline extent in unscaled frame units, only in a scroll subtree.
    pub(crate) scroll_content_height: Option<f32>,
    /// Frame-local x/y/width/height; y is negative below the frame's top edge.
    pub cursor_geometry: Option<(f32, f32, f32, f32)>,
    /// A changed cursor, a changed text or a new focus: the next pass sends `OnCursorChanged`,
    /// also at the same place.
    pub(crate) cursor_pending: bool,
}

impl EditBoxPresentation {
    pub fn storage_estimate_bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self
                .input
                .as_ref()
                .map_or(0, EditBoxLayoutInput::storage_estimate_bytes)
            + self.shaped_text.as_ref().map_or(0, |buffer| {
                buffer.lines.capacity() * std::mem::size_of::<cosmic_text::BufferLine>()
                    + buffer
                        .lines
                        .iter()
                        .map(|line| line.text().len())
                        .sum::<usize>()
            })
    }
}

/// The text that the box draws. A password box draws one star for each byte: VERIFIED for
/// Wrath, Retail, Forever and Mists (answer 620), INFERRED for the other clients.
fn editbox_display_text(frame: &Frame) -> Option<String> {
    frame.text.as_ref().map(|text| {
        if frame.editbox_password {
            "*".repeat(text.len())
        } else {
            text.clone()
        }
    })
}

fn editbox_display_cursor(frame: &Frame) -> usize {
    editbox_display_offset(frame, frame.editbox_cursor_pos.max(0) as usize)
}

/// The place of the letter `scalar` in the drawn text.
fn editbox_display_offset(frame: &Frame, scalar: usize) -> usize {
    if !frame.editbox_password {
        return scalar;
    }
    let text = frame.text.as_deref().unwrap_or_default();
    text.char_indices()
        .nth(scalar)
        .map_or(text.len(), |(byte, _)| byte)
}

/// The letter of the text at the place `offset` of the drawn text.
fn editbox_text_offset(frame: &Frame, offset: usize) -> usize {
    if !frame.editbox_password {
        return offset;
    }
    let text = frame.text.as_deref().unwrap_or_default();
    text.char_indices()
        .take_while(|(byte, _)| *byte < offset)
        .count()
}

impl Frame {
    /// Move the cursor to the drawn row above or below. It stays on the first and last row.
    pub(crate) fn move_editbox_cursor_by_row(&mut self, backward: bool, extends: bool) {
        let place = self
            .editbox_presentation
            .as_ref()
            .filter(|presentation| {
                presentation
                    .input
                    .as_ref()
                    .is_some_and(|input| input.text == editbox_display_text(self))
            })
            .and_then(|presentation| {
                caret_on_adjacent_row(presentation, editbox_display_cursor(self), backward)
            });
        let place = place.map_or(self.editbox_cursor_pos, |place| {
            editbox_text_offset(self, place) as i32
        });
        self.move_editbox_caret_to(place, extends);
    }

    /// The selected letters of the drawn text.
    pub fn drawn_editbox_selection(&self) -> Option<std::ops::Range<usize>> {
        let selected = self.editbox_selection()?;
        let offset = |scalar| editbox_display_offset(self, scalar);
        Some(offset(selected.start)..offset(selected.end))
    }

    pub(crate) fn editbox_presentation_mut(&mut self) -> &mut EditBoxPresentation {
        self.editbox_presentation
            .get_or_insert_with(Default::default)
    }

    pub(crate) fn mark_editbox_text_changed(&mut self, user_input: Option<bool>) {
        // Real edits need cursor presentation even when hidden. The initial
        // constructor notification does not imply a text edit (R88h259).
        self.mark_editbox_cursor_changed();
        let origin = user_input
            .or(self.editbox_pending_text_change)
            .unwrap_or(false);
        self.editbox_pending_text_change = Some(origin);
    }

    pub fn mark_editbox_cursor_changed(&mut self) {
        self.editbox_presentation_mut().cursor_pending = true;
    }

    /// True when a pass of this box, if it is visible, has an event to send.
    pub(crate) fn has_editbox_event(&self) -> bool {
        let cursor_pending = self
            .editbox_presentation
            .as_ref()
            .is_some_and(|presentation| presentation.cursor_pending);
        self.editbox_pending_text_change.is_some() || cursor_pending && self.layout_rect.is_some()
    }

    pub(crate) fn take_editbox_text_change(&mut self) -> Option<bool> {
        self.editbox_pending_text_change.take()
    }
}
