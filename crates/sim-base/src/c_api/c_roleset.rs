use crate::lua_api::SimState;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_set_num;
use rilua::Val;
use rilua::vm::state::LuaState;

/// Roleset that hides its frames whatever filters are active.
const ALWAYS_BLOCKED: &str = "alwaysBlocked";

/// Whether the active filters hide a frame tagged with `rolesets`.
///
/// Untagged frames are never filtered (INFERRED: tagging is opt-in, and an
/// allowlist hiding untagged frames would hide UIParent).
fn is_filtered(rolesets: &[String], blocked: &[String], allowed: &[String]) -> bool {
    if rolesets.is_empty() {
        return false;
    }
    let blocked_hit = rolesets
        .iter()
        .any(|name| name == ALWAYS_BLOCKED || blocked.contains(name));
    let allowed_miss = !allowed.is_empty() && !rolesets.iter().any(|name| allowed.contains(name));
    blocked_hit || allowed_miss
}

/// Change a frame's tags and reevaluate it against the active filters.
pub fn update_frame_rolesets(sim: &mut SimState, id: u64, update: impl FnOnce(&mut Vec<String>)) {
    let Some(frame) = sim.widgets.get_mut(id) else {
        return;
    };
    update(&mut frame.rolesets);
    refresh_frame_roleset_filter(sim, id);
}

/// Parse a comma-separated roleset list, dropping blanks and duplicates.
pub fn split_roleset_list(list: &str) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for name in list
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        if !names.iter().any(|existing| existing == name) {
            names.push(name.to_string());
        }
    }
    names
}

pub fn refresh_frame_roleset_filter(sim: &mut SimState, id: u64) {
    let Some(frame) = sim.widgets.get(id) else {
        return;
    };
    let filtered = is_filtered(
        &frame.rolesets,
        &sim.active_blocked_rolesets,
        &sim.active_allowed_rolesets,
    );
    sim.set_frame_roleset_filtered(id, filtered);
}

pub fn push_names(state: &mut LuaState, names: &[String]) {
    let result = create_table(state);
    let Val::Table(array) = result else {
        unreachable!("create_table must return a table");
    };
    for (index, name) in names.iter().enumerate() {
        let name = create_string(state, name);
        table_set_num(state, array, (index + 1) as f64, name);
    }
    state.push(result);
}
