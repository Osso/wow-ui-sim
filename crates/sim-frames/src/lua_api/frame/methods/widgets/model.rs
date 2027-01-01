//! Model and ModelScene widget methods (stubs + partial impl).

#[cfg(any(
    not(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    )),
    not(feature = "client-wrath")
))]
use sim_base::lua_api::frame::methods::widgets::model::SKIP_3D_RENDERING;
#[cfg(not(feature = "client-wrath"))]
pub mod actor_transmog;
pub mod map_scene;
pub mod model_scene;
pub mod model_scene_actors;
#[cfg(all(
    feature = "retail-12-0-5",
    any(feature = "profile-retail", feature = "client-ptr")
))]
mod model_unit;
#[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
pub mod model_unit_guid;
#[cfg(not(feature = "client-wrath"))]
pub mod read_back;
#[cfg(not(feature = "client-wrath"))]
pub mod sheathed;

use super::shared::{bool_arg, val_to_f64};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_bridge::IntoStack;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn get_model(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let path = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .and_then(|f| f.model_state().model_path.clone())
            .unwrap_or_default()
    };
    let val = create_string(state, &path);
    val.into_stack(state)
}

pub fn set_model_scale(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let scale = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.update_model_state(scale != 1.0, |model| model.model_transform.scale = scale);
    }
    Ok(0)
}

pub fn get_model_scale(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.model_state().model_transform.scale as f64)
        .unwrap_or(1.0);
    drop(sim);
    v.into_stack(state)
}

pub fn set_position(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let x = val_to_f64(stack_val(state, 2)) as f32;
    let y = val_to_f64(stack_val(state, 3)) as f32;
    let z = val_to_f64(stack_val(state, 4)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        let position = (x, y, z);
        f.update_model_state(position != (0.0, 0.0, 0.0), |model| {
            model.model_transform.position = position;
        });
    }
    Ok(0)
}

pub fn get_position(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let (x, y, z) = sim
        .widgets
        .get(id)
        .map(|f| {
            let p = f.model_state().model_transform.position;
            (p.0 as f64, p.1 as f64, p.2 as f64)
        })
        .unwrap_or((0.0, 0.0, 0.0));
    drop(sim);
    (x, y, z).into_stack(state)
}

pub fn set_facing(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let rad = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.update_model_state(rad != 0.0, |model| model.model_transform.facing = rad);
    }
    Ok(0)
}

pub fn get_facing(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.model_state().model_transform.facing as f64)
        .unwrap_or(0.0);
    drop(sim);
    v.into_stack(state)
}

pub fn set_animation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let anim_id = val_to_f64(stack_val(state, 2)) as i32;
    let variation = val_to_f64(stack_val(state, 3)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        let model = f.model_state_mut();
        model.model_appearance.animation_id = Some(anim_id);
        model.actor.animation_variation = variation;
    }
    Ok(0)
}

pub fn set_display_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let display_id = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        let model = frame.model_state_mut();
        model.model_path = None;
        model.model_file_id = None;
        #[cfg(not(feature = "client-wrath"))]
        actor_transmog::clear_preview(model);
        model.model_appearance.display_info = Some(display_id);
        model.model_appearance.creature_id = None;
    }
    Ok(0)
}

/// Records `displayID` on the actor handle, mirroring
/// `Actor:SetModelByCreatureDisplayID` from
/// `vendor/wow-ui-source/Interface/AddOns/Blizzard_SharedXML/ModelSceneActorMixin.lua`.
/// The optional `useCachedModelIfAvailable` flag is stored verbatim — the
/// simulator's 3D path is intentionally stubbed, so the flag never drives
/// a real renderer; tests still see the value the addon passed.
pub fn set_model_by_creature_display_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let display_id = val_to_f64(stack_val(state, 2)) as i32;
    let use_cached = bool_arg(state, 3);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        let model = frame.model_state_mut();
        model.model_path = None;
        model.model_file_id = None;
        model.model_appearance.display_info = Some(display_id);
        model.model_appearance.creature_id = None;
        model.model_appearance.use_cached_model = use_cached;
    }
    Ok(0)
}

pub fn set_creature(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let creature_id = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        let model = frame.model_state_mut();
        model.model_path = None;
        model.model_file_id = None;
        model.model_appearance.display_info = None;
        model.model_appearance.creature_id = Some(creature_id);
    }
    Ok(0)
}

pub fn clear_model(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(model) = sim
        .widgets
        .get_mut_visual(id)
        .and_then(|frame| frame.existing_model_state_mut())
    {
        model.model_path = None;
        model.model_file_id = None;
        model.model_appearance.display_info = None;
        model.model_appearance.creature_id = None;
        model.model_appearance.animation_id = None;
        model.model_appearance.sequence_id = None;
        model.model_appearance.sequence_time_ms = None;
    }
    Ok(0)
}

pub fn get_display_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.model_state().model_appearance.display_info)
        .unwrap_or(0);
    (value as f64).into_stack(state)
}

pub fn get_model_file_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .and_then(|f| f.model_state().model_file_id)
        .unwrap_or(0);
    drop(sim);
    (v as f64).into_stack(state)
}

pub fn set_model_alpha(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let alpha = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.update_model_state(alpha != 1.0, |model| model.model_rendering.alpha = alpha);
    }
    Ok(0)
}

pub fn set_do_blend(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = bool_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.update_model_state(!enabled, |model| {
            model.player_model_state.do_blend = enabled;
        });
    }
    Ok(0)
}

pub fn apply_spell_visual_kit(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let anim_kit = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().player_model_state.active_anim_kit = Some(anim_kit);
    }
    Ok(0)
}

pub fn get_do_blend(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().player_model_state.do_blend)
        .unwrap_or(false);
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub fn set_keep_model_on_hide(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let keep = bool_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.update_model_state(keep, |model| {
            model.player_model_state.keep_model_on_hide = keep;
        });
    }
    Ok(0)
}

pub fn get_keep_model_on_hide(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let keep = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().player_model_state.keep_model_on_hide)
        .unwrap_or(false);
    state.push(Val::Bool(keep));
    Ok(1)
}

pub fn set_item(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let item = stringish_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().player_model_state.last_item = item;
    }
    Ok(0)
}

pub fn set_item_appearance(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let appearance = stringish_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().player_model_state.last_item_appearance = appearance;
    }
    Ok(0)
}

pub fn play_anim_kit(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let anim_kit = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().player_model_state.active_anim_kit = Some(anim_kit);
    }
    Ok(0)
}

pub fn stop_anim_kit(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().player_model_state.active_anim_kit = None;
    }
    Ok(0)
}

pub fn can_set_unit(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(true));
    Ok(1)
}

/// Model side of the shared `SetUnit` name; dispatched by `widgets::set_unit`.
pub(super) fn set_model_unit(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ))]
    {
        model_unit::assign_unit(state)
    }
    #[cfg(not(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    )))]
    {
        SKIP_3D_RENDERING(state)
    }
}

pub fn set_model_by_unit(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ))]
    {
        return model_unit::assign_unit(state);
    }
    #[cfg(not(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    )))]
    {
        let id = frame_id_from_stack(state, 1)?;
        let unit = stringish_arg(state, 2);
        #[cfg(not(feature = "client-wrath"))]
        actor_transmog::dress_by_unit(state, id, unit.as_deref())?;
        let mut sim = borrow_state_mut(state)?;
        if let Some(f) = sim.widgets.get_mut_visual(id) {
            f.model_state_mut().player_model_state.last_unit = unit;
        }
        drop(sim);
        state.push(Val::Bool(true));
        Ok(1)
    }
}

fn stringish_arg(state: &LuaState, index: i32) -> Option<String> {
    match stack_val(state, index) {
        Val::Str(str_ref) => {
            let lua_str = state.gc.string_arena.get(str_ref)?;
            String::from_utf8(lua_str.data().to_vec()).ok()
        }
        Val::Num(n) if n.fract() == 0.0 => Some((n as i64).to_string()),
        Val::Num(n) => Some(n.to_string()),
        _ => None,
    }
}

pub fn set_actor_pitch(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let pitch = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().actor_pitch = pitch;
    }
    Ok(0)
}

pub fn get_actor_pitch(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let pitch = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().actor_pitch as f64)
        .unwrap_or(0.0);
    pitch.into_stack(state)
}

pub fn set_actor_roll(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let roll = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().actor_roll = roll;
    }
    Ok(0)
}

pub fn get_actor_roll(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let roll = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().actor_roll as f64)
        .unwrap_or(0.0);
    roll.into_stack(state)
}

pub fn get_model_alpha(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.model_state().model_rendering.alpha as f64)
        .unwrap_or(1.0);
    drop(sim);
    v.into_stack(state)
}

pub fn set_shadow_effect(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let effect = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().model_rendering.shadow_effect = effect;
    }
    Ok(0)
}

pub fn get_shadow_effect(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let v = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_rendering.shadow_effect as f64)
        .unwrap_or(0.0);
    v.into_stack(state)
}

pub fn set_particles_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = bool_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().model_rendering.particles_enabled = enabled;
    }
    Ok(0)
}

pub fn set_use_gbuffer(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let enabled = bool_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().model_rendering.use_gbuffer = enabled;
    }
    Ok(0)
}

pub fn set_sequence(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let seq = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        let appearance = &mut frame.model_state_mut().model_appearance;
        appearance.sequence_id = Some(seq);
        appearance.sequence_time_ms = None;
    }
    Ok(0)
}

pub fn set_sequence_time(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let seq = val_to_f64(stack_val(state, 2)) as i32;
    let time = val_to_f64(stack_val(state, 3)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        let appearance = &mut frame.model_state_mut().model_appearance;
        appearance.sequence_id = Some(seq);
        appearance.sequence_time_ms = Some(time);
    }
    Ok(0)
}

pub fn has_animation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let has_animation = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|frame| frame.model_state().model_appearance.animation_id)
        .is_some();
    state.push(Val::Bool(has_animation));
    Ok(1)
}

pub fn refresh_unit(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().model_appearance.refresh_unit_count += 1;
    }
    Ok(0)
}

pub fn refresh_camera(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().model_appearance.refresh_camera_count += 1;
    }
    Ok(0)
}

pub fn get_camera_distance(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.model_state().model_transform.camera.distance as f64)
        .unwrap_or(0.0);
    drop(sim);
    v.into_stack(state)
}

pub fn set_camera_distance(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let dist = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().model_transform.camera.distance = dist;
    }
    Ok(0)
}

pub fn get_camera_facing(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.model_state().model_transform.camera.facing as f64)
        .unwrap_or(0.0);
    drop(sim);
    v.into_stack(state)
}

pub fn set_camera_facing(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let rad = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().model_transform.camera.facing = rad;
    }
    Ok(0)
}

pub fn get_camera_target(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let t = sim
        .widgets
        .get(id)
        .map(|f| f.model_state().model_transform.camera.target)
        .unwrap_or((0.0, 0.0, 0.0));
    drop(sim);
    (t.0 as f64, t.1 as f64, t.2 as f64).into_stack(state)
}

pub fn set_camera_target(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let x = val_to_f64(stack_val(state, 2)) as f32;
    let y = val_to_f64(stack_val(state, 3)) as f32;
    let z = val_to_f64(stack_val(state, 4)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().model_transform.camera.target = (x, y, z);
    }
    Ok(0)
}

pub fn get_camera_roll(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let v = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_transform.camera.roll as f64)
        .unwrap_or(0.0);
    v.into_stack(state)
}

pub fn set_camera_roll(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let roll = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.model_state_mut().model_transform.camera.roll = roll;
    }
    Ok(0)
}

pub fn stub_nil(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}

pub fn transform_camera_space_to_model_space(state: &mut LuaState) -> LuaResult<u32> {
    state.push(stack_val(state, 2));
    Ok(1)
}

pub fn stub_zero(state: &mut LuaState) -> LuaResult<u32> {
    0.0_f64.into_stack(state)
}

pub fn stub_true(state: &mut LuaState) -> LuaResult<u32> {
    true.into_stack(state)
}

/// Permanent 3D non-goal; user-approved, not native evidence: no model loads,
/// so the documented `success` return is false.
#[cfg(ptr_forever_api)]
pub fn set_model_by_unit_creature_display_id(state: &mut LuaState) -> LuaResult<u32> {
    false.into_stack(state)
}
