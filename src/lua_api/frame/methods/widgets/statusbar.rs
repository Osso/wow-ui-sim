//! StatusBar widget methods.

use super::shared::{opt_f32, rgba_from_stack, val_to_bool, val_to_f64};
use super::texture::{
    AtlasLayout, apply_atlas_to_frame, asset_atlas, atlas_slot_tex_coords, resolve_texture_value,
    store_texture_file,
};
use crate::lua_api::SimState;
use crate::lua_api::frame::methods::button_anchor_hierarchy::apply_parent_change;
use crate::lua_api::frame::methods::methods_helpers::texture_object_argument;
use crate::lua_api::frame::methods::secret_origin::{require_readable, require_timing_readable};
use crate::lua_api::globals::lua_duration_object::{
    duration_has_secret_values, is_duration_object,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, frame_id_from_stack, frame_ref, get_or_create_frame_fields,
    table_get_static, table_set_static,
};
use crate::lua_bridge::{IntoStack, stack_val, table_set_rust_fn};
use crate::widget::statusbar_fill::{FILL_REVERSE, FILL_STANDARD};
use crate::widget::{DrawLayer, VertexColor, WidgetType};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

const TIMER_DURATION_FIELD: &str = "__statusbar_timer_duration";
/// `Enum.StatusBarTimerDirection.RemainingTime`.
const REMAINING_TIME: f64 = 1.0;

pub(super) fn statusbar_child_id(sim: &crate::lua_api::SimState, id: u64) -> Option<u64> {
    let bar_id = sim.widgets.get(id)?.statusbar_bar_id?;
    sim.widgets
        .get(bar_id)
        .is_some_and(|f| f.parent_id == Some(id))
        .then_some(bar_id)
}

/// The duration object that `SetTimerDuration` stored on the bar.
pub(super) fn timer_duration(state: &mut LuaState, id: u64) -> Val {
    let fields = get_or_create_frame_fields(state, id);
    table_get_static(state, fields, TIMER_DURATION_FIELD)
}

/// Make an empty texture that `put_fill_on_bar` then makes the fill of the bar.
fn create_fill(sim: &mut SimState, id: u64) -> u64 {
    let fill = crate::widget::Frame::new(WidgetType::Texture, None, Some(id));
    let fill_id = fill.id;
    sim.widgets.register(fill);
    sim.widgets.add_child(id, fill_id);
    fill_id
}

/// Hide the texture, then show it as the fill of the bar at ARTWORK 0. It keeps its points; a bar
/// that had it as fill forgets it (clean-room answer 449, parts 1 to 3).
fn put_fill_on_bar(sim: &mut SimState, id: u64, fill: u64) {
    sim.widgets.set_visible(fill, false);
    let old_parent = sim.widgets.get(fill).and_then(|texture| texture.parent_id);
    if old_parent != Some(id) {
        if let Some(old_bar) = old_parent.and_then(|parent| sim.widgets.get_mut(parent))
            && old_bar.statusbar_bar_id == Some(fill)
        {
            old_bar.statusbar_bar_id = None;
        }
        apply_parent_change(sim, fill, Some(id));
    }
    if let Some(texture) = sim.widgets.get_mut_visual(fill) {
        texture.draw_layer = DrawLayer::Artwork;
        texture.draw_sub_layer = 0;
    }
    if let Some(bar) = sim.widgets.get_mut_visual(id) {
        bar.statusbar_bar_id = Some(fill);
    }
    sim.widgets.set_visible(fill, true);
    sim.invalidate_strata_buckets();
    super::statusbar_fill::place_new_fill(sim, id, fill);
}

/// Another texture object replaces the fill, which stays a hidden child with its points.
fn replace_fill(sim: &mut SimState, id: u64, new_fill: u64) {
    let present = statusbar_child_id(sim, id);
    if present == Some(new_fill) {
        return;
    }
    if let Some(old_fill) = present {
        sim.widgets.set_visible(old_fill, false);
    }
    put_fill_on_bar(sim, id, new_fill);
}

/// Give the fill, or a new one, an image. `None` keeps the present image.
fn set_fill_image(sim: &mut SimState, id: u64, image: Option<FillImage>) {
    let fill = statusbar_child_id(sim, id).unwrap_or_else(|| create_fill(sim, id));
    if let Some(image) = image {
        store_fill_image(sim, fill, image);
    }
    put_fill_on_bar(sim, id, fill);
}

/// Path or atlas name, and file ID.
type FillImage = (Option<String>, Option<i64>);

fn store_fill_image(sim: &mut SimState, fill: u64, (path, file_id): FillImage) {
    if let Some(name) = path.as_deref()
        && let Some(lookup) = asset_atlas(name)
    {
        let coords = atlas_slot_tex_coords(lookup.info);
        let layout = AtlasLayout::default();
        apply_atlas_to_frame(&mut sim.widgets, fill, name, &lookup, coords, layout);
    } else {
        store_texture_file(sim, fill, path, file_id);
    }
}

// ---------------------------------------------------------------------------
// Methods
// ---------------------------------------------------------------------------

pub(super) fn set_status_bar_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let r = val_to_f64(stack_val(state, 2)) as f32;
    let g = val_to_f64(stack_val(state, 3)) as f32;
    let b = val_to_f64(stack_val(state, 4)) as f32;
    let a = opt_f32(state, 5).unwrap_or(1.0);
    let color = crate::widget::Color::new(r, g, b, a);
    let mut sim = borrow_state_mut(state)?;
    let bar_id = statusbar_child_id(&sim, id);
    if let Some(bar_id) = bar_id {
        if let Some(bar) = sim.widgets.get_mut_visual(bar_id) {
            bar.vertex_color = Some(VertexColor::Raw(color));
        }
    }
    Ok(0)
}

pub(super) fn get_status_bar_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let bar_id = statusbar_child_id(&sim, id);
    let (r, g, b, a) = bar_id
        .and_then(|bid| sim.widgets.get(bid))
        .and_then(|frame| {
            frame
                .vertex_color
                .map(|color| statusbar_color_values(frame, color))
        })
        .unwrap_or((1.0, 1.0, 1.0, 1.0));
    drop(sim);
    (r, g, b, a).into_stack(state)
}

fn statusbar_color_values(
    frame: &crate::widget::Frame,
    color: VertexColor,
) -> (f64, f64, f64, f64) {
    let tint = color.tint();
    let alpha = match color {
        VertexColor::TextureRgb(_) => frame.alpha,
        VertexColor::Raw(_) => tint.a,
    };
    (tint.r.into(), tint.g.into(), tint.b.into(), alpha.into())
}

pub(super) fn set_color_fill(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some(color) = rgba_from_stack(state, 2) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get(id)
        && frame.widget_type == WidgetType::StatusBar
    {
        let _ = frame;
        let bar_id = statusbar_child_id(&sim, id);
        if let Some(bar_id) = bar_id
            && let Some(bar) = sim.widgets.get_mut_visual(bar_id)
        {
            bar.vertex_color = Some(VertexColor::Raw(color));
        }
        return Ok(0);
    }
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.color_texture = Some(color);
        frame.texture = None;
        frame.texture_file_data_id = None;
        frame.atlas = None;
        frame.atlas_tex_coords = None;
    }
    Ok(0)
}

pub(super) fn set_status_bar_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let usage = "local success = self:SetStatusBarTexture(asset)";
    let is_set = if let Some(texture) = texture_object_argument(state, usage)? {
        replace_fill(&mut *borrow_state_mut(state)?, id, texture);
        true
    } else {
        let image = fill_image(state, stack_val(state, 2));
        let is_set = matches!(&image, Some((Some(_), _)));
        set_fill_image(&mut *borrow_state_mut(state)?, id, image);
        is_set
    };
    // The return value of Wrath was not read; it stays true.
    state.push(Val::Bool(is_set || cfg!(feature = "client-wrath")));
    Ok(1)
}

/// The image that `asset` names. nil and "" name none; file ID 0 is an empty image.
fn fill_image(state: &LuaState, asset: Val) -> Option<FillImage> {
    resolve_texture_value(state, asset)
        .filter(|(path, _)| path.is_some() || matches!(asset, Val::Num(_)))
}

pub(super) fn get_status_bar_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let bar_id = {
        let sim = borrow_state(state)?;
        statusbar_child_id(&sim, id)
    };
    match bar_id {
        Some(bar_id) => {
            let bar = frame_ref(state, bar_id)?;
            state.push(bar);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub(super) fn set_fill_style(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let style = match stack_val(state, 2) {
        Val::Num(value) if (0.0..=3.0).contains(&value) && value.fract() == 0.0 => value as u8,
        _ => {
            return Err(rilua::runtime_error(
                "SetFillStyle requires a numeric StatusBarFillStyle (0..3)",
            ));
        }
    };
    set_statusbar_fill_style(&mut *borrow_state_mut(state)?, id, style);
    Ok(0)
}

pub(super) fn get_fill_style(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let style = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .ok_or_else(|| rilua::runtime_error("StatusBar frame no longer exists"))?
            .statusbar_fill_style
    };
    state.push(Val::Num(f64::from(style)));
    Ok(1)
}

pub(super) fn set_reverse_fill(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let reverse = val_to_bool(stack_val(state, 2));
    let style = if reverse { FILL_REVERSE } else { FILL_STANDARD };
    set_statusbar_fill_style(&mut *borrow_state_mut(state)?, id, style);
    Ok(0)
}

pub(super) fn set_statusbar_fill_style(sim: &mut crate::lua_api::SimState, id: u64, style: u8) {
    if let Some(bar) = sim.widgets.get_mut_visual(id) {
        bar.statusbar_fill_style = style;
    }
    sim.widgets.mark_statusbar_fill(id);
}

pub(super) fn get_reverse_fill(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let reverse = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|bar| bar.statusbar_fill_style == FILL_REVERSE);
    reverse.into_stack(state)
}

pub(super) fn get_interpolated_value(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    require_timing_readable(state, id)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.statusbar_interpolated_value)
        .unwrap_or(0.0);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn is_interpolating(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .and_then(|f| f.statusbar_interpolation_target)
        .is_some();
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_to_target_value(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        if let Some(target) = f.statusbar_interpolation_target.take() {
            f.statusbar_interpolated_value = target;
        }
    }
    sim.widgets.mark_statusbar_fill(id);
    Ok(0)
}

pub(super) fn set_timer_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let duration = stack_val(state, 2);
    if cfg!(feature = "client-wowforever")
        && matches!(duration, Val::Userdata(_))
        && !is_duration_object(state, duration)
    {
        return Err(rilua::runtime_error(
            "expected duration object, not userdata",
        ));
    }
    let secret = duration_has_secret_values(state, duration);
    require_readable(state, secret)?;
    let fields = get_or_create_frame_fields(state, id);
    table_set_static(state, fields, TIMER_DURATION_FIELD, duration);
    let direction = u8::from(stack_val(state, 4) == Val::Num(REMAINING_TIME));
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.secret_timing = secret;
        frame.statusbar_timer_direction = is_duration_object(state, duration).then_some(direction);
    }
    sim.widgets.mark_statusbar_fill(id);
    Ok(0)
}

pub(super) fn get_timer_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    require_timing_readable(state, id)?;
    let fields = get_or_create_frame_fields(state, id);
    let duration = table_get_static(state, fields, TIMER_DURATION_FIELD);
    state.push(duration);
    Ok(1)
}

pub(super) fn set_desaturated(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let desat = val_to_bool(stack_val(state, 2));
    apply_desaturation(state, id, if desat { 1.0 } else { 0.0 });
    Ok(0)
}

pub(super) fn get_desaturated(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.statusbar_desaturation > 0.0)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

pub(super) fn set_desaturation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let desat = val_to_f64(stack_val(state, 2));
    apply_desaturation(state, id, desat);
    Ok(0)
}

pub(super) fn get_desaturation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.statusbar_desaturation)
        .unwrap_or(0.0);
    drop(sim);
    v.into_stack(state)
}

fn apply_desaturation(state: &mut LuaState, id: u64, desaturation: f64) {
    let clamped = desaturation.clamp(0.0, 1.0);
    let Ok(mut sim) = borrow_state_mut(state) else {
        return;
    };
    let child_id = sim.widgets.get(id).and_then(|f| f.statusbar_bar_id);
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.statusbar_desaturation = clamped;
    }
    if let Some(child_id) = child_id {
        let is_desat = sim
            .widgets
            .get(id)
            .map(|f| f.statusbar_desaturation > 0.0)
            .unwrap_or(false);
        if let Some(child) = sim.widgets.get_mut_visual(child_id) {
            child.desaturated = is_desat;
        }
    }
}

pub(super) fn get_rotates_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let rotates = sim
        .widgets
        .get(id)
        .is_some_and(|f| f.statusbar_rotates_texture);
    drop(sim);
    rotates.into_stack(state)
}

pub(super) fn set_rotates_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let rotates = val_to_bool(stack_val(state, 2));
    let mut sim = borrow_state_mut(state)?;
    set_statusbar_rotation(&mut sim, id, rotates);
    Ok(0)
}

pub(super) fn set_statusbar_rotation(sim: &mut crate::lua_api::SimState, id: u64, rotates: bool) {
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.statusbar_rotates_texture = rotates;
    }
    sim.widgets.mark_statusbar_fill(id);
}

// Aliases
pub(super) fn is_status_bar_desaturated(state: &mut LuaState) -> LuaResult<u32> {
    get_desaturated(state)
}

pub(super) fn get_status_bar_desaturation(state: &mut LuaState) -> LuaResult<u32> {
    get_desaturation(state)
}

pub(super) fn get_status_bar_desaturated(state: &mut LuaState) -> LuaResult<u32> {
    get_desaturated(state)
}

// ---------------------------------------------------------------------------
// register_statusbar
// ---------------------------------------------------------------------------

/// `Enum.StatusBarRenderMode.Radial`.
#[cfg(feature = "retail-12-1-0")]
const RENDER_MODE_RADIAL: f64 = 1.0;

#[cfg(feature = "retail-12-1-0")]
fn set_render_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::lua_api::methods::frame_id_from_stack(state, 1)?;
    let radial = is_radial_mode_argument(state)?;
    let mut sim = borrow_state_mut(state)?;
    if !sim.widgets.set_radial_statusbar(id, radial) {
        return Ok(0);
    }
    // The linear mode draws the whole texture again.
    if let Some(fill) = statusbar_child_id(&sim, id).filter(|_| !radial) {
        sim.widgets.clear_radial_progress(fill);
    }
    sim.widgets.mark_statusbar_fill(id);
    Ok(0)
}

/// VERIFIED (answer 499): a string counts as its number, or as 0 without one. Only the low
/// byte of the integer is checked and used.
#[cfg(feature = "retail-12-1-0")]
fn is_radial_mode_argument(state: &LuaState) -> LuaResult<bool> {
    use crate::lua_api::globals::real::stdlib_arguments::{coerce_number, usage_error};

    const USAGE: &str = "Usage: self:SetRenderMode(renderMode)";
    let value = stack_val(state, 2);
    let mode = match coerce_number(state, value) {
        Some(mode) => mode,
        None if matches!(value, Val::Str(_)) => 0.0,
        None => return Err(usage_error(state, 2, USAGE)),
    };
    match mode as i64 as u8 {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(usage_error(state, 2, USAGE)),
    }
}

#[cfg(feature = "retail-12-1-0")]
fn get_render_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::lua_api::methods::frame_id_from_stack(state, 1)?;
    let radial = borrow_state(state)?.widgets.is_radial_statusbar(id);
    state.push(Val::Num(if radial { RENDER_MODE_RADIAL } else { 0.0 }));
    Ok(1)
}

pub(super) const STATUSBAR_METHODS: &[(&str, rilua::vm::closure::RustFn)] = &[
    // Colors + texture
    ("SetStatusBarColor", set_status_bar_color),
    ("SetColorFill", set_color_fill),
    ("SetStatusBarTexture", set_status_bar_texture),
    ("GetStatusBarTexture", get_status_bar_texture),
    ("GetStatusBarColor", get_status_bar_color),
    // Fill direction / reverse
    ("SetFillStyle", set_fill_style),
    ("GetFillStyle", get_fill_style),
    ("SetReverseFill", set_reverse_fill),
    ("GetReverseFill", get_reverse_fill),
    // Interpolation (smooth value changes)
    ("GetInterpolatedValue", get_interpolated_value),
    ("IsInterpolating", is_interpolating),
    ("SetToTargetValue", set_to_target_value),
    ("SetTimerDuration", set_timer_duration),
    ("GetTimerDuration", get_timer_duration),
    // Render mode
    #[cfg(feature = "retail-12-1-0")]
    ("SetRenderMode", set_render_mode),
    #[cfg(feature = "retail-12-1-0")]
    ("GetRenderMode", get_render_mode),
    // Desaturation
    ("SetStatusBarDesaturated", set_desaturated),
    ("GetStatusBarDesaturated", get_status_bar_desaturated),
    ("SetStatusBarDesaturation", set_desaturation),
    ("GetStatusBarDesaturation", get_status_bar_desaturation),
    ("IsStatusBarDesaturated", is_status_bar_desaturated),
    // Rotation
    ("SetRotatesTexture", set_rotates_texture),
    ("GetRotatesTexture", get_rotates_texture),
];

pub(super) fn register_statusbar(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in STATUSBAR_METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    Ok(())
}
