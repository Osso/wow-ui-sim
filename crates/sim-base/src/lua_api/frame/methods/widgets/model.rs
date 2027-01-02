pub mod map_scene;
pub mod model_scene_actors;
#[cfg(not(feature = "client-wrath"))]
pub mod read_back;

use crate::lua_api::globals::real::usage_errors::usage_error;
pub(crate) use map_scene::MAP_SCENE_METHODS;

use super::shared::val_to_f64;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_api::methods::table_get_static;
use crate::lua_bridge::{FromStack, IntoStack, stack_val, table_set_rust_fn};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

pub fn set_model(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let path = super::shared::opt_string(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        let model = frame.model_state_mut();
        model.model_path = path;
        model.model_file_id = None;
    }
    Ok(0)
}

/// `Actor:SetModelByFileID(fileID)`: stores the model file ID that
/// `GetModelFileID` reports. Called by Blizzard's
/// `ScriptAnimatedModelSceneActor:SetEffect` (`ScriptAnimatedModelSceneActor.lua:67`).
/// The 3D renderer is an intentional gap; only the selected source is modeled.
pub(super) fn set_model_by_file_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let file_id = val_to_f64(stack_val(state, 2)) as i64;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        let model = frame.model_state_mut();
        model.model_path = None;
        model.model_file_id = Some(file_id);
        model.model_appearance.display_info = None;
        model.model_appearance.creature_id = None;
    }
    Ok(0)
}

pub(super) fn set_actor_yaw(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let yaw = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().actor_yaw = yaw;
    }
    Ok(0)
}

pub(super) fn get_actor_yaw(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let yaw = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().actor_yaw as f64)
        .unwrap_or(0.0);
    yaw.into_stack(state)
}

pub(super) fn set_particle_override_scale(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let scale = Option::<f64>::from_stack(state, 2)?.map(|value| value as f32);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().particle_override_scale = scale;
    }
    Ok(0)
}

pub(super) fn get_particle_override_scale(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let scale = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.model_state().particle_override_scale);
    if let Some(scale) = scale {
        (scale as f64).into_stack(state)
    } else {
        state.push(Val::Nil);
        Ok(1)
    }
}

// Stubs

pub fn stub_variadic(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub fn stub_one(state: &mut LuaState) -> LuaResult<u32> {
    1.0_f64.into_stack(state)
}

pub fn stub_false(state: &mut LuaState) -> LuaResult<u32> {
    false.into_stack(state)
}

pub const SKIP_3D_RENDERING: rilua::vm::closure::RustFn = stub_variadic;

/// The own methods of `ModelFFX`. Permanent 3D non-goal: no light is stored, and no method reads one.
pub(crate) const MODEL_FFX_METHODS: &[(&str, rilua::RustFn)] = &[
    ("AddCharacterLight", |state| {
        check_light(state, "Usage: self:AddCharacterLight([index], light)")
    }),
    ("AddLight", |state| {
        check_light(state, "Usage: self:AddLight([index], light)")
    }),
    ("AddPetLight", |state| {
        check_light(state, "Usage: self:AddPetLight([index], light)")
    }),
    ("ResetLights", SKIP_3D_RENDERING),
];

/// Clean room answer 273: the index position must be present, as nil or a number that is not
/// negative. The light is a table, and only its `point` is required.
fn check_light(state: &mut LuaState, usage: &str) -> LuaResult<u32> {
    let index_is_valid = match stack_val(state, 2) {
        Val::Nil => true,
        Val::Num(index) => index >= 0.0,
        _ => false,
    };
    let light = stack_val(state, 3);
    let has_point =
        matches!(light, Val::Table(_)) && !table_get_static(state, light, "point").is_nil();
    if index_is_valid && has_point {
        return Ok(0);
    }
    Err(usage_error(state, 3, usage))
}

/// Permanent 3D non-goal: accept the documented CinematicModel inputs without rendering.
/// `FrameAPICinematicModelDocumentation.lua` of each client but Wrath.
const CINEMATIC_METHODS: &[(&str, rilua::RustFn)] = &[
    ("InitializeCamera", cinematic_initialize_camera),
    ("InitializePanCamera", cinematic_initialize_camera),
    ("SetFacingLeft", cinematic_set_facing_left),
    ("SetHeightFactor", cinematic_numbers::<1>),
    ("SetTargetDistance", cinematic_numbers::<1>),
    ("SetPanDistance", cinematic_numbers::<1>),
    ("SetAnimOffset", cinematic_numbers::<1>),
    ("SetCreatureData", cinematic_numbers::<1>),
    ("SetSpellVisualKit", cinematic_numbers::<1>),
    ("SetFadeTimes", cinematic_numbers::<2>),
    ("SetJumpInfo", cinematic_numbers::<2>),
    ("StartPan", cinematic_numbers::<2>),
    ("StopPan", SKIP_3D_RENDERING),
    ("EquipItem", cinematic_numbers::<1>),
    ("UnequipItems", SKIP_3D_RENDERING),
];

pub(crate) fn register_cinematic_methods(
    state: &mut LuaState,
    index: GcRef<Table>,
) -> LuaResult<()> {
    for (name, function) in CINEMATIC_METHODS {
        table_set_rust_fn(state, index, name, *function)?;
    }
    Ok(())
}

/// Permanent 3D non-goal: accept documented actor blend operations without rendering.
pub(crate) fn register_model_scene_actor_methods(
    state: &mut LuaState,
    index: GcRef<Table>,
) -> LuaResult<()> {
    #[cfg(not(feature = "client-wrath"))]
    read_back::register_actor(state, index)?;
    // FrameAPIModelSceneFrameActorBaseDocumentation.lua:151,231,415,469,585.
    for (name, function) in [
        ("SetModelByFileID", set_model_by_file_id as rilua::RustFn),
        ("SetYaw", set_actor_yaw),
        ("GetYaw", get_actor_yaw),
        ("SetParticleOverrideScale", set_particle_override_scale),
        ("GetParticleOverrideScale", get_particle_override_scale),
        ("PlayAnimationKit", SKIP_3D_RENDERING),
        ("StopAnimationKit", SKIP_3D_RENDERING),
        // No model loads, so there is no box; ModelSceneActorMixin.lua accepts nil here.
        ("GetActiveBoundingBox", SKIP_3D_RENDERING),
        ("IsLoaded", stub_false),
    ] {
        table_set_rust_fn(state, index, name, function)?;
    }
    Ok(())
}

fn cinematic_initialize_camera(state: &mut LuaState) -> LuaResult<u32> {
    frame_id_from_stack(state, 1)?;
    Option::<f64>::from_stack(state, 2)?;
    Ok(0)
}

fn cinematic_set_facing_left(state: &mut LuaState) -> LuaResult<u32> {
    frame_id_from_stack(state, 1)?;
    match stack_val(state, 2) {
        Val::Bool(_) | Val::Nil => Ok(0),
        _ => Err(rilua::runtime_error("isFacingLeft must be a boolean")),
    }
}

/// The first `COUNT` arguments are required numbers.
fn cinematic_numbers<const COUNT: i32>(state: &mut LuaState) -> LuaResult<u32> {
    frame_id_from_stack(state, 1)?;
    for index in 0..COUNT {
        f64::from_stack(state, index + 2)?;
    }
    Ok(0)
}
