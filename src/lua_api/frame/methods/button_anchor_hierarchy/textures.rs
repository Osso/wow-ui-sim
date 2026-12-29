//! Button texture setter/getter methods, atlas setters, and clear methods.

use crate::lua_api::SimState;
use crate::lua_api::frame::methods::methods_helpers::texture_object_argument;
use crate::lua_api::frame::methods::widgets::texture::{
    AtlasLayout, apply_atlas_to_frame, asset_atlas, atlas_slot_tex_coords, blend_token,
    resolve_texture_value, store_texture_file,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, frame_id_from_stack, frame_ref,
    sync_child_to_rilua, table_get, val_to_string,
};
use crate::lua_bridge::stack_val;
use crate::widget::slot_draw_layer;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

use super::shared::opt_string;

type TextureCoords = (f32, f32, f32, f32);

/// Writes the file and the file coordinates of one state into the fields of the button.
type SetButtonField = fn(&mut crate::widget::Frame, Option<String>, Option<TextureCoords>);

struct ResolvedTexturePath {
    path: Option<String>,
    file_data_id: Option<i64>,
}

// ── Texture getters ───────────────────────────────────────────────────────────

fn push_button_texture_child(state: &mut LuaState, id: u64, parent_key: &str) -> LuaResult<u32> {
    let tex_id = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .and_then(|f| f.children_keys.get(parent_key).copied())
    };
    match tex_id {
        Some(tid) => {
            let val = frame_ref(state, tid)?;
            state.push(val);
            Ok(1)
        }
        None => {
            state.push(Val::Nil);
            Ok(1)
        }
    }
}

pub(super) fn get_normal_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    push_button_texture_child(state, id, "NormalTexture")
}

pub(super) fn get_highlight_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    push_button_texture_child(state, id, "HighlightTexture")
}

pub(super) fn get_pushed_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    push_button_texture_child(state, id, "PushedTexture")
}

pub(super) fn get_disabled_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    push_button_texture_child(state, id, "DisabledTexture")
}

pub(super) fn get_checked_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    push_button_texture_child(state, id, "CheckedTexture")
}

pub(super) fn get_disabled_checked_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    push_button_texture_child(state, id, "DisabledCheckedTexture")
}

// ── apply_texture_path_to_button ──────────────────────────────────────────────

/// Apply a file name, file ID or atlas name to a button slot and its child texture. `nil` clears
/// the image and keeps the texture object (clean-room answer 449, part 7B).
pub(super) fn apply_texture_path_to_button(
    state: &mut LuaState,
    button_id: u64,
    parent_key: &str,
    texture_val: Val,
    set_button_field: SetButtonField,
) -> LuaResult<()> {
    let usage = format!("self:Set{parent_key}(asset)");
    if let Some(tex_id) = texture_object_argument(state, &usage)? {
        return apply_texture_userdata(state, button_id, parent_key, tex_id);
    }
    if let Val::Str(_) = texture_val
        && let Some(name) = val_to_string(state, texture_val)
        && asset_atlas(&name).is_some()
    {
        return apply_atlas_setter(state, button_id, parent_key, &name, set_button_field);
    }
    apply_texture_path(state, button_id, parent_key, texture_val, set_button_field)
}

/// Another texture object takes the slot; the old one stays a hidden child (clean-room answer
/// 449, part 7B; the slots other than NormalTexture are INFERRED).
fn apply_texture_userdata(
    state: &mut LuaState,
    button_id: u64,
    parent_key: &str,
    tex_id: u64,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let present = sim.widgets.button_slot(button_id, parent_key);
    if present == Some(tex_id) {
        return Ok(());
    }
    let old_was_shown = present
        .and_then(|old| sim.widgets.get(old))
        .is_some_and(|old| old.visible);
    if let Some(old) = present {
        retire_slot_texture(&mut sim, old);
    }
    if sim.widgets.get(tex_id).and_then(|tex| tex.parent_id) != Some(button_id) {
        clear_slot_of(&mut sim, tex_id);
    }
    attach_button_texture_widget(&mut sim.widgets, button_id, parent_key, tex_id);
    let shown = old_was_shown || sim.widgets.new_slot_texture_is_shown(button_id, parent_key);
    sim.set_frame_visible(tex_id, shown);
    sim.refresh_subtree_in_buckets(tex_id);
    drop(sim);
    let _ = sync_slot_field(state, button_id, parent_key, tex_id);
    Ok(())
}

/// Make the texture object of one XML slot element. It replaces the object of an earlier element
/// and takes its place in the draw order (simulator choice). It is shown if that object was shown
/// or if the button is in the state of the slot (clean-room answer 449, 7B.4).
pub(crate) fn create_button_slot_texture(sim: &mut SimState, button_id: u64, key: &str) -> u64 {
    let replaced = sim.widgets.button_slot(button_id, key);
    let texture_id =
        super::super::methods_helpers::create_button_texture_child(sim, button_id, key);
    if let Some(old) = replaced {
        let old_values = sim
            .widgets
            .get(old)
            .map(|old| (old.region_order, old.visible));
        retire_slot_texture(sim, old);
        if let Some((order, was_shown)) = old_values
            && let Some(texture) = sim.widgets.get_mut(texture_id)
        {
            texture.region_order = order;
            texture.visible |= was_shown;
        }
    }
    texture_id
}

/// Hide the texture and empty its slot. It stays a child of the button.
fn retire_slot_texture(sim: &mut SimState, tex_id: u64) {
    sim.set_frame_visible(tex_id, false);
    clear_slot_of(sim, tex_id);
}

/// The button that has the texture in a slot forgets it.
fn clear_slot_of(sim: &mut SimState, tex_id: u64) {
    let Some(texture) = sim.widgets.get_mut(tex_id) else {
        return;
    };
    if !std::mem::take(&mut texture.is_slot_texture) {
        return;
    }
    let slot = texture.parent_id.zip(texture.parent_key.take());
    if let Some((button_id, key)) = slot
        && let Some(button) = sim.widgets.get_mut_visual(button_id)
    {
        clear_button_field(button, &key);
        if button.children_keys.get(&key) == Some(&tex_id) {
            button.children_keys.remove(&key);
        }
    }
}

fn attach_button_texture_widget(
    widgets: &mut crate::widget::WidgetRegistry,
    button_id: u64,
    parent_key: &str,
    tex_id: u64,
) {
    let current_parent = widgets.get(tex_id).and_then(|frame| frame.parent_id);
    let needs_default_anchors = widgets
        .get(tex_id)
        .is_some_and(|texture| texture.anchors.is_empty());
    if current_parent != Some(button_id) {
        super::super::methods_hierarchy::reparent_widget(widgets, tex_id, Some(button_id));
    }
    if let Some(tex) = widgets.get_mut_visual(tex_id) {
        if needs_default_anchors {
            super::super::methods_helpers::set_all_points_anchors_pub(tex, button_id);
        }
        tex.parent_key = Some(parent_key.to_string());
        tex.is_slot_texture = true;
        tex.draw_layer = slot_draw_layer(parent_key);
        tex.draw_sub_layer = 0;
    }
    if let Some(btn) = widgets.get_mut_visual(button_id) {
        btn.children_keys.insert(parent_key.to_string(), tex_id);
    }
    if parent_key == "HighlightTexture" {
        apply_highlight_texture_defaults(widgets, tex_id);
    }
}

fn apply_highlight_texture_defaults(widgets: &mut crate::widget::WidgetRegistry, tex_id: u64) {
    let Some(tex) = widgets.get_mut_visual(tex_id) else {
        return;
    };
    tex.alpha_mode = Some("ADD".to_string());
    tex.blend_mode = crate::render::BlendMode::Additive;
}

fn button_texture_field_matches(
    button: &crate::widget::Frame,
    parent_key: &str,
    resolved_path: Option<&str>,
    tex_coords: Option<(f32, f32, f32, f32)>,
) -> bool {
    match parent_key {
        "NormalTexture" => {
            button.normal_texture.as_deref() == resolved_path
                && button.normal_tex_coords == tex_coords
        }
        "HighlightTexture" => {
            button.highlight_texture.as_deref() == resolved_path
                && button.highlight_tex_coords == tex_coords
        }
        "PushedTexture" => {
            button.pushed_texture.as_deref() == resolved_path
                && button.pushed_tex_coords == tex_coords
        }
        "DisabledTexture" => {
            button.disabled_texture.as_deref() == resolved_path
                && button.disabled_tex_coords == tex_coords
        }
        "CheckedTexture" => button.checked_texture.as_deref() == resolved_path,
        "DisabledCheckedTexture" => button.disabled_checked_texture.as_deref() == resolved_path,
        _ => false,
    }
}

fn texture_path_already_applied(
    sim: &SimState,
    button_id: u64,
    parent_key: &str,
    asset: &ResolvedTexturePath,
) -> bool {
    let path = asset.path.as_deref();
    let Some(button) = sim.widgets.get(button_id) else {
        return false;
    };
    let child = button_slot_child(sim, button_id, parent_key);
    button_texture_field_matches(button, parent_key, path, None)
        && child
            .and_then(|child| sim.widgets.get(child))
            .is_some_and(|texture| {
                texture.parent_key.as_deref() == Some(parent_key)
                    && texture.texture.as_deref() == path
                    && texture.atlas.is_none()
                    && texture.color_texture.is_none()
                    && texture.texture_file_data_id == asset.file_data_id
            })
}

fn apply_texture_path(
    state: &mut LuaState,
    button_id: u64,
    parent_key: &str,
    texture_val: Val,
    set_button_field: SetButtonField,
) -> LuaResult<()> {
    let texture = resolve_texture_path_value(state, texture_val);
    let mut sim = borrow_state_mut(state)?;
    if texture_path_already_applied(&sim, button_id, parent_key, &texture) {
        return Ok(());
    }

    let tex_id =
        apply_texture_path_to_widgets(&mut sim, button_id, parent_key, texture, set_button_field);
    drop(sim);
    let _ = sync_slot_field(state, button_id, parent_key, tex_id);
    Ok(())
}

/// Publish the texture under the name of its slot. A field with another written texture stays.
fn sync_slot_field(state: &mut LuaState, button_id: u64, key: &str, tex_id: u64) -> LuaResult<()> {
    let button = frame_ref(state, button_id)?;
    let field = table_get(state, button, key);
    let holder = extract_frame_id(state, field);
    if holder == Some(tex_id) {
        return Ok(());
    }
    let written = holder.is_some_and(|holder| {
        borrow_state(state).is_ok_and(|sim| {
            sim.widgets.get(holder).is_some_and(|texture| {
                texture.is_slot_texture || texture.parent_key.as_deref() == Some(key)
            })
        })
    });
    if written {
        return Ok(());
    }
    sync_child_to_rilua(state, button_id, key, tex_id)
}

fn button_slot_child(
    sim: &crate::lua_api::SimState,
    button_id: u64,
    parent_key: &str,
) -> Option<u64> {
    let button = sim.widgets.get(button_id)?;
    button.children_keys.get(parent_key).copied()
}

/// As `Texture:SetTexture`, but an empty name stays an empty path.
fn resolve_texture_path_value(state: &LuaState, texture_val: Val) -> ResolvedTexturePath {
    let (path, file_data_id) = match val_to_string(state, texture_val) {
        Some(name) if name.is_empty() => (Some(name), None),
        _ => resolve_texture_value(state, texture_val).unwrap_or_default(),
    };
    ResolvedTexturePath { path, file_data_id }
}

fn apply_texture_path_to_widgets(
    sim: &mut crate::lua_api::SimState,
    button_id: u64,
    parent_key: &str,
    texture: ResolvedTexturePath,
    set_button_field: SetButtonField,
) -> u64 {
    if let Some(frame) = sim.widgets.get_mut_visual(button_id) {
        set_button_field(frame, texture.path.clone(), None);
    }

    let tex_id =
        super::super::methods_helpers::get_or_create_button_texture(sim, button_id, parent_key);
    // The coordinates relative to the picture stay (answer 453, part C).
    store_texture_file(sim, tex_id, texture.path, texture.file_data_id);
    tex_id
}

// ── Texture setters ───────────────────────────────────────────────────────────

pub(super) fn set_normal_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let texture = stack_val(state, 2);
    apply_texture_path_to_button(state, id, "NormalTexture", texture, |f, path, coords| {
        f.normal_texture = path;
        f.normal_tex_coords = coords;
    })?;
    Ok(0)
}

pub(super) fn set_highlight_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let texture = stack_val(state, 2);
    apply_texture_path_to_button(state, id, "HighlightTexture", texture, |f, path, coords| {
        f.highlight_texture = path;
        f.highlight_tex_coords = coords;
    })?;
    if texture != Val::Nil {
        finish_highlight_setter(state, id, matches!(texture, Val::Table(_)))?;
    }
    Ok(0)
}

/// The end of each highlight setter (clean-room answer 470, 4.1 to 4.6). The blend mode is the
/// third argument; ADD when it is omitted is INFERRED. A file or an atlas also sets the texture
/// shown in its layer, without a gradient; alpha, desaturation and vertex color stay.
fn finish_highlight_setter(
    state: &mut LuaState,
    button_id: u64,
    is_texture_object: bool,
) -> LuaResult<()> {
    let blend = opt_string(state, 3).map_or("ADD", |name| blend_token(&name).unwrap_or("BLEND"));
    let mut sim = borrow_state_mut(state)?;
    let Some(tex_id) = sim.widgets.button_slot(button_id, "HighlightTexture") else {
        return Ok(());
    };
    let Some(texture) = sim.widgets.get_mut(tex_id) else {
        return Ok(());
    };
    let new_blend = texture.alpha_mode.as_deref() != Some(blend);
    if new_blend {
        texture.alpha_mode = Some(blend.to_string());
        texture.blend_mode = crate::BlendMode::from_token(blend);
    }
    let old_gradient = !is_texture_object && texture.gradient.take().is_some();
    if new_blend || old_gradient {
        sim.widgets.mark_visual_dirty(tex_id);
    }
    if !is_texture_object {
        reset_slot_layer(&mut sim, tex_id, "HighlightTexture");
        sim.set_frame_visible(tex_id, true);
    }
    Ok(())
}

pub(super) fn set_pushed_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let texture = stack_val(state, 2);
    apply_texture_path_to_button(state, id, "PushedTexture", texture, |f, path, coords| {
        f.pushed_texture = path;
        f.pushed_tex_coords = coords;
    })?;
    Ok(0)
}

pub(super) fn set_disabled_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let texture = stack_val(state, 2);
    apply_texture_path_to_button(state, id, "DisabledTexture", texture, |f, path, coords| {
        f.disabled_texture = path;
        f.disabled_tex_coords = coords;
    })?;
    Ok(0)
}

pub(super) fn set_checked_texture(state: &mut LuaState) -> LuaResult<u32> {
    set_check_slot(state, "CheckedTexture", |f, path, _coords| {
        f.checked_texture = path;
    })
}

pub(super) fn set_disabled_checked_texture(state: &mut LuaState) -> LuaResult<u32> {
    set_check_slot(state, "DisabledCheckedTexture", |f, path, _coords| {
        f.disabled_checked_texture = path;
    })
}

/// Both setters end with the update of the two checked textures. Only the present texture object
/// changes nothing (clean-room answer 479, part 3).
fn set_check_slot(state: &mut LuaState, key: &str, set_field: SetButtonField) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let texture = stack_val(state, 2);
    let object = extract_frame_id(state, texture);
    if object.is_some() && object == borrow_state(state)?.widgets.button_slot(id, key) {
        return Ok(0);
    }
    apply_texture_path_to_button(state, id, key, texture, set_field)?;
    borrow_state_mut(state)?.apply_checked_textures(id);
    Ok(0)
}

// ── Atlas setters ─────────────────────────────────────────────────────────────

/// Clean-room answer 453, part C: the coordinates, the size and the points of the slot texture
/// stay, and its layer is set again. An unknown name leaves the image.
fn apply_atlas_setter(
    state: &mut LuaState,
    button_id: u64,
    parent_key: &str,
    atlas_name: &str,
    set_button_field: SetButtonField,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if slot_keeps_atlas(&sim, button_id, parent_key, atlas_name) {
        return Ok(());
    }
    // The button owns a texture region even when atlas pixels are unavailable.
    let tex_id = super::super::methods_helpers::get_or_create_button_texture(
        &mut sim, button_id, parent_key,
    );
    reset_slot_layer(&mut sim, tex_id, parent_key);
    if let Some(lookup) = crate::atlas::get_render_atlas_info(atlas_name) {
        let info = lookup.info;
        let coords = atlas_slot_tex_coords(info);
        let layout = AtlasLayout::default();
        apply_atlas_to_frame(
            &mut sim.widgets,
            tex_id,
            atlas_name,
            &lookup,
            coords,
            layout,
        );
        if let Some(button) = sim.widgets.get_mut_visual(button_id) {
            set_button_field(button, Some(info.file.to_string()), Some(coords));
        }
    }
    drop(sim);
    sync_slot_field(state, button_id, parent_key, tex_id)
}

/// The same atlas again changes nothing, but on the highlight the client has no such early end.
fn slot_keeps_atlas(sim: &SimState, button_id: u64, parent_key: &str, atlas_name: &str) -> bool {
    let present = sim
        .widgets
        .button_slot(button_id, parent_key)
        .and_then(|id| sim.widgets.get(id));
    parent_key != "HighlightTexture"
        && present
            .and_then(|texture| texture.atlas.as_deref())
            .is_some_and(|atlas| atlas.eq_ignore_ascii_case(atlas_name))
}

fn reset_slot_layer(sim: &mut SimState, tex_id: u64, parent_key: &str) {
    let layer = slot_draw_layer(parent_key);
    let Some(texture) = sim.widgets.get_mut(tex_id) else {
        return;
    };
    if (texture.draw_layer, texture.draw_sub_layer) == (layer, 0) {
        return;
    }
    texture.draw_layer = layer;
    texture.draw_sub_layer = 0;
    sim.widgets.mark_visual_dirty(tex_id);
    sim.invalidate_strata_buckets();
}

pub(super) fn set_normal_atlas(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(name) = opt_string(state, 2) {
        apply_atlas_setter(state, id, "NormalTexture", &name, |f, file, coords| {
            f.normal_texture = file;
            f.normal_tex_coords = coords;
        })?;
    }
    Ok(0)
}

pub(super) fn set_pushed_atlas(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(name) = opt_string(state, 2) {
        apply_atlas_setter(state, id, "PushedTexture", &name, |f, file, coords| {
            f.pushed_texture = file;
            f.pushed_tex_coords = coords;
        })?;
    }
    Ok(0)
}

pub(super) fn set_disabled_atlas(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(name) = opt_string(state, 2) {
        apply_atlas_setter(state, id, "DisabledTexture", &name, |f, file, coords| {
            f.disabled_texture = file;
            f.disabled_tex_coords = coords;
        })?;
    }
    Ok(0)
}

pub(super) fn set_highlight_atlas(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(name) = opt_string(state, 2) {
        apply_atlas_setter(state, id, "HighlightTexture", &name, |f, file, coords| {
            f.highlight_texture = file;
            f.highlight_tex_coords = coords;
        })?;
        finish_highlight_setter(state, id, false)?;
    }
    Ok(0)
}

// ── Clear methods ─────────────────────────────────────────────────────────────

fn clear_button_field(button: &mut crate::widget::Frame, parent_key: &str) {
    match parent_key {
        "NormalTexture" => {
            button.normal_texture = None;
            button.normal_tex_coords = None;
        }
        "HighlightTexture" => {
            button.highlight_texture = None;
            button.highlight_tex_coords = None;
        }
        "PushedTexture" => {
            button.pushed_texture = None;
            button.pushed_tex_coords = None;
        }
        "DisabledTexture" => {
            button.disabled_texture = None;
            button.disabled_tex_coords = None;
        }
        "CheckedTexture" => {
            button.checked_texture = None;
            button.checked_tex_coords = None;
        }
        "DisabledCheckedTexture" => {
            button.disabled_checked_texture = None;
            button.disabled_checked_tex_coords = None;
        }
        _ => {}
    }
}

fn clear_child_texture(child: &mut crate::widget::Frame) {
    child.texture = None;
    child.texture_file_data_id = None;
    child.tex_coords = None;
    child.tex_coords_quad = None;
    child.atlas_tex_coords = None;
    child.atlas = None;
    child.three_slice_h = None;
}

/// Clear the button field and child texture for a given parent_key.
fn clear_button_texture_impl(
    state: &mut LuaState,
    button_id: u64,
    parent_key: &str,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(button) = sim.widgets.get_mut_visual(button_id) {
        clear_button_field(button, parent_key);
    }
    let child_id = sim
        .widgets
        .get(button_id)
        .and_then(|b| b.children_keys.get(parent_key).copied());
    if let Some(cid) = child_id {
        if let Some(child) = sim.widgets.get_mut_visual(cid) {
            clear_child_texture(child);
        }
    }
    sim.widgets.mark_rect_dirty(button_id);
    Ok(())
}

pub(super) fn clear_normal_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    clear_button_texture_impl(state, id, "NormalTexture")?;
    Ok(0)
}

pub(super) fn clear_highlight_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    clear_button_texture_impl(state, id, "HighlightTexture")?;
    Ok(0)
}

pub(super) fn clear_pushed_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    clear_button_texture_impl(state, id, "PushedTexture")?;
    Ok(0)
}

pub(super) fn clear_disabled_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    clear_button_texture_impl(state, id, "DisabledTexture")?;
    Ok(0)
}

// ── Three-slice texture methods ───────────────────────────────────────────────

pub(super) fn set_left_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let path = opt_string(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.left_texture = path;
    }
    Ok(0)
}

pub(super) fn set_middle_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let path = opt_string(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.middle_texture = path;
    }
    Ok(0)
}

pub(super) fn set_right_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let path = opt_string(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.right_texture = path;
    }
    Ok(0)
}
