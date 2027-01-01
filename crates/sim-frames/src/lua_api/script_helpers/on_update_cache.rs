use sim_base::lua_api::script_helpers::on_update_cache::is_animation_object;
pub(super) use sim_base::lua_api::script_helpers::on_update_cache::sync_animation_script_flags;
use std::collections::HashSet;

use rilua::Val;
use rilua::vm::state::LuaState;

use super::ON_POST_UPDATE_SCRIPTS_KEY;
use super::ON_UPDATE_SCRIPTS_KEY;
use super::registry_table;

/// Rebuild the lists of `OnUpdate` objects from registry handler caches if
/// incremental sync previously missed updates due borrow contention.
pub fn reconcile_on_update_runtime_cache_if_dirty(state: &mut LuaState) {
    use crate::lua_api::env::WowLuaAppData;

    let is_dirty = state
        .app_data::<WowLuaAppData>()
        .is_some_and(|app| app.on_update_cache_dirty);
    if !is_dirty {
        return;
    }

    let tracked = collect_on_update_handler_ids(state);

    let Some(app) = state.app_data_mut::<WowLuaAppData>() else {
        return;
    };
    let Ok(mut sim) = app.sim_state.try_borrow_mut() else {
        app.on_update_cache_dirty = true;
        return;
    };
    app.on_update_cache_dirty = false;

    let all_animations: Vec<u64> = sim.anim_frame_to_anim.keys().copied().collect();
    let (animations, frames): (HashSet<u64>, HashSet<u64>) = tracked
        .into_iter()
        .partition(|&id| is_animation_object(&sim, id));
    sim.on_update_animations = animations;
    sim.on_update_frames.synchronize(&frames);
    drop(sim);
    for animation_id in all_animations {
        sync_animation_script_flags(state, animation_id);
    }
}

fn collect_on_update_handler_ids(state: &mut LuaState) -> HashSet<u64> {
    let mut tracked = HashSet::new();
    collect_handler_ids_from_cache_table(state, ON_UPDATE_SCRIPTS_KEY, &mut tracked);
    collect_handler_ids_from_cache_table(state, ON_POST_UPDATE_SCRIPTS_KEY, &mut tracked);
    tracked
}

fn collect_handler_ids_from_cache_table(
    state: &mut LuaState,
    cache_key: &'static str,
    tracked: &mut HashSet<u64>,
) {
    let Some(table_ref) = registry_table(state, cache_key) else {
        return;
    };
    let Some(table) = state.gc.tables.get(table_ref) else {
        return;
    };

    for (index, value) in table.array_slice().iter().enumerate() {
        if !matches!(value, Val::Nil) {
            tracked.insert(index as u64 + 1);
        }
    }

    for (key, value) in table.hash_entries() {
        if matches!(value, Val::Nil) {
            continue;
        }
        let Some(widget_id) = numeric_key_to_widget_id(key) else {
            continue;
        };
        tracked.insert(widget_id);
    }
}

fn numeric_key_to_widget_id(key: Val) -> Option<u64> {
    let Val::Num(raw_id) = key else {
        return None;
    };
    if !raw_id.is_finite() || raw_id <= 0.0 {
        return None;
    }
    let widget_id = raw_id as u64;
    ((widget_id as f64 - raw_id).abs() <= f64::EPSILON).then_some(widget_id)
}

/// The subset of `frame_ids` that have an OnPostUpdate handler, in order.
pub fn frames_with_on_post_update(state: &mut LuaState, frame_ids: &[u64]) -> Vec<u64> {
    let Some(table_ref) = registry_table(state, ON_POST_UPDATE_SCRIPTS_KEY) else {
        return Vec::new();
    };
    let Some(table) = state.gc.tables.get(table_ref) else {
        return Vec::new();
    };
    frame_ids
        .iter()
        .copied()
        .filter(|&id| !matches!(table.get_int(id as i64), Val::Nil))
        .collect()
}
