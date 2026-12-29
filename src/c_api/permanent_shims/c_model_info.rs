//! C_ModelInfo permanent shim — 3D model scene rendering is out of scope.

use crate::lua_api::methods::{call_function_state, create_string, create_table, table_set_static};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

use crate::c_api::{global_val, set_global_val};
use sim_data_profile::model_scene::{self, Actor, Camera};

pub fn register_c_model_info(state: &mut LuaState) -> LuaResult<()> {
    let t = create_table(state);
    let Val::Table(t_ref) = t else {
        unreachable!("create_table must return a table");
    };
    register_model_scene_stubs(state, t_ref)?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetModelSceneInfoByID",
        c_model_info_get_model_scene_info_by_id,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetModelSceneActorInfoByID",
        c_model_info_get_model_scene_actor_info_by_id,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetModelSceneActorDisplayInfoByID",
        c_model_info_get_model_scene_actor_display_info_by_id,
    )?;
    table_set_rust_fn_static(
        state,
        t_ref,
        "GetModelSceneCameraInfoByID",
        c_model_info_get_model_scene_camera_info_by_id,
    )?;
    set_global_val(state, "C_ModelInfo", t);
    Ok(())
}

fn register_model_scene_stubs(state: &mut LuaState, t_ref: GcRef<Table>) -> LuaResult<()> {
    const NOOPS: &[&str] = &[
        "AddActiveModelScene",
        "AddActiveModelSceneActor",
        "ClearActiveModelScene",
        "ClearActiveModelSceneActor",
    ];
    for name in NOOPS {
        table_set_rust_fn_static(state, t_ref, name, |_state| Ok(0))?;
    }
    Ok(())
}

/// An ID without a row gives no values (clean-room answer 487), also in the functions below.
fn c_model_info_get_model_scene_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let scene_id = i64::from_stack(state, 1)?;
    let Some(scene_type) = model_scene::scene_type(scene_id) else {
        return Ok(0);
    };

    let (camera_ids, actor_ids) = scene_member_tables(state, scene_id);
    state.push(Val::Num(scene_type as f64));
    state.push(camera_ids);
    state.push(actor_ids);
    state.push(Val::Num(0.0));
    Ok(4)
}

fn scene_member_tables(state: &mut LuaState, scene_id: i64) -> (Val, Val) {
    let camera_ids = create_table(state);
    let actor_ids = create_table(state);
    for (index, camera) in model_scene::scene_cameras(scene_id).enumerate() {
        set_array_number(state, camera_ids, index + 1, camera.id as f64);
    }
    for (index, actor) in model_scene::scene_actors(scene_id).enumerate() {
        set_array_number(state, actor_ids, index + 1, actor.id as f64);
    }
    (camera_ids, actor_ids)
}

fn c_model_info_get_model_scene_actor_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let actor_id = i64::from_stack(state, 1)?;
    let Some(actor) = model_scene::actor(actor_id) else {
        return Ok(0);
    };

    let info = create_table(state);
    state.push(info); // Rooted while CreateVector3D runs Lua.
    set_vector(state, info, "position", actor.position)?;
    let tag = create_string(state, actor.tag);
    table_set_static(state, info, "scriptTag", tag);
    set_actor_fields(state, info, actor);
    Ok(1)
}

/// `info` must be on the stack: `CreateVector3D` is a Lua function.
fn set_vector(
    state: &mut LuaState,
    info: Val,
    name: &'static str,
    value: [f32; 3],
) -> LuaResult<()> {
    let factory = global_val(state, "CreateVector3D");
    let vector = call_function_state(state, factory, &value.map(number))?;
    table_set_static(state, info, name, vector);
    Ok(())
}

/// `UIModelSceneActorFlag` (`UIModelInfoSharedDocumentation.lua`) names the origin bits.
fn set_actor_fields(state: &mut LuaState, info: Val, actor: &Actor) {
    for (name, value) in [
        ("modelActorID", Val::Num(actor.id as f64)),
        ("yaw", number(actor.yaw)),
        ("pitch", number(actor.pitch)),
        ("roll", number(actor.roll)),
        (
            "normalizeScaleAggressiveness",
            number(actor.normalized_scale),
        ),
        ("useCenterForOriginX", Val::Bool(actor.flags & 2 != 0)),
        ("useCenterForOriginY", Val::Bool(actor.flags & 4 != 0)),
        ("useCenterForOriginZ", Val::Bool(actor.flags & 8 != 0)),
        ("modelActorDisplayID", optional_id(actor.display)),
    ] {
        table_set_static(state, info, name, value);
    }
}

fn c_model_info_get_model_scene_actor_display_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let display_id = i64::from_stack(state, 1)?;
    let Some(display) = model_scene::actor_display(display_id) else {
        return Ok(0);
    };
    let info = create_table(state);
    for (name, value) in [
        ("animation", Val::Num(display.animation as f64)),
        ("animationVariation", Val::Num(display.variation as f64)),
        ("animSpeed", number(display.speed)),
        ("animationKitID", optional_id(display.animation_kit)),
        ("spellVisualKitID", optional_id(display.spell_visual_kit)),
        ("alpha", number(display.alpha)),
        ("scale", number(display.scale)),
    ] {
        table_set_static(state, info, name, value);
    }
    state.push(info);
    Ok(1)
}

fn number(value: f32) -> Val {
    Val::Num(value.into())
}

/// A zero foreign key in the client tables means that there is no row.
fn optional_id(id: i64) -> Val {
    if id == 0 {
        Val::Nil
    } else {
        Val::Num(id as f64)
    }
}

fn c_model_info_get_model_scene_camera_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let camera_id = i64::from_stack(state, 1)?;
    let Some(camera) = model_scene::camera(camera_id) else {
        return Ok(0);
    };

    let info = create_table(state);
    state.push(info); // Rooted while CreateVector3D runs Lua.
    set_vector(state, info, "target", camera.target)?;
    set_vector(
        state,
        info,
        "zoomedTargetOffset",
        camera.zoomed_target_offset,
    )?;
    let tag = create_string(state, camera.tag);
    table_set_static(state, info, "scriptTag", tag);
    let camera_type = create_string(state, CAMERA_TYPE);
    table_set_static(state, info, "cameraType", camera_type);
    set_camera_numbers(state, info, camera);
    Ok(1)
}

/// The name of table value 0, the only one in the tables (clean-room answer 489: VERIFIED on
/// Retail, Mists and Forever).
const CAMERA_TYPE: &str = "OrbitCamera";

fn set_camera_numbers(state: &mut LuaState, info: Val, camera: &Camera) {
    let [yaw, pitch, roll] = camera.yaw_pitch_roll;
    let [zoomed_yaw, zoomed_pitch, zoomed_roll] = camera.zoomed_yaw_pitch_roll;
    let [min_zoom, max_zoom] = camera.zoom_range;
    for (name, value) in [
        ("modelSceneCameraID", Val::Num(camera.id as f64)),
        ("yaw", number(yaw)),
        ("pitch", number(pitch)),
        ("roll", number(roll)),
        ("zoomDistance", number(camera.zoom)),
        ("minZoomDistance", number(min_zoom)),
        ("maxZoomDistance", number(max_zoom)),
        ("zoomedYawOffset", number(zoomed_yaw)),
        ("zoomedPitchOffset", number(zoomed_pitch)),
        ("zoomedRollOffset", number(zoomed_roll)),
        ("flags", Val::Num(camera.flags.into())),
    ] {
        table_set_static(state, info, name, value);
    }
}

fn set_array_number(state: &mut LuaState, table: Val, index: usize, value: f64) {
    let Val::Table(table_ref) = table else { return };
    let Some(table) = state.gc.tables.get_mut(table_ref) else {
        return;
    };
    let _ = table.raw_set(
        Val::Num(index as f64),
        Val::Num(value),
        &state.gc.string_arena,
    );
    state.gc.barrier_back(table_ref);
}
