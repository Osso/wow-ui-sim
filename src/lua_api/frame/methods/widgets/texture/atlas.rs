//! Atlas and texture-resolve methods.

use super::super::shared::opt_bool;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, frame_id_from_stack, val_to_string,
};
use crate::lua_bridge::stack_val;
use crate::widget::WrapMode;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn set_atlas(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if state.top.saturating_sub(state.base) < 2 {
        return set_atlas_usage_error();
    }
    let input = stack_val(state, 2);
    let (atlas_value, secret) =
        crate::lua_api::frame::methods::secret_origin::unwrap_input(state, input)?;
    let atlas_name = match atlas_value {
        Val::Str(_) => val_to_string(state, atlas_value),
        Val::Nil => Some(String::new()),
        Val::Num(element_id) if element_id > 0.0 => {
            crate::atlas::get_atlas_name_by_element_id(element_id as u32).map(str::to_string)
        }
        Val::Num(_) => None,
        _ => return set_atlas_usage_error(),
    };
    let Some(atlas_name) = atlas_name else {
        return push_atlas_application_result(state, false);
    };
    let use_atlas_size = opt_bool(state, 3).unwrap_or(false);
    let wrap_modes = [6, 7].map(|index| wrap_mode_arg(state, index));
    let applied = apply_atlas_name(state, id, atlas_name, use_atlas_size, wrap_modes, secret)?;
    if input == Val::Nil {
        return Ok(0);
    }
    push_atlas_application_result(state, applied)
}

/// Same rule as SetTexture: a call that leaves every stored value as it was
/// marks no redraw.
fn apply_atlas_name(
    state: &LuaState,
    id: u64,
    atlas_name: String,
    use_atlas_size: bool,
    wrap_modes: [Option<WrapMode>; 2],
    secret: bool,
) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let widgets = &mut sim.widgets;
    let before = widgets.get(id).map(atlas_region_state);
    // Every atlas replaces the file size, which can be the layout size of a line.
    if widgets
        .get(id)
        .is_some_and(|frame| frame.texture_source_dimensions.is_some())
    {
        widgets.mark_rect_dirty(id);
    }
    if let Some(frame) = widgets.get_mut(id) {
        frame.secret_texture = secret;
    }
    let applied = write_atlas_name(widgets, id, atlas_name, use_atlas_size, wrap_modes);
    if widgets.get(id).map(atlas_region_state) != before {
        widgets.mark_visual_dirty(id);
    }
    Ok(applied)
}

/// The stored values of a region that SetAtlas can write.
fn atlas_region_state(frame: &crate::widget::Frame) -> impl PartialEq + use<> {
    (
        (frame.atlas.clone(), frame.texture.clone()),
        (frame.texture_file_data_id, frame.texture_source_dimensions),
        (
            frame.tex_coords,
            frame.tex_coords_quad,
            frame.atlas_tex_coords,
        ),
        (frame.wrap_modes, frame.horiz_tile, frame.vert_tile),
        (frame.texture_slice_margins, frame.texture_slice_mode),
        (frame.width, frame.height, frame.secret_texture),
    )
}

fn write_atlas_name(
    widgets: &mut crate::widget::WidgetRegistry,
    id: u64,
    atlas_name: String,
    use_atlas_size: bool,
    wrap_modes: [Option<WrapMode>; 2],
) -> bool {
    if atlas_name.trim().is_empty() {
        clear_atlas_texture(widgets, id);
        return false;
    }
    let Some(lookup) = crate::atlas::get_render_atlas_info(&atlas_name) else {
        store_unknown_atlas(widgets, id, atlas_name);
        return false;
    };
    if let Some(frame) = widgets.get_mut(id) {
        for (current, given) in frame.wrap_modes.iter_mut().zip(wrap_modes) {
            *current = given.unwrap_or(*current);
        }
    }
    apply_atlas(widgets, id, &atlas_name, &lookup, use_atlas_size);
    true
}

fn store_unknown_atlas(widgets: &mut crate::widget::WidgetRegistry, id: u64, atlas_name: String) {
    if let Some(frame) = widgets.get_mut(id) {
        frame.atlas = Some(atlas_name);
        frame.texture = None;
        frame.texture_source_dimensions = None;
        frame.tex_coords = None;
        frame.atlas_tex_coords = None;
    }
}

fn push_atlas_application_result(state: &mut LuaState, applied: bool) -> LuaResult<u32> {
    // Simulator compatibility policy for cached TextureKit visibility consumers.
    // Generated docs/Wowless omit returns; native parity is not established.
    // See docs/specs/texture-atlas-application-result.md.
    state.push(Val::Bool(applied));
    Ok(1)
}

fn set_atlas_usage_error() -> LuaResult<u32> {
    Err(runtime_error(
        "SetAtlas(): Usage: (\"atlasName\"[, useAtlasSize, filterMode, resetTexCoords, \
         wrapModeHorizontal, wrapModeVertical])",
    ))
}

fn clear_atlas_texture(widgets: &mut crate::widget::WidgetRegistry, id: u64) {
    let parent_info = collect_parent_slot(widgets, id);
    if let Some(frame) = widgets.get_mut(id) {
        frame.atlas = None;
        frame.texture = None;
        frame.texture_source_dimensions = None;
        frame.tex_coords = None;
        frame.atlas_tex_coords = None;
    }
    if let Some((parent_id, parent_key)) = parent_info {
        write_button_slot(widgets, parent_id, &parent_key, None);
    }
}

/// Write the atlas onto the child frame, then mirror the slot into the
/// parent button's matching texture slot when applicable.
fn apply_atlas(
    widgets: &mut crate::widget::WidgetRegistry,
    id: u64,
    atlas_name: &str,
    lookup: &crate::atlas::AtlasLookup,
    use_atlas_size: bool,
) {
    let info = lookup.info;
    let tex_coords = atlas_slot_tex_coords(info);
    let parent_info = collect_parent_slot(widgets, id);
    apply_atlas_to_frame(widgets, id, atlas_name, lookup, tex_coords, use_atlas_size);
    if let Some((parent_id, parent_key)) = parent_info {
        let slot = Some((info.file, tex_coords));
        write_button_slot(widgets, parent_id, &parent_key, slot);
        // The highlight keeps its shown state: the renderer draws it on hover,
        // and a layout frame counts its rect.
        if parent_key != "HighlightTexture" {
            let should_show = button_texture_should_show(widgets, parent_id, &parent_key);
            widgets.set_visible(id, should_show);
        }
    }
}

/// Atlas slot UV box `(left, right, top, bottom)` for the matched atlas entry.
fn atlas_slot_tex_coords(info: &crate::atlas::AtlasInfo) -> (f32, f32, f32, f32) {
    (
        info.left_tex_coord,
        info.right_tex_coord,
        info.top_tex_coord,
        info.bottom_tex_coord,
    )
}

/// A standard texture slot on a Button or CheckButton. Custom parentKeys
/// and non-button parents keep their own visibility when an atlas changes.
fn collect_parent_slot(widgets: &crate::widget::WidgetRegistry, id: u64) -> Option<(u64, String)> {
    let frame = widgets.get(id)?;
    let parent_id = frame.parent_id?;
    let parent_key = frame.parent_key.as_deref()?;
    let parent = widgets.get(parent_id)?;
    if !matches!(
        parent.widget_type,
        crate::widget::WidgetType::Button | crate::widget::WidgetType::CheckButton
    ) || !matches!(
        parent_key,
        "NormalTexture"
            | "PushedTexture"
            | "HighlightTexture"
            | "DisabledTexture"
            | "CheckedTexture"
            | "DisabledCheckedTexture"
    ) {
        return None;
    }
    Some((parent_id, parent_key.to_string()))
}

fn is_rotating_statusbar_bar(widgets: &crate::widget::WidgetRegistry, id: u64) -> bool {
    widgets
        .get(id)
        .and_then(|frame| widgets.get(frame.parent_id?))
        .is_some_and(|bar| bar.statusbar_rotates_texture && bar.statusbar_bar_id == Some(id))
}

/// Write atlas name, source texture, and atlas UVs into the child frame.
/// When `use_atlas_size` is true, also resize the frame to the slot dimensions.
/// The caller marks the redraw.
pub(crate) fn apply_atlas_to_frame(
    widgets: &mut crate::widget::WidgetRegistry,
    id: u64,
    atlas_name: &str,
    lookup: &crate::atlas::AtlasLookup,
    tex_coords: (f32, f32, f32, f32),
    use_atlas_size: bool,
) {
    let rotating_bar = is_rotating_statusbar_bar(widgets, id);
    let Some(frame) = widgets.get_mut(id) else {
        return;
    };
    let info = lookup.info;
    store_atlas_source(frame, atlas_name, info.file, tex_coords);
    // The quad of a rotating status bar holds the rotation, not SetTexCoord.
    if !rotating_bar {
        frame.tex_coords_quad = None;
    }
    replace_tile_and_slice_state(frame, info);
    if use_atlas_size {
        let width = lookup.width() as f32;
        let height = lookup.height() as f32;
        if frame.width != width || frame.height != height {
            frame.set_size(width, height);
            widgets.mark_rect_dirty(id);
        }
    }
}

fn store_atlas_source(
    frame: &mut crate::widget::Frame,
    atlas_name: &str,
    file: &str,
    tex_coords: (f32, f32, f32, f32),
) {
    frame.atlas = Some(atlas_name.to_string());
    frame.texture = Some(file.to_string());
    frame.texture_file_data_id = None;
    frame.texture_source_dimensions = None;
    frame.tex_coords = Some(tex_coords);
    frame.atlas_tex_coords = Some(tex_coords);
}

fn replace_tile_and_slice_state(frame: &mut crate::widget::Frame, info: &crate::atlas::AtlasInfo) {
    frame.horiz_tile = info.tiles_horizontally;
    frame.vert_tile = info.tiles_vertically;
    if info.tiles_horizontally {
        frame.wrap_modes[0] = WrapMode::Repeat;
    }
    if info.tiles_vertically {
        frame.wrap_modes[1] = WrapMode::Repeat;
    }
    // A successful SetAtlas replaces the slice state. Slice metadata of the new
    // atlas is read from the atlas itself.
    frame.texture_slice_margins = (0.0, 0.0, 0.0, 0.0);
    frame.texture_slice_mode = 0;
}

type SlotFields<'a> = (&'a mut Option<String>, &'a mut Option<(f32, f32, f32, f32)>);

/// The texture and UV fields of the Button slot that `parent_key` names.
fn button_slot_fields<'a>(
    button: &'a mut crate::widget::Frame,
    parent_key: &str,
) -> Option<SlotFields<'a>> {
    let b = button;
    Some(match parent_key {
        "NormalTexture" => (&mut b.normal_texture, &mut b.normal_tex_coords),
        "PushedTexture" => (&mut b.pushed_texture, &mut b.pushed_tex_coords),
        "HighlightTexture" => (&mut b.highlight_texture, &mut b.highlight_tex_coords),
        "DisabledTexture" => (&mut b.disabled_texture, &mut b.disabled_tex_coords),
        "CheckedTexture" => (&mut b.checked_texture, &mut b.checked_tex_coords),
        "DisabledCheckedTexture" => (
            &mut b.disabled_checked_texture,
            &mut b.disabled_checked_tex_coords,
        ),
        _ => return None,
    })
}

/// Mirror a child's atlas into the parent Button's slot, or clear the slot.
fn write_button_slot(
    widgets: &mut crate::widget::WidgetRegistry,
    parent_id: u64,
    parent_key: &str,
    value: Option<(&str, (f32, f32, f32, f32))>,
) {
    let Some((texture, tex_coords)) = widgets
        .get_mut(parent_id)
        .and_then(|button| button_slot_fields(button, parent_key))
    else {
        return;
    };
    let (path, coords) = value.unzip();
    if texture.as_deref() != path || *tex_coords != coords {
        *texture = path.map(str::to_string);
        *tex_coords = coords;
        widgets.mark_visual_dirty(parent_id);
    }
}

fn button_texture_should_show(
    widgets: &crate::widget::WidgetRegistry,
    button_id: u64,
    parent_key: &str,
) -> bool {
    let (enabled, checked, button_state) = widgets
        .get(button_id)
        .map(|frame| {
            let enabled = frame
                .attributes
                .get("__enabled")
                .and_then(|value| match value {
                    crate::widget::AttributeValue::Boolean(flag) => Some(*flag),
                    _ => None,
                })
                .unwrap_or(true);
            let checked = frame
                .attributes
                .get("__checked")
                .and_then(|value| match value {
                    crate::widget::AttributeValue::Boolean(flag) => Some(*flag),
                    _ => None,
                })
                .unwrap_or(false);
            (enabled, checked, frame.button_state)
        })
        .unwrap_or((true, false, 0));

    match parent_key {
        "NormalTexture" => enabled && button_state == 0,
        "PushedTexture" => enabled && button_state == 1,
        "DisabledTexture" => !enabled,
        "CheckedTexture" => enabled && checked,
        "DisabledCheckedTexture" => !enabled && checked,
        _ => true,
    }
}

fn unwrap_set_texture_input(state: &LuaState, value: Val) -> LuaResult<(Val, bool)> {
    if !cfg!(feature = "forbidden-aspects") {
        return crate::lua_api::frame::methods::secret_origin::unwrap_input(state, value);
    }
    if !rilua::table_security::is_secret_value(state, value) {
        return crate::lua_api::frame::methods::secret_origin::unwrap_input(state, value);
    }
    match rilua::table_security::secret_payload_kind(state, value) {
        Some(rilua::table_security::SecretPayloadKind::Number) => {
            let value =
                rilua::table_security::inspect_host_secret_number(state, value, |number| {
                    Ok(Val::Num(number))
                })?;
            Ok((value, true))
        }
        Some(rilua::table_security::SecretPayloadKind::Nil) => Ok((Val::Nil, true)),
        Some(rilua::table_security::SecretPayloadKind::String)
            if !rilua::api::state_is_secure(state) =>
        {
            Err(runtime_error(
                "Cannot set texture to a secret string value.",
            ))
        }
        _ => crate::lua_api::frame::methods::secret_origin::unwrap_input(state, value),
    }
}

pub(super) fn set_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (texture_val, secret) = unwrap_set_texture_input(state, stack_val(state, 2))?;
    let resolved = resolve_texture_value(state, texture_val);
    if secret && resolved.is_none() {
        return Err(runtime_error(
            "secret texture must contain a file ID, path, or nil",
        ));
    }
    let Some((path, file_data_id)) = resolved else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let success = check_texture_assignment(state, id, path.as_deref(), file_data_id, secret)?;
    let wrap_modes = [3, 4].map(|index| wrap_mode_arg(state, index).unwrap_or_default());
    let assignment = TextureAssignment {
        path,
        file_data_id,
        secret,
        wrap_modes,
    };
    store_texture(&mut *borrow_state_mut(state)?, id, assignment);
    state.push(Val::Bool(success));
    Ok(1)
}

struct TextureAssignment {
    path: Option<String>,
    file_data_id: Option<i64>,
    secret: bool,
    wrap_modes: [WrapMode; 2],
}

/// Whether the source resolves. A secret source fails on an object that refuses secrets.
fn check_texture_assignment(
    state: &LuaState,
    id: u64,
    path: Option<&str>,
    file_data_id: Option<i64>,
    secret: bool,
) -> LuaResult<bool> {
    let sim = borrow_state(state)?;
    let refuses_secrets = sim
        .widgets
        .get(id)
        .is_some_and(|frame| frame.prevent_secret_values);
    if secret && refuses_secrets {
        return Err(runtime_error(
            "Attempt to set secret values on an object that prevents secret values",
        ));
    }
    Ok(texture_source_resolves(path, file_data_id, &sim))
}

fn store_texture(
    sim: &mut crate::lua_api::state::SimState,
    id: u64,
    assignment: TextureAssignment,
) {
    let dimensions = load_assignment_dimensions(sim, id, assignment.path.as_deref());
    let Some(frame) = sim.widgets.get_mut(id) else {
        return;
    };
    let old_dimensions = frame.texture_source_dimensions;
    let had_render_source = texture_has_render_source(frame);
    let has_render_source = assignment.path.is_some() || assignment.file_data_id.is_some();
    // Re-applying the current texture leaves the region as drawn.
    if !assign_texture(frame, assignment, dimensions) {
        return;
    }
    let order_changed = !had_render_source && has_render_source;
    if order_changed {
        frame.region_order = crate::widget::next_region_order();
    }
    sim.widgets.mark_visual_dirty(id);
    if old_dimensions != dimensions {
        sim.widgets.mark_rect_dirty(id);
    }
    if order_changed {
        sim.invalidate_strata_buckets();
    }
}

/// Write the texture source and return whether the drawn state changed.
fn assign_texture(
    frame: &mut crate::widget::Frame,
    mut assignment: TextureAssignment,
    dimensions: Option<(u32, u32)>,
) -> bool {
    // Clearing the texture keeps its wrap modes.
    if assignment.path.is_none() && assignment.file_data_id.is_none() {
        assignment.wrap_modes = frame.wrap_modes;
    }
    let changed = texture_assignment_changed(frame, &assignment)
        || frame.texture_source_dimensions != dimensions;
    frame.texture = assignment.path;
    frame.texture_source_dimensions = dimensions;
    frame.texture_file_data_id = assignment.file_data_id;
    frame.secret_texture = assignment.secret;
    frame.wrap_modes = assignment.wrap_modes;
    frame.color_texture = None;
    clear_atlas_owned_tex_coords(frame);
    frame.atlas = None;
    frame.atlas_tex_coords = None;
    changed
}

pub(super) fn load_texture_source_dimensions(
    state: &LuaState,
    frame_id: u64,
) -> Option<(u32, u32)> {
    let sim = borrow_state(state).ok()?;
    let path = sim.widgets.get(frame_id)?.texture.as_deref()?;
    load_texture_dimensions_from_source(&sim, path)
}

/// The file size that the region needs: to slice a texture, or as the layout
/// size of a line.
fn load_assignment_dimensions(
    sim: &crate::lua_api::state::SimState,
    frame_id: u64,
    path: Option<&str>,
) -> Option<(u32, u32)> {
    let frame = sim.widgets.get(frame_id)?;
    let is_line = frame.widget_type == crate::widget::WidgetType::Line;
    if !is_line && frame.texture_slice_margins == (0.0, 0.0, 0.0, 0.0) {
        return None;
    }
    load_texture_dimensions_from_source(sim, path?)
}

fn load_texture_dimensions_from_source(
    sim: &crate::lua_api::state::SimState,
    path: &str,
) -> Option<(u32, u32)> {
    let manager = sim.texture_manager();
    let dimensions = manager.borrow_mut().get_or_load_texture_size(path);
    dimensions
}

fn texture_source_resolves(
    path: Option<&str>,
    file_data_id: Option<i64>,
    sim: &crate::lua_api::state::SimState,
) -> bool {
    if file_data_id
        .and_then(|id| u32::try_from(id).ok())
        .and_then(crate::manifest_interface_data::get_texture_path)
        .is_some()
    {
        return true;
    }
    let fdid_path = file_data_id
        .and_then(|id| u32::try_from(id).ok())
        .and_then(crate::texture::file_data_id_texture_path);
    let Some(path) = path.or(fdid_path.as_deref()) else {
        return false;
    };
    if crate::limited_listfile::lookup_texture_path(path).is_some() {
        return true;
    }
    let texture_manager = sim.texture_manager();
    let textures = texture_manager.borrow();
    textures
        .resolve_path(&crate::texture::normalize_wow_path(path))
        .is_some()
}

fn texture_has_render_source(frame: &crate::widget::Frame) -> bool {
    frame.texture.is_some()
        || frame.texture_file_data_id.is_some()
        || frame.color_texture.is_some()
        || frame.atlas.is_some()
        || frame.atlas_tex_coords.is_some()
}

fn texture_assignment_changed(
    frame: &crate::widget::Frame,
    assignment: &TextureAssignment,
) -> bool {
    frame.texture != assignment.path
        || frame.texture_file_data_id != assignment.file_data_id
        || frame.secret_texture != assignment.secret
        || frame.wrap_modes != assignment.wrap_modes
        || frame.color_texture.is_some()
        || frame.atlas.is_some()
        || frame.atlas_tex_coords.is_some()
}

/// `true` selects REPEAT and `false` CLAMP. INFERRED: an unknown name selects CLAMP.
fn wrap_mode_arg(state: &LuaState, index: i32) -> Option<WrapMode> {
    match stack_val(state, index) {
        Val::Nil => None,
        Val::Bool(true) => Some(WrapMode::Repeat),
        value => {
            let mode = val_to_string(state, value).and_then(|name| WrapMode::from_wow_str(&name));
            Some(mode.unwrap_or_default())
        }
    }
}

fn clear_atlas_owned_tex_coords(frame: &mut crate::widget::Frame) {
    if frame.atlas.is_none() {
        return;
    }
    if frame.tex_coords == frame.atlas_tex_coords {
        frame.tex_coords = None;
    }
}

pub(crate) fn resolve_texture_value(
    state: &LuaState,
    value: Val,
) -> Option<(Option<String>, Option<i64>)> {
    match value {
        Val::Str(_) => Some(resolve_texture_string(state, value)),
        Val::Num(number) if number == 0.0 => Some((None, None)),
        Val::Num(number) => {
            let file_data_id = number as u32;
            Some((
                Some(resolve_file_data_id_path(file_data_id)),
                Some(file_data_id as i64),
            ))
        }
        Val::Nil => Some((None, None)),
        _ => None,
    }
}

fn resolve_texture_string(state: &LuaState, value: Val) -> (Option<String>, Option<i64>) {
    let Some(raw) = val_to_string(state, value) else {
        return (None, None);
    };
    if raw.trim().is_empty() {
        return (None, None);
    }
    let Ok(file_data_id) = raw.parse::<u32>() else {
        let file_data_id = crate::limited_listfile::lookup_texture_path(&raw);
        return (Some(raw), file_data_id.map(i64::from));
    };
    (
        Some(resolve_file_data_id_path(file_data_id)),
        Some(file_data_id as i64),
    )
}

fn resolve_file_data_id_path(file_data_id: u32) -> String {
    crate::manifest_interface_data::get_texture_path(file_data_id)
        .map(|path| format!("Interface\\{}", path.replace('/', "\\")))
        .unwrap_or_else(|| file_data_id.to_string())
}

pub(super) fn get_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    crate::lua_api::frame::methods::secret_origin::require_texture_readable(state, id)?;
    let (file_id, path) = {
        let sim = borrow_state(state)?;
        let frame = sim.widgets.get(id);
        (
            frame.and_then(|frame| frame.texture_file_data_id),
            frame.and_then(|frame| frame.texture.clone()),
        )
    };
    let value = if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        path.as_deref()
            .map(|filename| create_string(state, filename))
            .unwrap_or(Val::Nil)
    } else if let Some(file_id) = file_id {
        Val::Num(file_id as f64)
    } else if let Some(path) = path {
        create_string(state, &path)
    } else {
        Val::Nil
    };
    state.push(value);
    Ok(1)
}

pub(super) fn get_file_width(state: &mut LuaState) -> LuaResult<u32> {
    let (width, _) = load_texture_file_dimensions(state)?;
    state.push(Val::Num(f64::from(width)));
    Ok(1)
}

pub(super) fn get_file_height(state: &mut LuaState) -> LuaResult<u32> {
    let (_, height) = load_texture_file_dimensions(state)?;
    state.push(Val::Num(f64::from(height)));
    Ok(1)
}

fn load_texture_file_dimensions(state: &mut LuaState) -> LuaResult<(u32, u32)> {
    let id = frame_id_from_stack(state, 1)?;
    crate::lua_api::frame::methods::secret_origin::require_texture_readable(state, id)?;
    let (path, file_id, addon_paths) = {
        let sim = borrow_state(state)?;
        let frame = sim
            .widgets
            .get(id)
            .filter(|frame| frame.color_texture.is_none());
        (
            frame.and_then(|frame| frame.texture.clone()),
            frame.and_then(|frame| frame.texture_file_data_id),
            sim.addon_base_paths.clone(),
        )
    };
    let Some(path) = resolve_texture_source_path(path, file_id) else {
        return Ok((0, 0));
    };
    // A per-call CPU-only manager reads metadata, never RGBA pixels. Its size
    // cache is discarded; separate getters can repeat file-header I/O.
    let mut textures = crate::texture::TextureManager::new().with_addons_paths(addon_paths);
    Ok(textures.get_or_load_texture_size(&path).unwrap_or((0, 0)))
}

fn resolve_texture_source_path(path: Option<String>, file_id: Option<i64>) -> Option<String> {
    // The stored path is authoritative for atlas assignments, which may retain
    // an earlier file ID. Numeric sources use SetTexture's manifest route.
    match path {
        Some(path) => Some(match path.parse::<u32>() {
            Ok(file_id) => resolve_file_data_id_path(file_id),
            Err(_) => path,
        }),
        None => file_id
            .and_then(|file_id| u32::try_from(file_id).ok())
            .map(resolve_file_data_id_path),
    }
}

pub(super) fn get_texture_file_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    crate::lua_api::frame::methods::secret_origin::require_texture_readable(state, id)?;
    let file_id = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.texture_file_data_id);
    match file_id {
        Some(file_id) => state.push(Val::Num(file_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub(super) fn get_texture_file_path(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    crate::lua_api::frame::methods::secret_origin::require_texture_readable(state, id)?;
    let path = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.texture.clone());
    match path {
        Some(path) => {
            let path_val = create_string(state, &path);
            state.push(path_val);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub(super) fn get_atlas(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    crate::lua_api::frame::methods::secret_origin::require_texture_readable(state, id)?;
    let atlas = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.atlas.clone());
    match atlas {
        Some(atlas) => {
            let atlas_val = create_string(state, &atlas);
            state.push(atlas_val);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}
