//! Hierarchy methods (parent/children/regions) and create-region methods.

#[cfg(feature = "forbidden-aspects")]
use crate::lua_api::frame::methods::forbidden_aspects;
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked,
};
use crate::lua_api::frame::methods::text_attribute_event::{
    refresh_text_after_scale_change, refresh_text_wrap_after_parent_change,
};
use crate::lua_api::frame::methods::widgets::release_invisible_focus;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, clear_child_from_rilua_parent_key,
    create_string, extract_frame_id, frame_id_from_stack, frame_ref, table_get, val_to_string,
};
use crate::lua_bridge::{FromStack, IntoStack, stack_val};
use crate::widget::{AnchorPoint, Frame, MASK_TEXTURE_LIMIT, WidgetRegistry};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

use super::font_strings::resolve_child_name;
use super::shared::{bind_named_region_global, opt_string, resolve_region_frame_template};
use crate::lua_api::globals::create_frame::helpers_shared::register_region;
use crate::lua_api::globals::create_frame::validate_optional_child_template;

// ── Hierarchy methods ─────────────────────────────────────────────────────────

pub(super) fn get_parent(state: &mut LuaState) -> LuaResult<u32> {
    use super::shared::frame_global_or_ref;
    let id = frame_id_from_stack(state, 1)?;
    let parent_id = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).and_then(|f| f.parent_id)
    };
    match parent_id {
        Some(pid) => {
            let val = frame_global_or_ref(state, pid)?;
            #[cfg(feature = "forbidden-aspects")]
            let val = {
                let receiver = stack_val(state, 1);
                crate::lua_api::script_object_transfer::project_parent_return(state, receiver, val)?
            };
            state.push(val);
            Ok(1)
        }
        None => {
            state.push(Val::Nil);
            Ok(1)
        }
    }
}

pub(super) fn set_parent(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let parent_val = stack_val(state, 2);
    let new_parent_id = extract_frame_id(state, parent_val);
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetParent");
        return Ok(0);
    }
    #[cfg(feature = "forbidden-aspects")]
    forbidden_aspects::ensure_forbidden_aspect_absent(state, id, "ChangeParent")?;
    #[cfg(feature = "forbidden-aspects")]
    if let Some(parent_id) = new_parent_id {
        forbidden_aspects::ensure_forbidden_aspects_already_owned(
            state,
            id,
            parent_id,
            forbidden_aspects::INHERITANCE_PARENT,
        )?;
    }
    {
        let sim = borrow_state(state)?;
        if super::super::methods_hierarchy::would_create_parent_cycle(
            &sim.widgets,
            id,
            new_parent_id,
        ) {
            return Err(runtime_error("SetParent would create a parent cycle"));
        }
    }
    if super::animations::reparent_animation(state, id)? {
        return Ok(0);
    }
    reparent_frame_and_notify(state, id, new_parent_id)
}

fn read_effective_scale(state: &LuaState, id: u64) -> LuaResult<Option<f32>> {
    let sim = borrow_state(state)?;
    Ok(sim.widgets.get(id).map(|frame| frame.effective_scale))
}

fn reparent_frame_and_notify(
    state: &mut LuaState,
    id: u64,
    new_parent_id: Option<u64>,
) -> LuaResult<u32> {
    let was_visible = borrow_state(state)?.widgets.is_ancestor_visible(id);
    let old_scale = read_effective_scale(state, id)?;
    {
        let mut sim = borrow_state_mut(state)?;
        apply_parent_change(&mut sim, id, new_parent_id);
    }
    if read_effective_scale(state, id)? == old_scale {
        refresh_text_wrap_after_parent_change(state, id);
    } else {
        refresh_text_after_scale_change(state, id);
    }
    let is_visible = borrow_state(state)?.widgets.is_ancestor_visible(id);
    release_invisible_focus(state)?;
    if was_visible != is_visible {
        super::super::core_state::visibility::dispatch_parent_visibility_change(
            state,
            id,
            new_parent_id,
            is_visible,
        )?;
    }
    Ok(0)
}

pub(crate) fn apply_parent_change(
    sim: &mut crate::lua_api::SimState,
    id: u64,
    new_parent_id: Option<u64>,
) {
    let old_parent_id = sim.widgets.get(id).and_then(|frame| frame.parent_id);
    let retarget_all_points = should_retarget_parent_fill_anchors(&sim.widgets, id, old_parent_id);
    super::super::methods_hierarchy::reparent_widget(&mut sim.widgets, id, new_parent_id);
    if old_parent_id != new_parent_id {
        sim.invalidate_strata_buckets();
        sim.queue_hit_grid_eligibility_change(id);
    }
    if retarget_all_points {
        retarget_parent_fill_anchors(&mut sim.widgets, id, new_parent_id);
    }
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.default_parent = false;
    }
    sim.visible_on_update_cache = None;
    sim.widgets.mark_rect_dirty(id);
}

fn should_retarget_parent_fill_anchors(
    widgets: &WidgetRegistry,
    frame_id: u64,
    parent_id: Option<u64>,
) -> bool {
    let Some(parent_id) = parent_id else {
        return false;
    };
    let Some(frame) = widgets.get(frame_id) else {
        return false;
    };
    frame.xml_set_all_points || frame_fills_parent(frame, parent_id)
}

fn frame_fills_parent(frame: &Frame, parent_id: u64) -> bool {
    frame.anchors.len() == 2
        && has_parent_fill_anchor(frame, AnchorPoint::TopLeft, parent_id)
        && has_parent_fill_anchor(frame, AnchorPoint::BottomRight, parent_id)
}

fn has_parent_fill_anchor(frame: &Frame, point: AnchorPoint, parent_id: u64) -> bool {
    frame.anchors.iter().any(|anchor| {
        anchor.point == point
            && anchor.relative_point == point
            && anchor.relative_to_id == Some(parent_id as usize)
            && anchor.x_offset == 0.0
            && anchor.y_offset == 0.0
    })
}

fn retarget_parent_fill_anchors(
    widgets: &mut WidgetRegistry,
    frame_id: u64,
    new_parent_id: Option<u64>,
) {
    widgets.remove_all_anchor_dependents_for(frame_id);
    if let Some(frame) = widgets.get_mut_visual(frame_id) {
        frame.clear_all_points();
        frame.set_point(
            AnchorPoint::TopLeft,
            new_parent_id.map(|id| id as usize),
            AnchorPoint::TopLeft,
            0.0,
            0.0,
        );
        frame.set_point(
            AnchorPoint::BottomRight,
            new_parent_id.map(|id| id as usize),
            AnchorPoint::BottomRight,
            0.0,
            0.0,
        );
    }
    if let Some(parent_id) = new_parent_id {
        widgets.add_anchor_dependent(parent_id, frame_id);
    }
}

pub(super) fn get_num_children(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let count = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .map(|f| {
                f.children
                    .iter()
                    .filter(|&&cid| is_frame_child(&sim, cid))
                    .count()
            })
            .unwrap_or(0) as i32
    };
    count.into_stack(state)
}

pub(super) fn get_children(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let children = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .map(|f| {
                f.children
                    .iter()
                    .copied()
                    .filter(|&cid| !is_region_type(&sim, cid))
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    let mut count = 0u32;
    for child_id in children {
        let is_child_frame = {
            let sim = borrow_state(state)?;
            is_frame_child(&sim, child_id)
        };
        if !is_child_frame {
            continue;
        }
        let val = frame_ref(state, child_id)?;
        state.push(val);
        count += 1;
    }
    Ok(count)
}

/// The regions of a frame without the masks of `SetMask`, which are no objects in the client
/// (clean-room answer 456, part 1). Such a mask has the parent of its texture.
fn listed_regions(sim: &crate::lua_api::SimState, id: u64) -> Vec<u64> {
    let children = sim
        .widgets
        .get(id)
        .map_or(&[][..], |frame| &frame.children[..]);
    let own_masks: Vec<u64> = children
        .iter()
        .filter_map(|&child| sim.widgets.get(child)?.own_mask)
        .collect();
    children
        .iter()
        .copied()
        .filter(|child| is_region_type(sim, *child) && !own_masks.contains(child))
        .collect()
}

pub(super) fn get_num_regions(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let count = {
        let sim = borrow_state(state)?;
        listed_regions(&sim, id).len() as i32
    };
    count.into_stack(state)
}

fn is_region_type(sim: &crate::lua_api::SimState, cid: u64) -> bool {
    use crate::widget::WidgetType;
    sim.widgets
        .get(cid)
        .map(|c| {
            matches!(
                c.widget_type,
                WidgetType::Texture | WidgetType::FontString | WidgetType::Line
            )
        })
        .unwrap_or(false)
}

fn is_frame_child(sim: &crate::lua_api::SimState, cid: u64) -> bool {
    // Animation backing widgets are not SimpleFrame children. They have
    // a separate public enumeration through GetAnimationGroups/GetAnimations.
    if sim.anim_frame_to_group.contains_key(&cid) || sim.anim_frame_to_anim.contains_key(&cid) {
        return false;
    }
    sim.widgets
        .get(cid)
        .map(|child| !is_region_widget_type(child.widget_type))
        .unwrap_or(false)
}

fn is_region_widget_type(widget_type: crate::widget::WidgetType) -> bool {
    matches!(
        widget_type,
        crate::widget::WidgetType::Texture
            | crate::widget::WidgetType::FontString
            | crate::widget::WidgetType::Line
    )
}

pub(super) fn get_regions(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let regions = listed_regions(&*borrow_state(state)?, id);
    for &region in &regions {
        let val = frame_ref(state, region)?;
        state.push(val);
    }
    Ok(regions.len() as u32)
}

pub(super) fn get_additional_regions(state: &mut LuaState) -> LuaResult<u32> {
    let _id = frame_id_from_stack(state, 1)?;
    Ok(0)
}

pub(super) fn get_parent_key(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let key = find_live_parent_key(state, id)?;
    state.push(key);
    Ok(1)
}

fn find_live_parent_key(state: &mut LuaState, child_id: u64) -> LuaResult<Val> {
    let parent_id = borrow_state(state)?
        .widgets
        .get(child_id)
        .and_then(|frame| frame.parent_id);
    let Some(parent_id) = parent_id else {
        return Ok(Val::Nil);
    };
    let Val::Table(parent) = frame_ref(state, parent_id)? else {
        return Ok(Val::Nil);
    };
    let child = frame_ref(state, child_id)?;
    let parent = state
        .gc
        .tables
        .get(parent)
        .ok_or_else(|| runtime_error("parent table has been collected"))?;
    select_raw_parent_key(state, parent, child)
}

fn select_raw_parent_key(
    state: &LuaState,
    parent: &rilua::vm::table::Table,
    child: Val,
) -> LuaResult<Val> {
    let mut key = Val::Nil;
    let mut first_match = Val::Nil;
    while let Some((next_key, value)) = parent.next(key, &state.gc.string_arena)? {
        key = next_key;
        let Val::Str(reference) = key else { continue };
        if value != child {
            continue;
        }
        let starts_uppercase = state
            .gc
            .string_arena
            .get(reference)
            .and_then(|text| text.data().first())
            .is_some_and(u8::is_ascii_uppercase);
        if starts_uppercase {
            return Ok(key);
        }
        if first_match.is_nil() {
            first_match = key;
        }
    }
    Ok(first_match)
}

pub(super) fn set_parent_key(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let key = String::from_stack(state, 2)?;
    let clear_existing = bool::from_stack(state, 3)?;
    let parent_id = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).and_then(|f| f.parent_id)
    };
    let Some(pid) = parent_id else {
        return Ok(0);
    };

    let aliases_to_clear = update_parent_key_state(state, pid, id, &key, clear_existing)?;

    for alias in aliases_to_clear {
        clear_child_from_rilua_parent_key(state, pid, &alias, id)?;
    }
    crate::lua_api::methods::sync_child_to_rilua(state, pid, &key, id)?;
    Ok(0)
}

pub(super) fn clear_parent_key(state: &mut LuaState) -> LuaResult<u32> {
    let child_id = frame_id_from_stack(state, 1)?;
    let parent_id = borrow_state(state)?
        .widgets
        .get(child_id)
        .and_then(|child| child.parent_id);
    let Some(parent_id) = parent_id else {
        return Ok(0);
    };
    let keys = parent_keys_for_child(&borrow_state(state)?.widgets, parent_id, child_id);
    {
        let mut sim = borrow_state_mut(state)?;
        if let Some(parent) = sim.widgets.get_mut_visual(parent_id) {
            parent.children_keys.retain(|_, id| *id != child_id);
        }
        if let Some(child) = sim.widgets.get_mut(child_id) {
            child.parent_key = None;
        }
    }
    for key in keys {
        clear_child_from_rilua_parent_key(state, parent_id, &key, child_id)?;
    }
    Ok(0)
}

fn update_parent_key_state(
    state: &mut LuaState,
    parent_id: u64,
    child_id: u64,
    key: &str,
    clear_existing: bool,
) -> LuaResult<Vec<String>> {
    let existing_key = if clear_existing {
        None
    } else {
        let key = find_live_parent_key(state, child_id)?;
        val_to_string(state, key)
    };
    let mut sim = borrow_state_mut(state)?;
    let aliases_to_clear = clear_existing
        .then(|| parent_keys_for_child(&sim.widgets, parent_id, child_id))
        .unwrap_or_default();
    if let Some(parent) = sim.widgets.get_mut_visual(parent_id) {
        for alias in &aliases_to_clear {
            parent.children_keys.remove(alias);
        }
        parent.children_keys.insert(key.to_string(), child_id);
    }
    if let Some(child) = sim.widgets.get_mut(child_id) {
        child.parent_key = Some(existing_key.unwrap_or_else(|| key.to_string()));
    }
    Ok(aliases_to_clear)
}

fn parent_keys_for_child(widgets: &WidgetRegistry, parent_id: u64, child_id: u64) -> Vec<String> {
    widgets
        .get(parent_id)
        .map(|parent| {
            parent
                .children_keys
                .iter()
                .filter_map(|(key, mapped_id)| (*mapped_id == child_id).then(|| key.clone()))
                .collect()
        })
        .unwrap_or_default()
}

// ── Create methods ────────────────────────────────────────────────────────────

fn apply_draw_layer(frame: &mut crate::widget::Frame, layer: Option<String>) {
    use crate::widget::DrawLayer;
    if let Some(layer_str) = layer {
        if let Some(draw_layer) = DrawLayer::from_str(&layer_str) {
            frame.draw_layer = draw_layer;
        }
    }
}

fn validate_texture_draw_layer(layer: Option<&str>) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};

    if !matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr) {
        return Ok(());
    }
    if let Some(layer) = layer
        && crate::widget::DrawLayer::from_str(layer).is_none()
    {
        return Err(runtime_error(
            "CreateTexture draw layer must be a valid draw layer name",
        ));
    }
    Ok(())
}

fn register_child_with_strata(
    state: &mut LuaState,
    parent_id: u64,
    child_id: u64,
    widget: crate::widget::Frame,
) -> LuaResult<()> {
    register_region(state, widget)?;
    let mut sim = borrow_state_mut(state)?;
    let parent_props = sim
        .widgets
        .get(parent_id)
        .map(|p| (p.frame_strata, p.frame_level));
    sim.widgets.add_child(parent_id, child_id);
    sim.invalidate_strata_buckets();
    if let Some((parent_strata, parent_level)) = parent_props {
        if let Some(f) = sim.widgets.get_mut_visual(child_id) {
            f.frame_strata = parent_strata;
            f.frame_level = parent_level + 1;
        }
    }
    Ok(())
}

pub(crate) fn create_texture(state: &mut LuaState) -> LuaResult<u32> {
    create_texture_like(state, None)
}

pub(crate) fn create_vector_graphics(state: &mut LuaState) -> LuaResult<u32> {
    create_texture_like(state, Some("VectorGraphics"))
}

/// The XML loader sets the points of the template and the element itself, as for a Texture.
pub(crate) fn create_vector_graphics_for_xml(state: &mut LuaState) -> LuaResult<u32> {
    create_texture_region(state, Some("VectorGraphics"))?;
    Ok(1)
}

struct TextureCreationOptions {
    parent_id: u64,
    name: Option<String>,
    object_type_name: Option<&'static str>,
    layer: Option<String>,
    inherits: Option<String>,
    sub_level: Option<i32>,
    source_location: Option<String>,
}

fn create_texture_like(
    state: &mut LuaState,
    object_type_name: Option<&'static str>,
) -> LuaResult<u32> {
    let (region_id, options) = create_texture_region(state, object_type_name)?;
    apply_template_default_points(
        state,
        region_id,
        options.parent_id,
        options.inherits.as_deref(),
    )?;
    Ok(1)
}

/// Pushes a new region with the effects of its template, but without default points.
fn create_texture_region(
    state: &mut LuaState,
    object_type_name: Option<&'static str>,
) -> LuaResult<(u64, TextureCreationOptions)> {
    let options = read_texture_creation_options(state, object_type_name)?;
    let inherits = options.inherits.as_deref();
    let frame_template = if object_type_name == Some("VectorGraphics") {
        validate_optional_child_template(state, inherits)?;
        None
    } else {
        resolve_texture_frame_template(inherits)?
    };
    let texture = build_texture_frame(&options);
    let region_id = register_texture_child(state, &options, texture, frame_template)?;
    Ok((region_id, options))
}

fn resolve_texture_frame_template(name: Option<&str>) -> LuaResult<Option<&str>> {
    resolve_region_frame_template(name, crate::xml::has_texture_template)
}

fn read_texture_creation_options(
    state: &mut LuaState,
    object_type_name: Option<&'static str>,
) -> LuaResult<TextureCreationOptions> {
    let parent_id = frame_id_from_stack(state, 1)?;
    let raw_name = Option::<String>::from_stack(state, 2)?;
    let layer = opt_string(state, 3);
    if object_type_name.is_none() {
        validate_texture_draw_layer(layer.as_deref())?;
    }
    let inherits = opt_string(state, 4);
    let sub_level = super::shared::opt_f32(state, 5).map(|number| number as i32);
    let source_location =
        crate::lua_api::globals::real::source_location::capture_texture_source_location(
            state,
            object_type_name,
        )?;
    let name = resolve_child_name(state, raw_name, parent_id);

    Ok(TextureCreationOptions {
        parent_id,
        name,
        object_type_name,
        layer,
        inherits,
        sub_level,
        source_location,
    })
}

fn build_texture_frame(options: &TextureCreationOptions) -> crate::widget::Frame {
    use crate::widget::{Frame, WidgetType};

    let mut texture = Frame::new(
        WidgetType::Texture,
        options.name.clone(),
        Some(options.parent_id),
    );
    texture.source_location = options.source_location.clone();
    texture.is_mask = options.object_type_name == Some("MaskTexture");
    if let Some(object_type_name) = options.object_type_name {
        texture.object_type_name = Some(object_type_name.to_string());
    }
    apply_draw_layer(&mut texture, options.layer.clone());
    if let Some(inherits) = options.inherits.as_deref()
        && let Some((width, height)) = crate::xml::get_texture_template_size(inherits)
    {
        texture.set_size(width, height);
    }
    if let Some(sub_level) = options.sub_level {
        texture.draw_sub_layer = sub_level;
    }
    texture
}

fn register_texture_child(
    state: &mut LuaState,
    options: &TextureCreationOptions,
    texture: crate::widget::Frame,
    frame_template: Option<&str>,
) -> LuaResult<u64> {
    let child_id = texture.id;
    register_child_with_strata(state, options.parent_id, child_id, texture)?;
    if let Some(name) = options.name.as_deref() {
        bind_named_region_global(state, name, child_id)?;
    }
    let texture_ref = frame_ref(state, child_id)?;
    state.push(texture_ref);
    apply_region_template(
        state,
        child_id,
        texture_ref,
        options.inherits.as_deref(),
        frame_template,
    )?;
    Ok(child_id)
}

/// Clean-room 229 (VERIFIED for Mists; Retail and Forever have one INFERRED link):
/// a region that its texture template leaves without a point fills its parent.
/// A plain `CreateTexture()` gets none.
fn apply_template_default_points(
    state: &mut LuaState,
    region_id: u64,
    parent_id: u64,
    inherits: Option<&str>,
) -> LuaResult<()> {
    let Some(template) = inherits.and_then(crate::xml::get_texture_template) else {
        return Ok(());
    };
    // The runtime path does not apply template anchors: add no wrong ones.
    if crate::xml::resolve_texture_inheritance(&template)
        .anchors
        .is_some()
    {
        return Ok(());
    }
    let mut sim = borrow_state_mut(state)?;
    let unanchored = sim
        .widgets
        .get(region_id)
        .is_some_and(|region| region.anchors.is_empty());
    if unanchored {
        super::anchors::apply_set_all_points(&mut sim, region_id, Some(parent_id as usize));
    }
    Ok(())
}

fn register_child_widget(
    state: &mut LuaState,
    parent_id: u64,
    child_id: u64,
    widget: crate::widget::Frame,
) -> LuaResult<()> {
    register_region(state, widget)?;
    let mut sim = borrow_state_mut(state)?;
    sim.widgets.add_child(parent_id, child_id);
    sim.invalidate_strata_buckets();
    Ok(())
}

pub(crate) fn create_mask_texture(state: &mut LuaState) -> LuaResult<u32> {
    create_texture_like(state, Some("MaskTexture"))
}

/// Whether the native type test "is a Texture" accepts this object: a Texture,
/// a MaskTexture and a Line (clean-room answer 262, VERIFIED for Retail and Mists).
fn is_texture_type(state: &LuaState, id: u64) -> LuaResult<bool> {
    use crate::widget::WidgetType;
    let sim = borrow_state(state)?;
    Ok(sim
        .widgets
        .get(id)
        .is_some_and(|frame| matches!(frame.widget_type, WidgetType::Texture | WidgetType::Line)))
}

/// The receiver of a mask method. Only a Texture has these methods; a method
/// that Lua takes from one also works on the other texture types.
fn masked_texture_self(state: &LuaState) -> LuaResult<u64> {
    let id = frame_id_from_stack(state, 1)?;
    if is_texture_type(state, id)? {
        Ok(id)
    } else {
        Err(runtime_error("Wrong object type for function"))
    }
}

pub(super) fn add_mask_texture(state: &mut LuaState) -> LuaResult<u32> {
    let texture_id = masked_texture_self(state)?;
    if let Some(mask_id) = extract_frame_id(state, stack_val(state, 2)) {
        add_mask_to_texture(state, texture_id, mask_id)?;
    }
    Ok(0)
}

fn add_mask_to_texture(state: &mut LuaState, texture_id: u64, mask_id: u64) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if !sim.widgets.get(mask_id).is_some_and(|mask| mask.is_mask) {
        return Ok(());
    }
    sim.change_mask_textures(texture_id, |masks| add_mask_texture_id(masks, mask_id))
        .unwrap_or(Ok(()))
}

/// `<MaskedTexture childKey>`: put the mask on the object that the key found,
/// or report that the key names no texture. Arguments: mask, object, key.
pub(crate) fn mask_texture_for_xml(state: &mut LuaState) -> LuaResult<u32> {
    let mask_id = frame_id_from_stack(state, 1)?;
    if let Some(found) = extract_frame_id(state, stack_val(state, 2))
        && is_texture_type(state, found)?
    {
        add_mask_to_texture(state, found, mask_id)?;
        return Ok(0);
    }
    let key = String::from_stack(state, 3)?;
    warn_unresolved_mask(state, mask_id, &key)?;
    Ok(0)
}

fn warn_unresolved_mask(state: &LuaState, mask_id: u64, key: &str) -> LuaResult<()> {
    let sim = borrow_state(state)?;
    let mask = sim.widgets.get(mask_id);
    let owner = mask
        .and_then(|mask| mask.parent_id)
        .and_then(|id| sim.widgets.get(id));
    let label = |frame: Option<&crate::widget::Frame>| {
        frame
            .and_then(|frame| frame.parent_key.clone().or_else(|| frame.name.clone()))
            .unwrap_or_else(|| "unnamed".into())
    };
    tracing::warn!(
        "mask texture '{}' of frame '{}': childKey '{key}' names no texture",
        label(mask),
        label(owner)
    );
    Ok(())
}

/// VERIFIED (clean-room 136): an add beyond the limit is a Lua error. The count
/// is checked first, so it also errors for a mask that the region has.
fn add_mask_texture_id(masks: &mut Vec<u64>, mask_id: u64) -> LuaResult<()> {
    if masks.len() >= MASK_TEXTURE_LIMIT {
        return Err(runtime_error(format!(
            "Texture already has the maximum number of mask textures ({MASK_TEXTURE_LIMIT})"
        )));
    }
    if !masks.contains(&mask_id) {
        masks.push(mask_id);
    }
    Ok(())
}

pub(super) fn remove_mask_texture(state: &mut LuaState) -> LuaResult<u32> {
    let texture_id = masked_texture_self(state)?;
    let Some(mask_id) = extract_frame_id(state, stack_val(state, 2)) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    sim.change_mask_textures(texture_id, |masks| masks.retain(|id| *id != mask_id));
    Ok(0)
}

/// The masks of `AddMaskTexture`, without the mask of `SetMask` (clean-room answer 456, part 1).
fn added_masks(sim: &crate::lua_api::SimState, texture_id: u64) -> impl Iterator<Item = u64> + '_ {
    let texture = sim.widgets.get(texture_id);
    let own_mask = texture.and_then(|texture| texture.own_mask);
    texture
        .into_iter()
        .flat_map(|texture| texture.mask_textures.iter().copied())
        .filter(move |&mask| Some(mask) != own_mask)
}

pub(super) fn get_num_mask_textures(state: &mut LuaState) -> LuaResult<u32> {
    let texture_id = masked_texture_self(state)?;
    let count = {
        let sim = borrow_state(state)?;
        added_masks(&sim, texture_id).count()
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(super) fn get_mask_texture(state: &mut LuaState) -> LuaResult<u32> {
    let texture_id = masked_texture_self(state)?;
    let index = i64::from_stack(state, 2).unwrap_or(1);
    let mask_id = {
        let sim = borrow_state(state)?;
        if index <= 0 {
            None
        } else {
            added_masks(&sim, texture_id).nth((index - 1) as usize)
        }
    };
    if let Some(mask_id) = mask_id {
        let mask_ref = frame_ref(state, mask_id)?;
        state.push(mask_ref);
    } else {
        state.push(Val::Nil);
    }
    Ok(1)
}

pub(crate) fn create_line(state: &mut LuaState) -> LuaResult<u32> {
    use crate::widget::{Frame, WidgetType};
    let parent_id = frame_id_from_stack(state, 1)?;
    let name_raw: Option<String> = Option::<String>::from_stack(state, 2)?;
    let layer = opt_string(state, 3);
    let inherits = opt_string(state, 4);
    let frame_template = resolve_texture_frame_template(inherits.as_deref())?;
    let name = resolve_child_name(state, name_raw, parent_id);
    let mut line = Frame::new(WidgetType::Line, name.clone(), Some(parent_id));
    apply_draw_layer(&mut line, layer);
    let child_id = line.id;
    register_child_widget(state, parent_id, child_id, line)?;
    if let Some(name) = name.as_deref() {
        bind_named_region_global(state, name, child_id)?;
    }
    let val = frame_ref(state, child_id)?;
    state.push(val);
    apply_region_template(state, child_id, val, inherits.as_deref(), frame_template)?;
    Ok(1)
}

fn apply_region_template(
    state: &mut LuaState,
    child_id: u64,
    region: Val,
    inherits: Option<&str>,
    frame_template: Option<&str>,
) -> LuaResult<()> {
    if frame_template.is_some() {
        return crate::lua_api::globals::create_frame::apply_runtime_template_chain(
            state,
            child_id,
            frame_template,
            true,
        );
    }
    apply_texture_template_effects(state, region, inherits)
}

fn apply_texture_template_effects(
    state: &mut LuaState,
    widget: Val,
    inherits: Option<&str>,
) -> LuaResult<()> {
    let Some(texture) = inherits.and_then(crate::xml::get_texture_template) else {
        return Ok(());
    };
    apply_texture_template_mixins(state, widget, texture.mixin.as_deref())?;
    if let Some(scale) = texture.scale {
        let setter = table_get(state, widget, "SetScale");
        call_function_state(state, setter, &[widget, Val::Num(f64::from(scale))])?;
    }
    apply_texture_template_key_values(state, widget, &texture);
    Ok(())
}

fn apply_texture_template_mixins(
    state: &mut LuaState,
    widget: Val,
    mixins: Option<&str>,
) -> LuaResult<()> {
    let Some(mixins) = mixins else { return Ok(()) };
    let globals = Val::Table(state.global);
    let mixin_func = table_get(state, globals, "Mixin");
    if !matches!(mixin_func, Val::Function(_)) {
        return Ok(());
    }
    let mut seen = std::collections::HashSet::new();
    for mixin_name in mixins.split(',').map(str::trim) {
        if mixin_name.is_empty() || !seen.insert(mixin_name) {
            continue;
        }
        let mixin_table = table_get(state, globals, mixin_name);
        if matches!(mixin_table, Val::Table(_)) {
            call_function_state(state, mixin_func, &[widget, mixin_table])?;
        }
    }
    Ok(())
}

fn apply_texture_template_key_values(
    state: &mut LuaState,
    widget: Val,
    texture: &crate::xml::TextureXml,
) {
    let Val::Table(table_ref) = widget else {
        return;
    };
    for key_value in crate::xml::collect_texture_key_values(texture) {
        let key = create_string(state, &key_value.key);
        let value =
            texture_template_key_value(state, &key_value.value, key_value.value_type.as_deref());
        if let Some(table) = state.gc.tables.get_mut(table_ref) {
            let _ = table.raw_set(key, value, &state.gc.string_arena);
        }
        state.gc.barrier_back(table_ref);
    }
}

fn texture_template_key_value(state: &mut LuaState, value: &str, value_type: Option<&str>) -> Val {
    match value_type {
        Some("number") => value.parse::<f64>().map(Val::Num).unwrap_or(Val::Nil),
        Some("boolean") => Val::Bool(value.eq_ignore_ascii_case("true")),
        Some("global") => resolve_global_path(state, value),
        None if value.parse::<f64>().is_ok() => Val::Num(value.parse().unwrap()),
        _ => create_string(state, value),
    }
}

fn resolve_global_path(state: &mut LuaState, path: &str) -> Val {
    let mut current = Val::Table(state.global);
    for part in path.split('.') {
        if part.is_empty() {
            return Val::Nil;
        }
        current = table_get(state, current, part);
        if matches!(current, Val::Nil) {
            break;
        }
    }
    current
}

pub(super) fn attach_texture(state: &mut LuaState) -> LuaResult<u32> {
    use crate::widget::{Frame, WidgetType};
    let parent_id = frame_id_from_stack(state, 1)?;
    let texture = Frame::new(WidgetType::Texture, None, Some(parent_id));
    let child_id = texture.id;
    register_child_widget(state, parent_id, child_id, texture)?;
    let val = frame_ref(state, child_id)?;
    state.push(val);
    Ok(1)
}

pub(super) fn attach_font_string(state: &mut LuaState) -> LuaResult<u32> {
    use crate::widget::{Frame, WidgetType};
    let parent_id = frame_id_from_stack(state, 1)?;
    let fontstring = Frame::new(WidgetType::FontString, None, Some(parent_id));
    let child_id = fontstring.id;
    register_child_widget(state, parent_id, child_id, fontstring)?;
    let val = frame_ref(state, child_id)?;
    state.push(val);
    Ok(1)
}
