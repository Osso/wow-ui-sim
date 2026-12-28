use crate::lua_api::SimState;
use crate::lua_api::frame::methods::button_anchor_hierarchy::{
    apply_parent_change, clear_frame_anchors,
};
use crate::lua_api::frame::methods::methods_helpers::texture_object_argument;
use crate::lua_api::frame::methods::widgets::texture::{
    AtlasLayout, apply_atlas_to_frame, atlas_slot_tex_coords, resolve_texture_value,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, frame_id_from_stack, frame_ref, val_to_string,
};
use crate::lua_bridge::stack_val;
use crate::widget::{DrawLayer, Frame, WidgetType};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Key of the thumb among the children of its slider.
const THUMB: &str = "ThumbTexture";

pub(super) fn get_named_child_texture_id(state: &LuaState, id: u64, key: &str) -> Option<u64> {
    borrow_state(state)
        .ok()?
        .widgets
        .get(id)
        .and_then(|frame| frame.children_keys.get(key).copied())
}

pub(super) fn ensure_named_child_texture(
    state: &mut LuaState,
    id: u64,
    key: &str,
) -> LuaResult<u64> {
    if let Some(child_id) = get_named_child_texture_id(state, id, key) {
        return Ok(child_id);
    }

    let child = Frame::new(WidgetType::Texture, None, Some(id));
    let child_id = child.id;
    let mut sim = borrow_state_mut(state)?;
    sim.widgets.register(child);
    sim.widgets.add_child(id, child_id);
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.children_keys.insert(key.to_string(), child_id);
    }
    Ok(child_id)
}

/// Give the texture the image of a file name, file ID or atlas name; another value keeps it.
/// The coordinates relative to the picture stay.
pub(super) fn assign_texture_payload(
    state: &mut LuaState,
    child_id: u64,
    texture_value: Val,
) -> LuaResult<()> {
    let name = match texture_value {
        Val::Num(_) => None,
        Val::Str(_) => val_to_string(state, texture_value),
        _ => return Ok(()),
    };
    if let Some(name) = name.as_deref()
        && let Some(lookup) = crate::atlas::get_render_atlas_info(name)
    {
        let coords = atlas_slot_tex_coords(lookup.info);
        let layout = AtlasLayout::default();
        let mut sim = borrow_state_mut(state)?;
        apply_atlas_to_frame(&mut sim.widgets, child_id, name, &lookup, coords, layout);
        return Ok(());
    }
    // As Texture:SetTexture: Wrath GetTexture reads the path, later clients the file ID.
    let (path, file_data_id) = match name {
        Some(name) => (Some(name), None),
        None => resolve_texture_value(state, texture_value).unwrap_or_default(),
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(child) = sim.widgets.get_mut_visual(child_id) {
        child.texture = path;
        child.texture_file_data_id = file_data_id;
        child.atlas = None;
        child.atlas_tex_coords = None;
        child.color_texture = None;
    }
    Ok(())
}

pub(super) fn set_thumb_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(texture) = texture_object_argument(state, "self:SetThumbTexture(asset)")? {
        replace_thumb(&mut *borrow_state_mut(state)?, id, texture);
    } else {
        let thumb = ensure_named_child_texture(state, id, THUMB)?;
        assign_texture_payload(state, thumb, stack_val(state, 2))?;
        put_thumb_on_slider(&mut *borrow_state_mut(state)?, id, thumb);
    }
    Ok(0)
}

/// Another texture object replaces the thumb, which stays a hidden child with its points
/// (clean-room answer 449, part 7A).
fn replace_thumb(sim: &mut SimState, id: u64, new_thumb: u64) {
    let present = sim.widgets.get(id).and_then(thumb_of);
    let present = present.filter(|&thumb| {
        let texture = sim.widgets.get(thumb);
        texture.is_some_and(|texture| texture.is_slot_texture)
    });
    if present == Some(new_thumb) {
        return;
    }
    if let Some(old_thumb) = present {
        sim.widgets.set_visible(old_thumb, false);
        if let Some(texture) = sim.widgets.get_mut(old_thumb) {
            texture.is_slot_texture = false;
        }
    }
    put_thumb_on_slider(sim, id, new_thumb);
}

/// Show the texture as the thumb of the slider at OVERLAY 0 (answer 454), without points: the
/// slider places it. A slider that had it as thumb forgets it.
fn put_thumb_on_slider(sim: &mut SimState, id: u64, thumb: u64) {
    if sim.widgets.get(thumb).and_then(|texture| texture.parent_id) != Some(id) {
        apply_parent_change(sim, thumb, Some(id));
    }
    clear_frame_anchors(sim, thumb);
    if let Some(texture) = sim.widgets.get_mut_visual(thumb) {
        texture.draw_layer = DrawLayer::Overlay;
        texture.draw_sub_layer = 0;
        texture.is_slot_texture = true;
    }
    if let Some(slider) = sim.widgets.get_mut_visual(id) {
        slider.children_keys.insert(THUMB.to_owned(), thumb);
    }
    sim.widgets.set_visible(thumb, true);
    sim.invalidate_strata_buckets();
    sim.widgets.mark_rect_dirty(id);
}

fn thumb_of(slider: &Frame) -> Option<u64> {
    slider.children_keys.get(THUMB).copied()
}

pub(super) fn get_thumb_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    match get_named_child_texture_id(state, id, THUMB) {
        Some(child_id) => {
            let thumb = frame_ref(state, child_id)?;
            state.push(thumb);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}
