//! StatusBar widget methods.

use super::shared::{opt_f32, rgba_from_stack, val_to_bool, val_to_f64};
use crate::lua_api::frame::methods::secret_origin::{require_readable, require_timing_readable};
use crate::lua_api::globals::lua_duration_object::{
    duration_has_secret_values, is_duration_object,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, extract_frame_id, frame_id_from_stack, frame_ref,
    get_or_create_frame_fields, sync_child_to_rilua, table_get_static, table_set_static,
    val_to_string,
};
use crate::lua_bridge::{IntoStack, stack_val, table_set_rust_fn};
use crate::widget::statusbar_fill::{FILL_REVERSE, FILL_STANDARD};
use crate::widget::{VertexColor, WidgetType};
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

/// Resolve or create the bar-texture child, returning its id.
/// Returns `None` if `texture_val` is `Val::Nil` and no bar exists yet.
fn resolve_bar_id(state: &mut LuaState, id: u64, texture_val: rilua::Val) -> LuaResult<u64> {
    let existing = {
        let sim = borrow_state(state)?;
        statusbar_child_id(&sim, id)
    };
    if let Some(bar_id) = existing {
        return Ok(bar_id);
    }
    if let Some(texture_id) = extract_frame_id(state, texture_val) {
        return Ok(texture_id);
    }
    create_bar_texture_child(state, id)
}

/// Create a new Texture child named "BarTexture" under `id`.
fn create_bar_texture_child(state: &mut LuaState, id: u64) -> LuaResult<u64> {
    let mut child = crate::widget::Frame::new(WidgetType::Texture, None, Some(id));
    child.parent_key = Some("BarTexture".to_string());
    let child_id = child.id;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.widgets.register(child);
        sim.widgets.add_child(id, child_id);
        if let Some(parent) = sim.widgets.get_mut_visual(id) {
            parent.statusbar_bar_id = Some(child_id);
            parent
                .children_keys
                .insert("BarTexture".to_string(), child_id);
        }
        sim.invalidate_strata_buckets();
    }
    sync_child_to_rilua(state, id, "BarTexture", child_id)?;
    Ok(child_id)
}

/// Write the texture path/file-id onto the bar child and update parent bookkeeping.
fn apply_bar_texture(
    sim: &mut crate::lua_api::SimState,
    id: u64,
    bar_id: u64,
    path: Option<String>,
    file_id: Option<i64>,
) {
    if let Some(parent) = sim.widgets.get_mut_visual(id) {
        parent.statusbar_bar_id = Some(bar_id);
        parent.statusbar_texture_path = path.clone();
        parent
            .children_keys
            .insert("BarTexture".to_string(), bar_id);
    }
    if let Some(bar) = sim.widgets.get_mut_visual(bar_id) {
        bar.parent_id = Some(id);
        bar.parent_key = Some("BarTexture".to_string());
        bar.texture_file_data_id = file_id;
        bar.color_texture = None;
        apply_statusbar_texture_source(bar, path);
    }
    super::statusbar_fill::place_new_fill(sim, id, bar_id);
}

fn adopt_bar_texture(sim: &mut crate::lua_api::SimState, id: u64, bar_id: u64) {
    let inherited_path = sim
        .widgets
        .get(bar_id)
        .and_then(|bar| bar.atlas.clone().or_else(|| bar.texture.clone()));

    if let Some(parent) = sim.widgets.get_mut_visual(id) {
        parent.statusbar_bar_id = Some(bar_id);
        parent.statusbar_texture_path = inherited_path;
        parent
            .children_keys
            .insert("BarTexture".to_string(), bar_id);
    }

    let mut new_parent = false;
    if let Some(bar) = sim.widgets.get_mut_visual(bar_id) {
        new_parent = bar.parent_id != Some(id);
        bar.parent_id = Some(id);
        bar.parent_key = Some("BarTexture".to_string());
    }
    if new_parent {
        sim.widgets.note_attached(bar_id);
        sim.invalidate_strata_buckets();
    }
    super::statusbar_fill::place_new_fill(sim, id, bar_id);
}

fn apply_statusbar_texture_source(frame: &mut crate::widget::Frame, path: Option<String>) {
    let Some(path) = path else {
        frame.texture = None;
        frame.atlas = None;
        frame.tex_coords = None;
        frame.atlas_tex_coords = None;
        return;
    };

    if let Some(info) = crate::atlas::get_render_atlas_info(&path) {
        let tex_coords = (
            info.info.left_tex_coord,
            info.info.right_tex_coord,
            info.info.top_tex_coord,
            info.info.bottom_tex_coord,
        );
        frame.atlas = Some(path);
        frame.texture = Some(info.info.file.to_string());
        frame.tex_coords = Some(tex_coords);
        frame.atlas_tex_coords = Some(tex_coords);
        return;
    }

    frame.texture = Some(path);
    frame.atlas = None;
    frame.tex_coords = None;
    frame.atlas_tex_coords = None;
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
    let texture_val = stack_val(state, 2);
    let texture_is_userdata = extract_frame_id(state, texture_val).is_some();
    let texture_has_path = val_to_string(state, texture_val).is_some();
    let preserves_existing_source = texture_is_userdata && !texture_has_path;
    let bar_id = resolve_bar_id(state, id, texture_val)?;
    let path = val_to_string(state, texture_val);
    let file_id = match texture_val {
        Val::Num(value) => Some(value as i64),
        _ => None,
    };
    let mut sim = borrow_state_mut(state)?;
    if preserves_existing_source && file_id.is_none() {
        adopt_bar_texture(&mut sim, id, bar_id);
    } else {
        apply_bar_texture(&mut sim, id, bar_id, path, file_id);
    }
    drop(sim);
    state.push(Val::Bool(true));
    Ok(1)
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
    let mut sim = borrow_state_mut(state)?;
    let frame = sim
        .widgets
        .get_mut_visual(id)
        .ok_or_else(|| rilua::runtime_error("StatusBar frame no longer exists"))?;
    frame.statusbar_fill_style = style;
    sim.widgets.mark_statusbar_fill(id);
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
    let style = if val_to_bool(stack_val(state, 2)) {
        FILL_REVERSE
    } else {
        FILL_STANDARD
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.statusbar_fill_style = style;
    }
    sim.widgets.mark_statusbar_fill(id);
    Ok(0)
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

#[cfg(feature = "retail-12-1-0")]
fn set_render_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::lua_api::methods::frame_id_from_stack(state, 1)?;
    let fields = crate::lua_api::methods::get_or_create_frame_fields(state, id);
    let value = crate::lua_bridge::stack_val(state, 2);
    let mode = crate::lua_api::methods::val_to_string(state, value)
        .map(|mode| crate::lua_api::methods::create_string(state, &mode))
        .unwrap_or(value);
    crate::lua_api::methods::table_set(state, fields, "__statusBarRenderMode", mode);
    Ok(0)
}

#[cfg(feature = "retail-12-1-0")]
fn get_render_mode(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::lua_api::methods::frame_id_from_stack(state, 1)?;
    let fields = crate::lua_api::methods::get_or_create_frame_fields(state, id);
    let mode = crate::lua_api::methods::table_get(state, fields, "__statusBarRenderMode");
    if matches!(mode, Val::Nil) {
        let default_mode = crate::lua_api::methods::create_string(state, "Standard");
        state.push(default_mode);
    } else {
        state.push(mode);
    }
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
