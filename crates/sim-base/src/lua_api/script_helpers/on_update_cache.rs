use rilua::Val;
use rilua::vm::state::LuaState;

use crate::lua_api::SimState;

use super::{
    ON_POST_UPDATE_SCRIPTS_KEY, ON_UPDATE_SCRIPTS_KEY, any_script_binding_present_ref,
    registry_table, script_handler_key_ref,
};

pub(super) fn sync_on_update_runtime_cache(state: &mut LuaState, widget_id: u64) {
    use crate::lua_api::env::WowLuaAppData;

    let has_on_update = cached_handler_present(state, ON_UPDATE_SCRIPTS_KEY, widget_id);
    let has_on_post_update = cached_handler_present(state, ON_POST_UPDATE_SCRIPTS_KEY, widget_id);
    let should_track = has_on_update || has_on_post_update;

    let Some(app) = state.app_data_mut::<WowLuaAppData>() else {
        return;
    };
    let Ok(mut sim) = app.sim_state.try_borrow_mut() else {
        app.on_update_cache_dirty = true;
        return;
    };

    if is_animation_object(&sim, widget_id) {
        if should_track {
            sim.on_update_animations.insert(widget_id);
        } else {
            sim.on_update_animations.remove(&widget_id);
        }
    } else if should_track {
        sim.on_update_frames.insert(widget_id);
    } else {
        sim.on_update_frames.remove(widget_id);
    }
}

/// Store whether an animation has the scripts that a group wakes for.
pub fn sync_animation_script_flags(state: &mut LuaState, widget_id: u64) {
    use crate::lua_api::env::WowLuaAppData;

    let mut has_script = |name| {
        let handler_key = script_handler_key_ref(state, name);
        any_script_binding_present_ref(state, widget_id, handler_key)
    };
    let (has_on_play, has_on_finished) = (has_script("OnPlay"), has_script("OnFinished"));
    let Some(app) = state.app_data_mut::<WowLuaAppData>() else {
        return;
    };
    let Ok(mut sim) = app.sim_state.try_borrow_mut() else {
        app.on_update_cache_dirty = true;
        return;
    };
    let Some(&(group_id, index)) = sim.anim_frame_to_anim.get(&widget_id) else {
        return;
    };
    let group = sim.animation_groups.get_mut(&group_id);
    if let Some(animation) = group.and_then(|group| group.animations.get_mut(index)) {
        animation.has_on_play = has_on_play;
        animation.has_on_finished = has_on_finished;
    }
}

pub fn is_animation_object(sim: &SimState, widget_id: u64) -> bool {
    sim.anim_frame_to_group.contains_key(&widget_id)
        || sim.anim_frame_to_anim.contains_key(&widget_id)
}

fn cached_handler_present(state: &mut LuaState, cache_key: &'static str, widget_id: u64) -> bool {
    let Some(table_ref) = registry_table(state, cache_key) else {
        return false;
    };
    state
        .gc
        .tables
        .get(table_ref)
        .map(|table| !matches!(table.get_int(widget_id as i64), Val::Nil))
        .unwrap_or(false)
}
