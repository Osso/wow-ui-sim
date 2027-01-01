//! Tooltip state data structures.

pub(crate) mod inferred;

use crate::render::choose_plural_words;
use crate::widget::{Anchor, AnchorPoint, Color, TextSegment};
use std::borrow::Cow;

/// `Enum.TooltipTextureAnchor.All`: two points span the selected text.
pub const TOOLTIP_TEXTURE_ANCHOR_ALL: i32 = 6;
/// `Enum.TooltipTextureRelativeRegion.RightLine`.
pub const TOOLTIP_TEXTURE_REGION_RIGHT: i32 = 1;

/// One texture or atlas anchored to a row's selected text region.
#[derive(Clone, Debug)]
pub struct TooltipAttachment {
    /// Pooled Texture region that displays this attachment.
    pub texture_id: u64,
    pub width: f32,
    pub height: f32,
    pub vertical_offset: f32,
    /// Left, right, top, bottom; parsed as floats and never clamped (WM84 §2).
    pub margins: [f32; 4],
    /// `Enum.TooltipTextureAnchor` ordinal, 0 through 6.
    pub anchor: i32,
    /// `Enum.TooltipTextureRelativeRegion`: 0 left line, 1 right line.
    pub region: i32,
}

impl TooltipAttachment {
    /// WM63 S8L anchor table: (texture point, text point, x offset) per constraint.
    pub fn anchor_points(&self) -> Vec<(AnchorPoint, AnchorPoint, f32)> {
        use AnchorPoint::*;
        let [left, right, _, _] = self.margins;
        match self.anchor {
            0 => vec![(TopRight, TopLeft, -right)],
            1 => vec![(Right, Left, -right)],
            2 => vec![(BottomRight, BottomLeft, -right)],
            3 => vec![(TopLeft, TopRight, left)],
            4 => vec![(Left, Right, left)],
            5 => vec![(BottomLeft, BottomRight, left)],
            _ => vec![(BottomRight, BottomRight, 0.0), (TopLeft, TopLeft, 0.0)],
        }
    }
}

/// Attachment reservations for one row from one layout pass (WM84 §1).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TooltipRowReservation {
    pub outward_left: f32,
    pub inward_left: f32,
    pub inward_right: f32,
    pub outward_right: f32,
    pub top: f32,
    pub bottom: f32,
    /// Assigned text width and measured height from the glyph-backed layout pass.
    pub left_text_size: Option<[f32; 2]>,
}

impl TooltipRowReservation {
    /// Total width reservation: the sum of the four horizontal groups.
    pub fn width(&self) -> f32 {
        self.outward_left + self.inward_left + self.inward_right + self.outward_right
    }
}

/// WM84 §1 horizontal groups. Outward groups take the first candidate, then
/// the maximum. Both inward groups start at zero and share one first-eligible
/// flag, so a negative first inward candidate replaces zero.
pub fn attachment_width_groups(attachments: &[TooltipAttachment]) -> TooltipRowReservation {
    let mut outward: [Option<f32>; 2] = [None; 2];
    let mut inward = [0.0_f32; 2];
    let mut inward_selected = false;
    for attachment in attachments {
        let [left, right, _, _] = attachment.margins;
        let width = attachment.width + left + right;
        let side = usize::from(attachment.region == TOOLTIP_TEXTURE_REGION_RIGHT);
        let (outward_candidate, inward_candidate) =
            attachment_width_candidates(attachment.anchor, side, width, left, right);
        if let Some(candidate) = outward_candidate {
            outward[side] = Some(outward[side].map_or(candidate, |current| current.max(candidate)));
        }
        if let Some(candidate) = inward_candidate {
            if !inward_selected || candidate > inward[side] {
                inward[side] = candidate;
            }
            inward_selected = true;
        }
    }
    TooltipRowReservation {
        outward_left: outward[0].unwrap_or(0.0),
        inward_left: inward[0],
        inward_right: inward[1],
        outward_right: outward[1].unwrap_or(0.0),
        ..Default::default()
    }
}

fn attachment_width_candidates(
    anchor: i32,
    side: usize,
    width: f32,
    left: f32,
    right: f32,
) -> (Option<f32>, Option<f32>) {
    match (anchor, side) {
        (0..=2, 0) => (Some(width), None),
        (0..=2, _) => (None, Some(width)),
        (3..=5, 0) => (None, Some(width)),
        (3..=5, _) => (Some(width), None),
        (_, 0) => (Some(left), Some(right)),
        (_, _) => (Some(right), Some(left)),
    }
}

/// WM84 §1 top and bottom overflow, each at least zero. `left_height` and
/// `right_height` are the selected text regions' measured heights; a missing
/// text object contributes zero.
pub fn attachment_overflow(
    attachments: &[TooltipAttachment],
    left_height: f32,
    right_height: f32,
) -> (f32, f32) {
    attachments
        .iter()
        .fold((0.0_f32, 0.0_f32), |(top, bottom), attachment| {
            let [_, _, margin_top, margin_bottom] = attachment.margins;
            let text = if attachment.region == TOOLTIP_TEXTURE_REGION_RIGHT {
                right_height
            } else {
                left_height
            };
            let spare = attachment.height + margin_top + margin_bottom - text;
            let offset = attachment.vertical_offset;
            let (above, below) = match attachment.anchor {
                0 | 3 => (margin_top + offset, spare - offset),
                1 | 4 => (spare / 2.0 + offset, spare / 2.0 - offset),
                2 | 5 => (spare + offset, margin_bottom - offset),
                _ => (margin_top + offset, margin_bottom - offset),
            };
            (top.max(above), bottom.max(below))
        })
}

/// What one side of a tooltip row shows.
pub struct TooltipRow<'a> {
    pub text: Option<&'a str>,
    pub color: Color,
    pub segments: &'a [TextSegment],
}

/// The content that a setter gives to one tooltip row. It is written once to the
/// FontStrings of the row; [`TooltipData::row`] gives what the row shows now.
#[derive(Clone)]
pub struct TooltipLine {
    pub left_text: String,
    pub left_color: (f32, f32, f32),
    pub left_segments: Vec<TextSegment>,
    pub right_text: Option<String>,
    pub right_color: (f32, f32, f32),
    pub right_segments: Vec<TextSegment>,
    pub wrap: bool,
    /// The images of `AddTexture` and `AddAtlas` (WM63 S8L, WM84). Wrath has its own list,
    /// [`TooltipData::row_textures`].
    pub attachments: Vec<TooltipAttachment>,
    /// Stored row inset: explicit row inset plus the tooltip-wide extra inset
    /// at append time (WM84 §3).
    pub inset: f32,
}

impl TooltipLine {
    /// Store the words of the `|4` codes, as the FontStrings of the row do
    /// (`docs/specs/plural-words.md`). The segments already have them.
    pub(crate) fn choose_words(&mut self) {
        for text in std::iter::once(&mut self.left_text).chain(&mut self.right_text) {
            if let Cow::Owned(chosen) = choose_plural_words(text) {
                *text = chosen;
            }
        }
    }

    pub(crate) fn content(&self, right: bool) -> TooltipRow<'_> {
        let (text, (r, g, b), segments) = if right {
            (
                self.right_text.as_deref(),
                self.right_color,
                &self.right_segments,
            )
        } else {
            (
                Some(self.left_text.as_str()),
                self.left_color,
                &self.left_segments,
            )
        };
        TooltipRow {
            text,
            color: Color::rgb(r, g, b),
            segments,
        }
    }
}

/// The width between two columns that both show text: clean room answer 336 (VERIFIED on
/// Retail, PTR, Forever and Mists, INFERRED on Era and Anniversary) and, for Wrath,
/// wow-tooltip-units-12340-facts.md.
pub(crate) const COLUMN_GAP: f32 = 38.4;

/// The clients that lay out a tooltip with its row FontStrings: a hidden row has no height, the
/// text is drawn at the FontString, and the outer size is the content, 20.48 and the padding
/// sides (clean room answers 336 and 337: VERIFIED on Retail, PTR, Forever and Mists, INFERRED on
/// Era and Anniversary). INFERRED on the clients other than Retail and PTR: the first row is 10
/// units from the sides of the tooltip.
pub const fn rows_have_geometry() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    !matches!(ACTIVE, ClientProfile::Wrath)
}

/// The item that a tooltip shows.
#[derive(Clone)]
pub struct ShownItem {
    /// Returned by `GetItem`.
    pub link: String,
    /// The worn item that the setter named. A link or another item has none.
    pub worn_identity: Option<u64>,
}

/// State for a GameTooltip frame.
#[derive(Clone)]
pub struct TooltipData {
    pub lines: Vec<TooltipLine>,
    pub owner_id: Option<u64>,
    pub anchor_type: String,
    pub allow_show_with_no_lines: bool,
    pub frame_stack_index: usize,
    pub shrink_to_fit_wrapped: bool,
    pub anchor_x_offset: f32,
    pub anchor_y_offset: f32,
    pub custom_word_wrap_min_width: Option<f32>,
    pub min_width: f32,
    pub force_min_width: bool,
    /// FontString widget IDs supplied to `GameTooltip:AddFontStrings`.
    /// Lifecycle policies are isolated in [`inferred`].
    pub font_string_pairs: Vec<(u64, u64)>,
    /// Cleared marker state, indexed by stored FontString pair.
    /// `bool` is the simulator representation; native element type is unknown.
    pub font_string_line_states: Vec<bool>,
    /// Parallel zero-initialized numeric slots, indexed by stored pair.
    /// `f64` is the simulator representation; native element type is unknown.
    pub font_string_numeric_slots: Vec<f64>,
    /// Right, bottom, left, top, in layout units.
    pub padding: [f32; 4],
    /// Rows whose left text a layout has placed; the next layout skips them (answer 340).
    pub anchored_left_lines: usize,
    /// Spell ID set by `SetSpellByID`, returned by `GetSpell`.
    pub spell_id: Option<u32>,
    /// The shown item. Retail, PTR and Forever never set it.
    pub shown_item: Option<ShownItem>,
    /// Unit token set by `SetUnit`, returned by `GetUnit`.
    pub unit_token: Option<String>,
    /// Unit display name set by `SetUnit`, returned by `GetUnit`.
    pub unit_name: Option<String>,
    /// Unit GUID set by `SetUnit`, returned by `GetUnit`.
    pub unit_guid: Option<String>,
    /// The StatusBar `{Name}StatusBar`, found when the tooltip was made (Classic clients).
    pub health_bar_id: Option<u64>,
    /// GUID of the unit that the bar follows, from `SetUnit` to the next clear.
    pub health_bar_guid: Option<String>,
    /// Custom line spacing set by `SetCustomLineSpacing` (default: 2px).
    pub line_spacing: Option<f32>,
    /// Widget IDs for left-side FontString children (`{Name}TextLeft{N}`).
    pub left_line_ids: Vec<u64>,
    /// Widget IDs for right-side FontString children (`{Name}TextRight{N}`).
    pub right_line_ids: Vec<u64>,
    /// The template textures that a row has at its left, in the order of attachment: zero-based row, widget ID.
    pub row_textures: Vec<(usize, u64)>,
    /// Tooltip-wide extra row inset sampled by each appended row (WM84 §3).
    /// Construction and ClearLines set it to zero. No writer of a nonzero
    /// value is established (WM84 UNKNOWN), so nothing else assigns it.
    pub extra_inset: f32,
    /// The inset that each row index had last. `ClearLines` keeps it.
    pub stored_row_insets: Vec<f32>,
    /// Pooled Retail/PTR attachment Texture regions, reused in attachment order.
    pub attachment_texture_ids: Vec<u64>,
    /// Attachment reservations from the latest layout pass, indexed like `lines`.
    pub row_reservations: Vec<TooltipRowReservation>,
}

/// One tooltip row's measured contributions to the WM63 L23 content width.
pub(crate) struct TooltipWidthRow {
    /// The width of the row's inset and images (`TooltipData::reserved_width`).
    pub(crate) reserved: f32,
    /// Measured intrinsic left text width; zero when a row without wrap is hidden.
    pub(crate) left: f32,
    /// Measured intrinsic right text width; zero when absent or hidden.
    pub(crate) right: f32,
    pub(crate) hidden: bool,
}

impl TooltipData {
    /// Append a pair and apply R88n.7's count-aligned storage resets.
    pub(crate) fn append_font_string_pair(&mut self, left_id: u64, right_id: u64) {
        self.font_string_pairs.push((left_id, right_id));
        let pair_count = self.font_string_pairs.len();
        self.font_string_line_states.resize(pair_count, false);
        self.font_string_numeric_slots.resize(pair_count, 0.0);
        self.font_string_line_states[pair_count - 1] = false;
        self.anchored_left_lines = 0;
    }

    /// An image or a new row FontString: the next layout places each row again. VERIFIED on Retail
    /// and Forever (clean room answer 340). Mists has no such count: its layout moves no row.
    pub(crate) fn place_rows_again(&mut self) {
        if crate::client_profile::ACTIVE.shares_retail_12_api() {
            self.anchored_left_lines = 0;
        }
    }

    /// Store the inset of the row that is added next. Another inset than the last one of that row
    /// index makes the next layout place each row again (clean room answer 340, VERIFIED on Retail
    /// and Forever).
    pub(crate) fn store_row_inset(&mut self, inset: f32) {
        let row = self.lines.len();
        if self.stored_row_insets.len() <= row {
            self.stored_row_insets.resize(row + 1, 0.0);
        }
        if self.stored_row_insets[row] != inset {
            self.stored_row_insets[row] = inset;
            self.place_rows_again();
        }
    }

    /// Attachments across the whole tooltip; the native limit is 30 (WM63 S8L).
    pub(crate) fn attachment_count(&self) -> usize {
        self.lines.iter().map(|line| line.attachments.len()).sum()
    }

    pub fn row_reservation(&self, index: usize) -> TooltipRowReservation {
        self.row_reservations
            .get(index)
            .copied()
            .unwrap_or_default()
    }

    /// One side of a row as its FontString shows it, or its content while it has no
    /// FontString.
    pub fn row<'a>(
        &'a self,
        widgets: &'a crate::widget::WidgetRegistry,
        index: usize,
        right: bool,
    ) -> TooltipRow<'a> {
        let ids = if right {
            &self.right_line_ids
        } else {
            &self.left_line_ids
        };
        match ids.get(index).and_then(|id| widgets.get(*id)) {
            Some(frame) => TooltipRow {
                text: frame.text.as_deref(),
                color: frame.text_color,
                segments: &frame.text_segments,
            },
            None => self.lines[index].content(right),
        }
    }

    /// A row with the text and colors that it shows now.
    pub(crate) fn shown_line(
        &self,
        widgets: &crate::widget::WidgetRegistry,
        index: usize,
    ) -> TooltipLine {
        let rgb = |color: Color| (color.r, color.g, color.b);
        let left = self.row(widgets, index, false);
        let right = self.row(widgets, index, true);
        let line = &self.lines[index];
        TooltipLine {
            left_text: left.text.unwrap_or_default().to_owned(),
            left_color: rgb(left.color),
            left_segments: left.segments.to_vec(),
            right_text: right.text.map(str::to_owned),
            right_color: rgb(right.color),
            right_segments: right.segments.to_vec(),
            attachments: line.attachments.clone(),
            ..*line
        }
    }

    pub fn left_line_is_hidden(
        &self,
        widgets: &crate::widget::WidgetRegistry,
        index: usize,
    ) -> bool {
        self.left_line_ids
            .get(index)
            .and_then(|id| widgets.get(*id))
            .is_some_and(|line| !line.visible)
    }

    pub(crate) fn row_has_no_height(
        &self,
        widgets: &crate::widget::WidgetRegistry,
        index: usize,
    ) -> bool {
        rows_have_geometry() && self.left_line_is_hidden(widgets, index)
    }

    /// A hidden side of a row without wrap adds no width. The layout does not read the shown
    /// flag of a wrapped row (answer 336).
    fn side_adds_width(
        &self,
        widgets: &crate::widget::WidgetRegistry,
        index: usize,
        right: bool,
    ) -> bool {
        let hidden = if right {
            self.right_line_is_hidden(widgets, index)
        } else {
            self.left_line_is_hidden(widgets, index)
        };
        !hidden || !rows_have_geometry() || self.row_wraps(index)
    }

    /// The width that the stored inset and the images of a row add to its text. The inset
    /// belongs to the left text. In a wrapped row the Classic clients add nothing (answers
    /// 336 and 337).
    pub(crate) fn reserved_width(
        &self,
        widgets: &crate::widget::WidgetRegistry,
        index: usize,
        images: &TooltipRowReservation,
    ) -> f32 {
        if crate::client_profile::ACTIVE.is_classic() && self.row_wraps(index) {
            return 0.0;
        }
        let inset = if self.side_adds_width(widgets, index, false) {
            self.lines[index].inset
        } else {
            0.0
        };
        inset + images.width()
    }

    /// The text of a row side that can add width.
    pub(crate) fn width_text<'a>(
        &'a self,
        widgets: &'a crate::widget::WidgetRegistry,
        index: usize,
        right: bool,
    ) -> &'a str {
        if !self.side_adds_width(widgets, index, right) {
            return "";
        }
        self.row(widgets, index, right).text.unwrap_or_default()
    }

    pub fn right_line_is_hidden(
        &self,
        widgets: &crate::widget::WidgetRegistry,
        index: usize,
    ) -> bool {
        self.right_line_ids
            .get(index)
            .and_then(|id| widgets.get(*id))
            .is_some_and(|line| !line.visible)
    }

    /// WM63 L23 section 2: the stored row wrap flag, or every row when a forced
    /// minimum width is set.
    pub fn row_wraps(&self, index: usize) -> bool {
        self.force_min_width || self.lines.get(index).is_some_and(|line| line.wrap)
    }

    /// The content width selected before outer padding, on each client but Wrath (WM63 L23
    /// section 2; clean room answers 336 and 337).
    ///
    /// A wrapped row contributes its intrinsic left width capped at the custom
    /// wrap value, or at 230.4 by default. Every other row contributes both
    /// columns plus the 38.4 column reservation and sets the floor together
    /// with the explicit minimum. `fitted_width` re-measures a wrapped row at
    /// its assigned text width; when shrink-to-fit is enabled the selected width
    /// shrinks to the widest fitted row without crossing the floor or growing.
    /// A shown right text on any row stops that (answer 337, VERIFIED on Retail, PTR
    /// and Forever).
    pub(crate) fn select_content_width(
        &self,
        rows: &[TooltipWidthRow],
        mut fitted_width: impl FnMut(usize, f32) -> f32,
    ) -> f32 {
        const WRAP_CAP: f32 = 230.4;
        let cap = self.custom_word_wrap_min_width.unwrap_or(WRAP_CAP).max(0.0);
        let mut floor = self.min_width;
        let mut width = floor;
        for (index, row) in rows.iter().enumerate() {
            if self.row_wraps(index) {
                width = width.max((row.left + row.reserved).min(cap));
            } else {
                let gap = if row.left > 0.0 && row.right > 0.0 {
                    COLUMN_GAP
                } else {
                    0.0
                };
                floor = floor.max(row.left + row.right + gap + row.reserved);
                width = width.max(floor);
            }
        }
        // The Classic clients have no pass that fits the wrapped rows (answers 336 and 337).
        let fits_rows = self.shrink_to_fit_wrapped && !crate::client_profile::ACTIVE.is_classic();
        let has_right_column = rows.iter().any(|row| row.right > 0.0);
        if fits_rows && !self.force_min_width && !has_right_column {
            let mut fitted = floor;
            for (index, row) in rows.iter().enumerate() {
                if !self.row_wraps(index) {
                    continue;
                }
                let assigned = (width - row.reserved).max(0.0);
                fitted = fitted.max(fitted_width(index, assigned) + row.reserved);
            }
            width = width.min(fitted);
        }
        width
    }

    /// WM63-L23: native outer allowance plus the explicitly stored sides.
    pub(crate) fn native_outer_padding(&self) -> (f32, f32) {
        const OUTER_PADDING: f32 = 20.48;
        let [right, bottom, left, top] = self.padding;
        (OUTER_PADDING + left + right, OUTER_PADDING + top + bottom)
    }
}

const EMPTY_TOOLTIP_DATA: TooltipData = TooltipData {
    lines: Vec::new(),
    owner_id: None,
    anchor_type: String::new(),
    allow_show_with_no_lines: false,
    frame_stack_index: 0,
    shrink_to_fit_wrapped: true,
    anchor_x_offset: 0.0,
    anchor_y_offset: 0.0,
    custom_word_wrap_min_width: None,
    min_width: 0.0,
    force_min_width: false,
    font_string_pairs: Vec::new(),
    font_string_line_states: Vec::new(),
    font_string_numeric_slots: Vec::new(),
    padding: [0.0; 4],
    anchored_left_lines: 0,
    spell_id: None,
    shown_item: None,
    unit_token: None,
    unit_name: None,
    unit_guid: None,
    health_bar_id: None,
    health_bar_guid: None,
    line_spacing: None,
    left_line_ids: Vec::new(),
    right_line_ids: Vec::new(),
    row_textures: Vec::new(),
    extra_inset: 0.0,
    stored_row_insets: Vec::new(),
    attachment_texture_ids: Vec::new(),
    row_reservations: Vec::new(),
};

impl Default for TooltipData {
    fn default() -> Self {
        Self {
            anchor_type: "ANCHOR_NONE".to_string(),
            ..EMPTY_TOOLTIP_DATA
        }
    }
}

/// Clean-room report wow-tooltip-units-12340-facts.md, reconstruction0e4e9fe0.
/// Convert the raw DDC gap to local UI units; layout applies effective scale later.
pub(crate) fn wrath_texture_gap(width: f32, height: f32) -> f32 {
    const DDC_GAP: f32 = 0.0049999999;
    const REFERENCE_HEIGHT: f32 = 768.0;
    let aspect = width / height;
    DDC_GAP * REFERENCE_HEIGHT * (aspect * aspect + 1.0).sqrt()
}

pub(crate) const DEFAULT_CURSOR_Y_OFFSET: f32 = 20.0;

pub(crate) fn build_cursor_anchor(
    mx: f32,
    my: f32,
    x_offset: f32,
    y_offset: f32,
    anchor_type: &str,
    screen_height: f32,
    scale: f32,
) -> Anchor {
    if uses_modern_cursor_anchor() {
        return build_modern_cursor_anchor(
            mx,
            my,
            x_offset,
            y_offset,
            anchor_type,
            screen_height,
            scale,
        );
    }
    build_legacy_cursor_anchor(mx, my, x_offset, y_offset)
}

fn build_legacy_cursor_anchor(mx: f32, my: f32, x_offset: f32, y_offset: f32) -> Anchor {
    let cursor_y = if x_offset == 0.0 && y_offset == 0.0 {
        my + DEFAULT_CURSOR_Y_OFFSET
    } else {
        my + y_offset
    };
    Anchor {
        point: AnchorPoint::TopLeft,
        relative_to_id: None,
        relative_point: AnchorPoint::TopLeft,
        x_offset: mx + x_offset,
        y_offset: cursor_y,
    }
}

fn uses_modern_cursor_anchor() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr)
}

fn build_modern_cursor_anchor(
    mx: f32,
    my: f32,
    x_offset: f32,
    y_offset: f32,
    anchor_type: &str,
    screen_height: f32,
    scale: f32,
) -> Anchor {
    let (point, x_offset, y_offset) = match anchor_type {
        "ANCHOR_CURSOR_LEFT" => (AnchorPoint::BottomRight, x_offset, y_offset),
        "ANCHOR_CURSOR_RIGHT" => (AnchorPoint::BottomLeft, x_offset, y_offset),
        _ => (AnchorPoint::Bottom, 0.0, 0.0),
    };
    Anchor {
        point,
        relative_to_id: crate::widget::clamp_geometry::uses_retail_clamp_producers()
            .then_some(crate::widget::clamp_geometry::COORDINATE_ROOT),
        relative_point: AnchorPoint::BottomLeft,
        x_offset: mx / scale + x_offset,
        y_offset: (screen_height - my) / scale + y_offset,
    }
}
