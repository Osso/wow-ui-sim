//! Tooltip state data structures.

pub(crate) use sim_base::lua_api::tooltip::COLUMN_GAP;
pub use sim_base::lua_api::tooltip::ShownItem;
pub use sim_base::lua_api::tooltip::TooltipAttachment;
pub use sim_base::lua_api::tooltip::TooltipData;
pub use sim_base::lua_api::tooltip::TooltipLine;
pub use sim_base::lua_api::tooltip::TooltipRow;
pub use sim_base::lua_api::tooltip::TooltipRowReservation;
pub(crate) use sim_base::lua_api::tooltip::TooltipWidthRow;
pub(crate) use sim_base::lua_api::tooltip::build_cursor_anchor;
pub use sim_base::lua_api::tooltip::rows_have_geometry;
pub mod inferred;

/// `Enum.TooltipTextureAnchor.All`: two points span the selected text.
pub const TOOLTIP_TEXTURE_ANCHOR_ALL: i32 = 6;
/// `Enum.TooltipTextureRelativeRegion.RightLine`.
pub const TOOLTIP_TEXTURE_REGION_RIGHT: i32 = 1;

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

/// Clean-room report wow-tooltip-units-12340-facts.md, reconstruction0e4e9fe0.
/// Convert the raw DDC gap to local UI units; layout applies effective scale later.
pub fn wrath_texture_gap(width: f32, height: f32) -> f32 {
    const DDC_GAP: f32 = 0.0049999999;
    const REFERENCE_HEIGHT: f32 = 768.0;
    let aspect = width / height;
    DDC_GAP * REFERENCE_HEIGHT * (aspect * aspect + 1.0).sqrt()
}
