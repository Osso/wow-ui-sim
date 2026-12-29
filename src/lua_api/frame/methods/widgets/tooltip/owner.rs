//! Tooltip ownership, anchoring, and frame-stack methods.

use super::super::shared::{opt_bool, opt_f32, opt_string};
use super::content::{fire_tooltip_script, fire_tooltip_script_with_args};
use super::line_frames::tooltip_line_frame;
#[cfg(feature = "forbidden-aspects")]
use crate::lua_api::frame::methods::forbidden_aspects;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, frame_id_from_stack, frame_ref,
    get_or_create_frame_fields, table_set,
};
use crate::lua_api::script_helpers::collect_lua_error;
use crate::lua_api::tooltip::{TooltipLine, build_cursor_anchor, inferred};
use crate::lua_bridge::stack_val;
use crate::widget::clamp_geometry::uses_retail_clamp_producers;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `Tooltip:SetOwner(frame, anchor, xOffset, yOffset)`
pub(super) fn set_owner(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    validate_owner_argument(state, tooltip_id)?;
    let args = tooltip_owner_args(state);
    if owner_reassignment_uses_visibility_lifecycle() {
        prepare_owner_reassignment(state, tooltip_id, args.owner_id)?;
    }
    if !assign_owner(state, tooltip_id, &args)? {
        return Ok(0);
    }
    if !owner_reassignment_uses_visibility_lifecycle() {
        fire_tooltip_script(state, tooltip_id, "OnTooltipCleared");
    }
    Ok(0)
}

/// Returns false for a frame that does not exist.
fn assign_owner(state: &mut LuaState, tooltip_id: u64, args: &TooltipOwnerArgs) -> LuaResult<bool> {
    super::health_bar::hide_health_bar(state, tooltip_id)?;
    if !apply_tooltip_owner(&mut *borrow_state_mut(state)?, tooltip_id, args) {
        return Ok(false);
    }
    let fields = get_or_create_frame_fields(state, tooltip_id);
    let anchor_value = create_string(state, &args.anchor_kind);
    table_set(state, fields, "anchor", anchor_value);
    Ok(true)
}

/// `SetOwner(owner, "ANCHOR_PRESERVE", 0, 0)` of a tooltip without rows. Runs no script.
pub(super) fn own_in_place(state: &mut LuaState, tooltip_id: u64, owner_id: u64) -> LuaResult<()> {
    let args = TooltipOwnerArgs {
        owner_id: Some(owner_id),
        anchor_kind: "ANCHOR_PRESERVE".to_string(),
        x_offset: 0.0,
        y_offset: 0.0,
    };
    assign_owner(state, tooltip_id, &args).map(|_| ())
}

fn validate_owner_argument(state: &LuaState, tooltip_id: u64) -> LuaResult<()> {
    if !uses_native_owner_arguments() || matches!(stack_val(state, 2), Val::Table(_)) {
        return Ok(());
    }
    Err(usage_error(state, tooltip_id, "SetOwner(region)")?)
}

/// `Usage: <tooltip>:<signature>`; an unnamed tooltip uses its type name.
pub(super) fn usage_error(
    state: &LuaState,
    tooltip_id: u64,
    signature: &str,
) -> LuaResult<rilua::LuaError> {
    let sim = borrow_state(state)?;
    let frame = sim.widgets.get(tooltip_id);
    let name = frame.and_then(|frame| frame.name.as_deref());
    let name = name.unwrap_or("GameTooltip");
    Ok(rilua::runtime_error(format!("Usage: {name}:{signature}")))
}

fn prepare_owner_reassignment(
    state: &mut LuaState,
    tooltip_id: u64,
    owner_id: Option<u64>,
) -> LuaResult<()> {
    let old_owner = current_tooltip_owner_id(state, tooltip_id)?;
    super::line_data::clear_tooltip(state, tooltip_id)?;
    // WM106 §3: a changed owner hides the tooltip before the new owner is installed.
    if old_owner != owner_id {
        crate::lua_api::frame::methods::core_state::hide(state)?;
    }
    Ok(())
}

fn uses_native_owner_arguments() -> bool {
    native_owner_behavior()
        || crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever
}

fn owner_reassignment_uses_visibility_lifecycle() -> bool {
    // Another owner hides a visible tooltip and runs OnHide; the same owner only clears it.
    // VERIFIED on Retail (WM106), Mists and Forever (clean room answer 343, part 1e), INFERRED
    // on PTR, Era and Anniversary.
    crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath
}

fn native_owner_behavior() -> bool {
    matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail | crate::client_profile::ClientProfile::Ptr
    )
}

pub(crate) fn clear_tooltip_for_hide(state: &mut LuaState, tooltip_id: u64) -> LuaResult<()> {
    super::line_data::clear_tooltip(state, tooltip_id)?;
    if !native_owner_behavior() {
        return Ok(());
    }
    let mut sim = borrow_state_mut(state)?;
    if let Some(tooltip) = sim.tooltips.get_mut(&tooltip_id) {
        tooltip.anchor_type = "ANCHOR_NONE".to_string();
        tooltip.anchor_x_offset = 0.0;
        tooltip.anchor_y_offset = 0.0;
    }
    Ok(())
}

struct TooltipOwnerArgs {
    owner_id: Option<u64>,
    anchor_kind: String,
    x_offset: f32,
    y_offset: f32,
}

fn tooltip_owner_args(state: &mut LuaState) -> TooltipOwnerArgs {
    TooltipOwnerArgs {
        owner_id: frame_id_from_stack(state, 2).ok(),
        anchor_kind: tooltip_anchor_kind_arg(state),
        x_offset: opt_f32(state, 4).unwrap_or(0.0),
        y_offset: opt_f32(state, 5).unwrap_or(0.0),
    }
}

fn tooltip_anchor_kind_arg(state: &mut LuaState) -> String {
    normalized_tooltip_anchor_kind(state, 3, uses_native_owner_arguments())
}

fn normalized_tooltip_anchor_kind(
    state: &mut LuaState,
    stack_index: i32,
    defaults_to_left: bool,
) -> String {
    let default = if defaults_to_left {
        "ANCHOR_LEFT"
    } else {
        "ANCHOR_NONE"
    };
    let anchor_kind = opt_string(state, stack_index).unwrap_or_else(|| default.to_string());
    if is_valid_tooltip_anchor(&anchor_kind) {
        return anchor_kind;
    }

    if !defaults_to_left {
        let _ = collect_lua_error(
            state,
            &format!("invalid anchor type: {anchor_kind}; defaulting to ANCHOR_LEFT"),
        );
    }
    "ANCHOR_LEFT".to_string()
}

fn apply_tooltip_owner(
    sim: &mut crate::lua_api::state::SimState,
    tooltip_id: u64,
    args: &TooltipOwnerArgs,
) -> bool {
    let mouse_position = sim.mouse_position;
    let screen_height = sim.screen_height;
    reset_propagation_on_changed_tooltip_owner(sim, tooltip_id, args);
    let Some(tooltip) = sim.widgets.get_mut_visual(tooltip_id) else {
        return false;
    };
    tooltip.tooltip_owner_id = args.owner_id;
    apply_tooltip_anchor(
        tooltip,
        &args.anchor_kind,
        args.owner_id,
        mouse_position,
        screen_height,
        args.x_offset,
        args.y_offset,
    );
    reindex_tooltip_owner_anchors(sim, tooltip_id, &args.anchor_kind, mouse_position.is_none());
    record_tooltip_owner(sim, tooltip_id, args);
    true
}

fn reindex_tooltip_owner_anchors(
    sim: &mut crate::lua_api::SimState,
    tooltip_id: u64,
    anchor_kind: &str,
    cursor_position_missing: bool,
) {
    if uses_retail_clamp_producers() && anchor_kind != "ANCHOR_PRESERVE" {
        sim.widgets.reindex_anchor_dependents_for_frame(tooltip_id);
        if is_cursor_tooltip_anchor(anchor_kind) && cursor_position_missing {
            sim.widgets.request_anchor_propagation(tooltip_id, false);
        }
    }
}

fn reset_propagation_on_changed_tooltip_owner(
    sim: &mut crate::lua_api::SimState,
    tooltip_id: u64,
    args: &TooltipOwnerArgs,
) {
    if !uses_retail_clamp_producers() || args.anchor_kind == "ANCHOR_PRESERVE" {
        return;
    }
    if sim
        .widgets
        .get(tooltip_id)
        .is_none_or(|tooltip| tooltip.tooltip_owner_id == args.owner_id)
    {
        return;
    }
    if let Some(tooltip) = sim.widgets.get_mut_for_anchor_edit(tooltip_id) {
        tooltip.clear_all_points();
    }
    sim.widgets.remove_all_anchor_dependents_for(tooltip_id);
    sim.widgets.request_anchor_propagation(tooltip_id, false);
}

fn record_tooltip_owner(
    sim: &mut crate::lua_api::state::SimState,
    tooltip_id: u64,
    args: &TooltipOwnerArgs,
) {
    let td = sim.tooltips.entry(tooltip_id).or_default();
    td.owner_id = args.owner_id;
    td.anchor_type = args.anchor_kind.clone();
    td.anchor_x_offset = args.x_offset;
    td.anchor_y_offset = args.y_offset;
    td.lines.clear();
    td.anchored_left_lines = 0;
    td.spell_id = None;
    td.shown_item = None;
    td.unit_token = None;
    td.unit_name = None;
    td.unit_guid = None;
    super::attachments::release_tooltip_attachments(sim, tooltip_id);
    if crate::client_profile::ACTIVE.is_classic() {
        super::rows::clear_rows_after(sim, tooltip_id, 0);
    }
    sim.widgets.mark_rect_dirty(tooltip_id);
    if !owner_reassignment_uses_visibility_lifecycle() {
        sim.set_frame_visible(tooltip_id, false);
    }
}

pub(super) fn set_object_tooltip_position(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let owner_id = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(tooltip_id)
            .and_then(|tooltip| tooltip.tooltip_owner_id)
            .or_else(|| sim.tooltips.get(&tooltip_id).and_then(|td| td.owner_id))
    };
    let Some(owner_id) = owner_id else {
        return Ok(0);
    };

    let mut sim = borrow_state_mut(state)?;
    let Some(tooltip) = sim.widgets.get_mut_visual(tooltip_id) else {
        return Ok(0);
    };
    anchor_object_tooltip(tooltip, owner_id);
    if uses_retail_clamp_producers() {
        sim.widgets.reindex_anchor_dependents_for_frame(tooltip_id);
    }
    sim.widgets.mark_rect_dirty(tooltip_id);
    Ok(0)
}

fn anchor_object_tooltip(tooltip: &mut crate::widget::Frame, owner_id: u64) {
    use crate::widget::{Anchor, AnchorPoint};

    tooltip.anchors.clear();
    tooltip.anchors.push(Anchor {
        point: AnchorPoint::Bottom,
        relative_to_id: Some(owner_id as usize),
        relative_point: AnchorPoint::Top,
        x_offset: 0.0,
        y_offset: 0.0,
    });
}

fn apply_tooltip_anchor(
    tooltip: &mut crate::widget::Frame,
    anchor_kind: &str,
    owner_id: Option<u64>,
    mouse_position: Option<(f32, f32)>,
    screen_height: f32,
    x_offset: f32,
    y_offset: f32,
) {
    if anchor_kind == "ANCHOR_PRESERVE" {
        return;
    }
    tooltip.anchors.clear();
    if is_cursor_tooltip_anchor(anchor_kind) {
        if let Some((mx, my)) = mouse_position {
            tooltip.anchors.push(build_cursor_anchor(
                mx,
                my,
                x_offset,
                y_offset,
                anchor_kind,
                screen_height,
                tooltip.effective_scale,
            ));
        }
        return;
    }

    if let Some(owner_id) = owner_id {
        push_owner_tooltip_anchor(tooltip, anchor_kind, owner_id, x_offset, y_offset);
    }
}

fn push_owner_tooltip_anchor(
    tooltip: &mut crate::widget::Frame,
    anchor_kind: &str,
    owner_id: u64,
    x_offset: f32,
    y_offset: f32,
) {
    let Some((point, relative_point)) = owner_tooltip_anchor_points(anchor_kind) else {
        return;
    };
    tooltip.anchors.push(crate::widget::Anchor {
        point,
        relative_to_id: Some(owner_id as usize),
        relative_point,
        x_offset,
        y_offset,
    });
}

fn owner_tooltip_anchor_points(
    anchor_kind: &str,
) -> Option<(crate::widget::AnchorPoint, crate::widget::AnchorPoint)> {
    use crate::widget::AnchorPoint::{
        Bottom, BottomLeft, BottomRight, Left, Right, Top, TopLeft, TopRight,
    };

    if native_owner_behavior() {
        match anchor_kind {
            "ANCHOR_RIGHT" => return Some((BottomLeft, TopRight)),
            "ANCHOR_LEFT" => return Some((BottomRight, TopLeft)),
            "ANCHOR_BOTTOMRIGHT" => return Some((TopLeft, BottomRight)),
            "ANCHOR_BOTTOMLEFT" => return Some((TopRight, BottomLeft)),
            _ => {}
        }
    }
    match anchor_kind {
        "ANCHOR_RIGHT" => Some((Left, Right)),
        "ANCHOR_LEFT" => Some((Right, Left)),
        "ANCHOR_TOP" => Some((Bottom, Top)),
        "ANCHOR_BOTTOM" => Some((Top, Bottom)),
        "ANCHOR_TOPRIGHT" => Some((BottomRight, TopRight)),
        "ANCHOR_TOPLEFT" => Some((BottomLeft, TopLeft)),
        "ANCHOR_BOTTOMRIGHT" => Some((TopRight, BottomRight)),
        "ANCHOR_BOTTOMLEFT" => Some((TopLeft, BottomLeft)),
        _ => None,
    }
}

pub(super) fn get_owner(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let owner_id = {
        let sim = borrow_state(state)?;
        sim.widgets.get(tooltip_id).and_then(|f| f.tooltip_owner_id)
    };
    let val = match owner_id {
        Some(id) => frame_ref(state, id)?,
        None => Val::Nil,
    };
    state.push(val);
    Ok(1)
}

pub(super) fn is_owned(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let candidate_id = frame_id_from_stack(state, 2).ok();
    let matched = {
        let sim = borrow_state(state)?;
        let tooltip_owner = sim.widgets.get(tooltip_id).and_then(|f| f.tooltip_owner_id);
        match (tooltip_owner, candidate_id) {
            (Some(owner), Some(candidate)) => owner == candidate,
            _ => false,
        }
    };
    state.push(Val::Bool(matched));
    Ok(1)
}

pub(super) fn fade_out(state: &mut LuaState) -> LuaResult<u32> {
    crate::lua_api::frame::methods::core_state::hide(state)
}

pub(super) fn get_anchor_type(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let anchor = {
        let sim = borrow_state(state)?;
        sim.tooltips
            .get(&tooltip_id)
            .map(|td| td.anchor_type.clone())
            .unwrap_or_else(|| "ANCHOR_NONE".to_string())
    };
    let anchor_val = create_string(state, &anchor);
    state.push(anchor_val);
    Ok(1)
}

pub(super) fn set_anchor_type(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let anchor_kind = tooltip_anchor_kind_from_stack(state);
    let x_offset = opt_f32(state, 3).unwrap_or(0.0);
    let y_offset = opt_f32(state, 4).unwrap_or(0.0);
    let owner_id = current_tooltip_owner_id(state, tooltip_id)?;
    apply_anchor_type_to_tooltip(
        state,
        tooltip_id,
        &anchor_kind,
        owner_id,
        x_offset,
        y_offset,
    )?;
    record_tooltip_anchor_field(state, tooltip_id, &anchor_kind);
    Ok(0)
}

fn tooltip_anchor_kind_from_stack(state: &mut LuaState) -> String {
    normalized_tooltip_anchor_kind(state, 2, native_owner_behavior())
}

fn current_tooltip_owner_id(state: &mut LuaState, tooltip_id: u64) -> LuaResult<Option<u64>> {
    let sim = borrow_state(state)?;
    let widget_owner_id = sim
        .widgets
        .get(tooltip_id)
        .and_then(|tooltip| tooltip.tooltip_owner_id);
    Ok(widget_owner_id.or_else(|| sim.tooltips.get(&tooltip_id).and_then(|td| td.owner_id)))
}

fn apply_anchor_type_to_tooltip(
    state: &mut LuaState,
    tooltip_id: u64,
    anchor_kind: &str,
    owner_id: Option<u64>,
    x_offset: f32,
    y_offset: f32,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let mouse_position = sim.mouse_position;
    let screen_height = sim.screen_height;
    let Some(tooltip) = sim.widgets.get_mut_visual(tooltip_id) else {
        return Ok(());
    };
    apply_tooltip_anchor(
        tooltip,
        anchor_kind,
        owner_id,
        mouse_position,
        screen_height,
        x_offset,
        y_offset,
    );
    let td = sim.tooltips.entry(tooltip_id).or_default();
    td.anchor_type = anchor_kind.to_string();
    td.anchor_x_offset = x_offset;
    td.anchor_y_offset = y_offset;
    sim.widgets.mark_rect_dirty(tooltip_id);
    Ok(())
}

fn record_tooltip_anchor_field(state: &mut LuaState, tooltip_id: u64, anchor_kind: &str) {
    let fields = get_or_create_frame_fields(state, tooltip_id);
    let anchor_value = create_string(state, anchor_kind);
    table_set(state, fields, "anchor", anchor_value);
}

fn is_valid_tooltip_anchor(anchor_kind: &str) -> bool {
    matches!(
        anchor_kind,
        "ANCHOR_NONE"
            | "ANCHOR_PRESERVE"
            | "ANCHOR_RIGHT"
            | "ANCHOR_LEFT"
            | "ANCHOR_TOP"
            | "ANCHOR_BOTTOM"
            | "ANCHOR_TOPRIGHT"
            | "ANCHOR_TOPLEFT"
            | "ANCHOR_BOTTOMRIGHT"
            | "ANCHOR_BOTTOMLEFT"
            | "ANCHOR_CURSOR"
            | "ANCHOR_CURSOR_RIGHT"
            | "ANCHOR_CURSOR_LEFT"
    )
}

fn is_cursor_tooltip_anchor(anchor_kind: &str) -> bool {
    matches!(
        anchor_kind,
        "ANCHOR_CURSOR" | "ANCHOR_CURSOR_RIGHT" | "ANCHOR_CURSOR_LEFT"
    )
}

pub(super) fn copy_tooltip(state: &mut LuaState) -> LuaResult<u32> {
    let target_id = frame_id_from_stack(state, 1)?;
    let Ok(source_id) = frame_id_from_stack(state, 2) else {
        return Ok(0);
    };
    let source = {
        let sim = borrow_state(state)?;
        sim.tooltips.get(&source_id).map(|source| {
            let mut copy = inferred::inferred_copy_tooltip_source_with_font_string_state(source);
            copy.lines = (0..source.lines.len())
                .map(|index| source.shown_line(&sim.widgets, index))
                .collect();
            copy
        })
    };
    let Some(source) = source else {
        return Ok(0);
    };
    super::health_bar::hide_health_bar(state, target_id)?;
    let mut sim = borrow_state_mut(state)?;
    super::attachments::release_tooltip_attachments(&mut sim, target_id);
    let target = sim.tooltips.entry(target_id).or_default();
    let preserved_owner = target.owner_id;
    let preserved_anchor = target.anchor_type.clone();
    let preserved_x = target.anchor_x_offset;
    let preserved_y = target.anchor_y_offset;
    let preserved_pool = std::mem::take(&mut target.attachment_texture_ids);
    let preserved_left_lines = std::mem::take(&mut target.left_line_ids);
    let preserved_right_lines = std::mem::take(&mut target.right_line_ids);
    let preserved_health_bar = target.health_bar_id;
    *target = source;
    // The target shows the content in its own FontStrings.
    target.left_line_ids = preserved_left_lines;
    target.right_line_ids = preserved_right_lines;
    target.anchored_left_lines = 0;
    target.health_bar_id = preserved_health_bar;
    target.health_bar_guid = None;
    // CopyTooltip attachment behavior is UNKNOWN. The source's pooled
    // textures belong to the source, so copied rows carry no attachments.
    target.attachment_texture_ids = preserved_pool;
    for line in &mut target.lines {
        line.attachments.clear();
    }
    target.owner_id = preserved_owner;
    target.anchor_type = preserved_anchor;
    target.anchor_x_offset = preserved_x;
    target.anchor_y_offset = preserved_y;
    drop(sim);
    super::rows::sync_replaced_rows(state, target_id)?;
    Ok(0)
}

pub(super) fn set_frame_stack(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let _show_hidden = opt_bool(state, 2).unwrap_or(false);
    let _show_regions = opt_bool(state, 3).unwrap_or(false);
    let frame_stack_index = opt_f32(state, 4).unwrap_or(0.0).max(0.0) as usize;
    let highlight_id = hovered_frame_id(state)?;
    let Some(highlight_id) = highlight_id else {
        clear_tooltip_lines(state, tooltip_id)?;
        state.push(Val::Nil);
        return Ok(1);
    };
    let Some(frame_info) = frame_stack_info(state, highlight_id)? else {
        clear_tooltip_lines(state, tooltip_id)?;
        state.push(Val::Nil);
        return Ok(1);
    };
    let highlight = frame_global_or_ref_local(state, highlight_id)?;
    write_frame_stack_tooltip(state, tooltip_id, frame_stack_index, frame_info)?;
    fire_tooltip_script_with_args(
        state,
        tooltip_id,
        "OnTooltipSetFramestack",
        &[highlight.clone()],
    );
    state.push(highlight);
    Ok(1)
}

struct FrameStackInfo {
    primary: String,
    parent_label: String,
}

fn hovered_frame_id(state: &mut LuaState) -> LuaResult<Option<u64>> {
    let sim = borrow_state(state)?;
    Ok(sim.hovered_frame)
}

fn frame_stack_info(state: &mut LuaState, frame_id: u64) -> LuaResult<Option<FrameStackInfo>> {
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(frame_id) else {
        return Ok(None);
    };
    let primary = frame
        .name
        .clone()
        .or_else(|| frame.object_type_name.clone())
        .unwrap_or_else(|| "Frame".into());
    let parent_label = frame
        .parent_id
        .and_then(|pid| sim.widgets.get(pid))
        .and_then(|parent| parent.name.clone())
        .unwrap_or_else(|| frame.widget_type.as_str().to_string());
    Ok(Some(FrameStackInfo {
        primary,
        parent_label,
    }))
}

fn write_frame_stack_tooltip(
    state: &mut LuaState,
    tooltip_id: u64,
    frame_stack_index: usize,
    frame_info: FrameStackInfo,
) -> LuaResult<()> {
    super::health_bar::hide_health_bar(state, tooltip_id)?;
    let mut sim = borrow_state_mut(state)?;
    let td = sim.tooltips.entry(tooltip_id).or_default();
    td.frame_stack_index = frame_stack_index;
    td.lines.clear();
    td.anchored_left_lines = 0;
    td.lines.push(frame_stack_primary_line(frame_info.primary));
    td.lines
        .push(frame_stack_parent_line(frame_info.parent_label));
    super::attachments::release_tooltip_attachments(&mut sim, tooltip_id);
    drop(sim);
    super::rows::sync_replaced_rows(state, tooltip_id)?;
    borrow_state_mut(state)?.set_frame_visible(tooltip_id, true);
    Ok(())
}

fn frame_stack_primary_line(primary: String) -> TooltipLine {
    TooltipLine {
        left_text: primary,
        left_color: (1.0, 1.0, 1.0),
        left_segments: Vec::new(),
        right_text: None,
        right_color: (1.0, 1.0, 1.0),
        right_segments: Vec::new(),
        wrap: false,
        attachments: Vec::new(),
        inset: 0.0,
    }
}

fn frame_stack_parent_line(parent_label: String) -> TooltipLine {
    TooltipLine {
        left_text: format!("Parent: {parent_label}"),
        left_color: (0.8, 0.8, 0.8),
        left_segments: Vec::new(),
        right_text: None,
        right_color: (1.0, 1.0, 1.0),
        right_segments: Vec::new(),
        wrap: false,
        attachments: Vec::new(),
        inset: 0.0,
    }
}

fn clear_tooltip_lines(state: &mut LuaState, tooltip_id: u64) -> LuaResult<()> {
    super::health_bar::hide_health_bar(state, tooltip_id)?;
    let mut sim = borrow_state_mut(state)?;
    let tooltip = sim.tooltips.entry(tooltip_id).or_default();
    tooltip.lines.clear();
    tooltip.anchored_left_lines = 0;
    super::attachments::release_tooltip_attachments(&mut sim, tooltip_id);
    Ok(())
}

fn frame_global_or_ref_local(state: &mut LuaState, id: u64) -> LuaResult<Val> {
    let frame_name = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).and_then(|frame| frame.name.clone())
    };
    if let Some(name) = frame_name {
        let key = state.gc.intern_string(name.as_bytes());
        let global = state
            .gc
            .tables
            .get(state.global)
            .map(|table| table.get_str(key, &state.gc.string_arena))
            .unwrap_or(Val::Nil);
        if global != Val::Nil {
            return Ok(global);
        }
    }
    frame_ref(state, id)
}

pub(super) fn add_font_strings(state: &mut LuaState) -> LuaResult<u32> {
    // Keep the pre-lane behavior on profiles without Retail R88n.7 evidence.
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        return add_font_strings_for_legacy_profiles(state);
    }

    let (tooltip_id, left_id, right_id) = resolve_add_font_string_arguments(state)?;
    #[cfg(feature = "forbidden-aspects")]
    check_add_font_string_permissions(state, tooltip_id, left_id, right_id)?;
    // R88n.7's saved-call secret-state transition has no simulator state input.
    // Do not infer that transition from taint or from a FontString's flags.
    store_font_string_pair(state, tooltip_id, left_id, right_id)
}

fn resolve_add_font_string_arguments(state: &LuaState) -> LuaResult<(u64, u64, u64)> {
    let usage = super::line_data::ADD_FONT_STRINGS_USAGE;
    let tooltip_id =
        super::line_data::require_tooltip_method_receiver(state, 1, "AddFontStrings", usage)?;
    let left_id = super::line_data::require_font_string_argument(state, 2, usage)?;
    let right_id = super::line_data::require_font_string_argument(state, 3, usage)?;
    Ok((tooltip_id, left_id, right_id))
}

#[cfg(feature = "forbidden-aspects")]
fn check_add_font_string_permissions(
    state: &mut LuaState,
    tooltip_id: u64,
    left_id: u64,
    right_id: u64,
) -> LuaResult<()> {
    for font_string_id in [left_id, right_id] {
        forbidden_aspects::ensure_add_font_strings_parent_change_allowed(
            state,
            font_string_id,
            tooltip_id,
        )?;
    }
    for font_string_id in [left_id, right_id] {
        forbidden_aspects::ensure_forbidden_aspect_absent(
            state,
            font_string_id,
            "RemoveSecretAspects",
        )?;
    }
    Ok(())
}

fn store_font_string_pair(
    state: &mut LuaState,
    tooltip_id: u64,
    left_id: u64,
    right_id: u64,
) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .tooltips
        .entry(tooltip_id)
        .or_default()
        .append_font_string_pair(left_id, right_id);
    Ok(0)
}

fn add_font_strings_for_legacy_profiles(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let line_count = {
        let sim = borrow_state(state)?;
        sim.tooltips
            .get(&tooltip_id)
            .map(|tooltip| tooltip.lines.len())
            .unwrap_or(0)
    };
    for line_index in 1..=line_count {
        let _ = tooltip_line_frame(state, tooltip_id, false, line_index)?;
        let _ = tooltip_line_frame(state, tooltip_id, true, line_index)?;
    }
    Ok(0)
}

// ---------------------------------------------------------------------------
// register_tooltip
// ---------------------------------------------------------------------------
