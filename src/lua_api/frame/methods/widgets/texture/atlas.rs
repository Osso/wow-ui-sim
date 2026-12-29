//! Atlas and texture-resolve methods.

use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, frame_id_from_stack, val_to_string,
};
use crate::lua_bridge::stack_val;
use crate::widget::{TextureFilter, WrapMode};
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
        return Ok(0);
    };
    let request = read_atlas_request(state, atlas_name, secret);
    // `true`, or no value when no atlas was applied (clean-room answer 453, part B).
    if !apply_atlas_name(state, id, request)? {
        return Ok(0);
    }
    state.push(Val::Bool(true));
    Ok(1)
}

struct AtlasRequest {
    name: String,
    layout: AtlasLayout,
    secret: bool,
}

/// The arguments of `SetAtlas` after the atlas itself. The two flags are Lua truth values
/// (`resetTexCoords`: clean-room answer 450, part 4; `useAtlasSize`: INFERRED).
fn read_atlas_request(state: &LuaState, name: String, secret: bool) -> AtlasRequest {
    AtlasRequest {
        name,
        layout: AtlasLayout {
            use_atlas_size: stack_val(state, 3).is_truthy(),
            texture_filter: Some(texture_filter_arg(state, 4)),
            reset_tex_coords: stack_val(state, 5).is_truthy(),
            wrap_modes: [6, 7].map(|index| wrap_mode_arg(state, index)),
        },
        secret,
    }
}

fn apply_atlas_name(state: &LuaState, id: u64, request: AtlasRequest) -> LuaResult<bool> {
    let lookup = crate::atlas::get_render_atlas_info(&request.name);
    let blank = request.name.trim().is_empty();
    // An unresolved name changes nothing.
    if lookup.is_none() && !blank {
        return Ok(false);
    }
    let mut sim = borrow_state_mut(state)?;
    let widgets = &mut sim.widgets;
    if let Some(frame) = widgets.get_mut(id)
        && frame.secret_texture != request.secret
    {
        frame.secret_texture = request.secret;
        widgets.mark_visual_dirty(id);
    }
    // Every atlas replaces the file size, which can be the layout size of a line.
    if widgets
        .get(id)
        .is_some_and(|frame| frame.texture_source_dimensions.is_some())
    {
        widgets.mark_rect_dirty(id);
    }
    let Some(lookup) = lookup.filter(|_| !blank) else {
        clear_atlas_texture(widgets, id);
        return Ok(false);
    };
    apply_atlas(widgets, id, &request.name, &lookup, request.layout);
    Ok(true)
}

/// The arguments of `SetAtlas` after the name; without a filter the present one stays.
#[derive(Clone, Copy, Default)]
pub(crate) struct AtlasLayout {
    use_atlas_size: bool,
    /// Without it the coordinates stay, relative to the new entry.
    reset_tex_coords: bool,
    wrap_modes: [Option<WrapMode>; 2],
    texture_filter: Option<TextureFilter>,
}

/// The drawn fields that `SetAtlas` writes on a texture, except names, secret flag and size.
#[derive(Clone, Copy, PartialEq)]
struct TextureState {
    file_data_id: Option<i64>,
    color: Option<crate::widget::Color>,
    source_dimensions: Option<(u32, u32)>,
    tex_coords: [Option<(f32, f32, f32, f32)>; 2],
    tex_coords_quad: Option<[f32; 8]>,
    tiles: [bool; 2],
    wrap_modes: [WrapMode; 2],
    texture_filter: TextureFilter,
    slice: ((f32, f32, f32, f32), i32),
}

impl TextureState {
    fn of(frame: &crate::widget::Frame) -> Self {
        Self {
            file_data_id: frame.texture_file_data_id,
            color: frame.color_texture,
            source_dimensions: frame.texture_source_dimensions,
            tex_coords: [frame.tex_coords, frame.atlas_tex_coords],
            tex_coords_quad: frame.tex_coords_quad,
            tiles: [frame.horiz_tile, frame.vert_tile],
            wrap_modes: frame.wrap_modes,
            texture_filter: frame.texture_filter,
            slice: (frame.texture_slice_margins, frame.texture_slice_mode),
        }
    }
}

/// Absent wrap modes stay, and an atlas that tiles repeats on that axis. The
/// filter stays for the same atlas and wrap modes, where the native client
/// returns early (INFERRED: the asset of `SetAtlas` is the atlas member).
fn store_atlas_sampling(
    frame: &mut crate::widget::Frame,
    atlas_name: &str,
    layout: AtlasLayout,
    info: &crate::atlas::AtlasInfo,
) {
    let tiles = [info.tiles_horizontally, info.tiles_vertically];
    let wrap_modes = std::array::from_fn(|axis| {
        if tiles[axis] {
            WrapMode::Repeat
        } else {
            layout.wrap_modes[axis].unwrap_or(frame.wrap_modes[axis])
        }
    });
    let same_atlas = frame
        .atlas
        .as_deref()
        .is_some_and(|atlas| atlas.eq_ignore_ascii_case(atlas_name));
    if !same_atlas || frame.wrap_modes != wrap_modes {
        frame.texture_filter = layout.texture_filter.unwrap_or(frame.texture_filter);
    }
    frame.wrap_modes = wrap_modes;
}

/// Write the atlas and texture names and the fields that `write` sets. The frame is drawn
/// again only when one of them changes; an equal name makes no new string.
fn write_texture_state(
    widgets: &mut crate::widget::WidgetRegistry,
    id: u64,
    [atlas, texture]: [Option<&str>; 2],
    write: impl FnOnce(&mut crate::widget::Frame),
) {
    let Some(frame) = widgets.get_mut(id) else {
        return;
    };
    let before = TextureState::of(frame);
    write(frame);
    let renamed = replace_name(&mut frame.atlas, atlas) | replace_name(&mut frame.texture, texture);
    if renamed || before != TextureState::of(frame) {
        widgets.mark_visual_dirty(id);
    }
}

/// Whether `current` changed.
fn replace_name(current: &mut Option<String>, new: Option<&str>) -> bool {
    let changed = current.as_deref() != new;
    if changed {
        *current = new.map(str::to_owned);
    }
    changed
}

/// The simulator stores the tiling of an atlas entry in the tile flags of the texture, and the
/// client only in the wrap modes (clean-room answer 450, point 6). It ends with the atlas; the
/// flags of `SetHorizTile` and `SetVertTile` stay on an axis that the entry does not tile.
pub(super) fn drop_atlas_tiling(frame: &mut crate::widget::Frame) {
    let atlas = frame
        .atlas
        .as_deref()
        .and_then(crate::atlas::get_render_atlas_info);
    if let Some(atlas) = atlas {
        frame.horiz_tile &= !atlas.info.tiles_horizontally;
        frame.vert_tile &= !atlas.info.tiles_vertically;
    }
}

fn clear_texture_source(frame: &mut crate::widget::Frame) {
    drop_atlas_tiling(frame);
    frame.texture_source_dimensions = None;
    frame.atlas_tex_coords = None;
}

fn set_atlas_usage_error() -> LuaResult<u32> {
    Err(runtime_error(
        "SetAtlas(): Usage: (\"atlasName\"[, useAtlasSize, filterMode, resetTexCoords, \
         wrapModeHorizontal, wrapModeVertical])",
    ))
}

fn clear_atlas_texture(widgets: &mut crate::widget::WidgetRegistry, id: u64) {
    let parent_info = collect_parent_slot(widgets, id);
    write_texture_state(widgets, id, [None, None], clear_texture_source);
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
    layout: AtlasLayout,
) {
    let info = lookup.info;
    let tex_coords = atlas_slot_tex_coords(info);
    let parent_info = collect_parent_slot(widgets, id);
    apply_atlas_to_frame(widgets, id, atlas_name, lookup, tex_coords, layout);
    if let Some((parent_id, parent_key)) = parent_info {
        let content = Some((info.file, tex_coords));
        write_button_slot(widgets, parent_id, &parent_key, content);
        // The highlight keeps its shown state: the renderer draws it on hover,
        // and a layout frame counts its rect.
        if parent_key != "HighlightTexture" {
            let should_show = button_texture_should_show(widgets, parent_id, &parent_key);
            widgets.set_visible(id, should_show);
        }
    }
}

/// Atlas slot UV box `(left, right, top, bottom)` for the matched atlas entry.
pub(crate) fn atlas_slot_tex_coords(info: &crate::atlas::AtlasInfo) -> (f32, f32, f32, f32) {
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
    ) || widgets.is_other_button_slot(parent_id, parent_key, id)
    {
        return None;
    }
    Some((parent_id, parent_key.to_string()))
}

/// Write atlas name, source texture, and atlas UVs into the child frame.
/// When `layout.use_atlas_size` is true, also resize the frame to the slot dimensions.
pub(crate) fn apply_atlas_to_frame(
    widgets: &mut crate::widget::WidgetRegistry,
    id: u64,
    atlas_name: &str,
    lookup: &crate::atlas::AtlasLookup,
    tex_coords: (f32, f32, f32, f32),
    layout: AtlasLayout,
) {
    let info = lookup.info;
    let names = [Some(atlas_name), Some(info.file)];
    write_texture_state(widgets, id, names, |frame| {
        frame.texture_file_data_id = None;
        frame.color_texture = None;
        frame.texture_source_dimensions = None;
        frame.atlas_tex_coords = Some(tex_coords);
        if layout.reset_tex_coords {
            frame.tex_coords = None;
            frame.tex_coords_quad = None;
        }
        store_atlas_sampling(frame, atlas_name, layout, info);
        replace_tile_and_slice_state(frame, info);
    });
    // Simulator choice: the next frame update of a bar crops the new picture of its fill.
    widgets.mark_statusbar_of_fill(id);
    if layout.use_atlas_size {
        resize_to_atlas(widgets, id, lookup);
    }
}

fn resize_to_atlas(
    widgets: &mut crate::widget::WidgetRegistry,
    id: u64,
    lookup: &crate::atlas::AtlasLookup,
) {
    let (width, height) = (lookup.width(), lookup.height());
    let Some(frame) = widgets.get_mut(id) else {
        return;
    };
    if frame.width != width || frame.height != height {
        frame.set_size(width, height);
        widgets.mark_rect_dirty(id);
    }
}

fn replace_tile_and_slice_state(frame: &mut crate::widget::Frame, info: &crate::atlas::AtlasInfo) {
    frame.horiz_tile = info.tiles_horizontally;
    frame.vert_tile = info.tiles_vertically;
    // A successful SetAtlas replaces the slice state. Slice metadata of the new
    // atlas is read from the atlas itself.
    frame.texture_slice_margins = (0.0, 0.0, 0.0, 0.0);
    frame.texture_slice_mode = 0;
}

/// The texture and UV fields of a standard button slot.
fn button_slot<'a>(
    button: &'a mut crate::widget::Frame,
    parent_key: &str,
) -> Option<(&'a mut Option<String>, &'a mut Option<(f32, f32, f32, f32)>)> {
    // One deref, so that two fields can be borrowed at once.
    let button = &mut **button;
    let slot = match parent_key {
        "NormalTexture" => (&mut button.normal_texture, &mut button.normal_tex_coords),
        "PushedTexture" => (&mut button.pushed_texture, &mut button.pushed_tex_coords),
        "HighlightTexture" => (
            &mut button.highlight_texture,
            &mut button.highlight_tex_coords,
        ),
        "DisabledTexture" => (
            &mut button.disabled_texture,
            &mut button.disabled_tex_coords,
        ),
        "CheckedTexture" => (&mut button.checked_texture, &mut button.checked_tex_coords),
        "DisabledCheckedTexture" => (
            &mut button.disabled_checked_texture,
            &mut button.disabled_checked_tex_coords,
        ),
        _ => return None,
    };
    Some(slot)
}

/// Mirror the atlas of a child texture into the slot of its button; `None` empties the slot.
/// The button is drawn again only when the slot changes.
fn write_button_slot(
    widgets: &mut crate::widget::WidgetRegistry,
    button_id: u64,
    parent_key: &str,
    content: Option<(&str, (f32, f32, f32, f32))>,
) {
    let button = widgets.get_mut(button_id);
    let Some((texture, tex_coords)) = button.and_then(|frame| button_slot(frame, parent_key))
    else {
        return;
    };
    let (new_texture, new_coords) = content.unzip();
    if replace_name(texture, new_texture) || *tex_coords != new_coords {
        *tex_coords = new_coords;
        widgets.mark_visual_dirty(button_id);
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
        "HighlightTexture" => false,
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
        texture_filter: texture_filter_arg(state, 5),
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
    texture_filter: TextureFilter,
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

/// The file step of `SetTexture` without wrap modes and a filter, for the setters of a button slot
/// and a thumb.
pub(in crate::lua_api::frame::methods) fn store_texture_file(
    sim: &mut crate::lua_api::state::SimState,
    id: u64,
    path: Option<String>,
    file_data_id: Option<i64>,
) {
    let assignment = TextureAssignment {
        path,
        file_data_id,
        secret: false,
        wrap_modes: Default::default(),
        texture_filter: TextureFilter::default(),
    };
    store_texture(sim, id, assignment);
}

/// The atlas that an asset string names. The atlas table has an entry with an empty name.
pub(in crate::lua_api::frame::methods) fn asset_atlas(
    name: &str,
) -> Option<crate::atlas::AtlasLookup> {
    crate::atlas::get_render_atlas_info(name).filter(|_| !name.trim().is_empty())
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
    // Re-applying the current texture leaves the region as drawn.
    if !assign_texture(frame, assignment, dimensions) {
        return;
    }
    sim.widgets.mark_visual_dirty(id);
    if old_dimensions != dimensions {
        sim.widgets.mark_rect_dirty(id);
    }
}

/// Write the texture source and return whether the drawn state changed.
fn assign_texture(
    frame: &mut crate::widget::Frame,
    mut assignment: TextureAssignment,
    dimensions: Option<(u32, u32)>,
) -> bool {
    keep_sampling(frame, &mut assignment);
    let changed = texture_assignment_changed(frame, &assignment)
        || frame.texture_source_dimensions != dimensions;
    frame.texture = assignment.path;
    frame.texture_source_dimensions = dimensions;
    frame.texture_file_data_id = assignment.file_data_id;
    frame.secret_texture = assignment.secret;
    frame.wrap_modes = assignment.wrap_modes;
    frame.texture_filter = assignment.texture_filter;
    frame.color_texture = None;
    drop_atlas_tiling(frame);
    frame.atlas = None;
    frame.atlas_tex_coords = None;
    changed
}

/// Clearing the texture keeps its wrap modes and filter. The native client
/// returns early for the same asset and wrap modes, so the filter stays. A file
/// that replaces an atlas member or a colour is a new asset (INFERRED for the
/// atlas member).
fn keep_sampling(frame: &crate::widget::Frame, assignment: &mut TextureAssignment) {
    if assignment.path.is_none() && assignment.file_data_id.is_none() {
        assignment.wrap_modes = frame.wrap_modes;
        assignment.texture_filter = frame.texture_filter;
        return;
    }
    let same_asset = frame.texture == assignment.path
        && frame.texture_file_data_id == assignment.file_data_id
        && frame.atlas.is_none()
        && frame.color_texture.is_none();
    if same_asset && frame.wrap_modes == assignment.wrap_modes {
        assignment.texture_filter = frame.texture_filter;
    }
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

pub(super) fn texture_source_resolves(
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
    let path = crate::texture::normalize_wow_path(path);
    if crate::limited_listfile::lookup_texture_path(&path).is_some() {
        return true;
    }
    let texture_manager = sim.texture_manager();
    let textures = texture_manager.borrow();
    textures.resolve_path(&path).is_some()
}

fn texture_assignment_changed(
    frame: &crate::widget::Frame,
    assignment: &TextureAssignment,
) -> bool {
    frame.texture != assignment.path
        || frame.texture_file_data_id != assignment.file_data_id
        || frame.secret_texture != assignment.secret
        || frame.wrap_modes != assignment.wrap_modes
        || frame.texture_filter != assignment.texture_filter
        || frame.color_texture.is_some()
        || frame.atlas.is_some()
        || frame.atlas_tex_coords.is_some()
}

/// XML wrap attributes of a texture that no `SetTexture` or `SetAtlas` of its
/// declaration takes. Only the stated axes change.
pub(crate) fn set_wrap_modes_for_xml(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let modes = [2, 3].map(|index| wrap_mode_arg(state, index));
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut_visual(id) {
        for (current, given) in frame.wrap_modes.iter_mut().zip(modes) {
            *current = given.unwrap_or(*current);
        }
    }
    Ok(0)
}

fn texture_filter_arg(state: &LuaState, index: i32) -> TextureFilter {
    val_to_string(state, stack_val(state, index)).map_or_else(TextureFilter::default, |name| {
        TextureFilter::from_wow_str(&name)
    })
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
    crate::lua_api::globals::real::texture_result::file_path(file_data_id)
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

/// Registry helper for generated XML code: the file width and height of a Texture.
pub(crate) fn texture_file_size(state: &mut LuaState) -> LuaResult<u32> {
    let (width, height) = load_texture_file_dimensions(state)?;
    state.push(Val::Num(f64::from(width)));
    state.push(Val::Num(f64::from(height)));
    Ok(2)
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
