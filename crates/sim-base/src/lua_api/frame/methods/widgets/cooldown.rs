use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_bridge::IntoStack;
use crate::lua_bridge::table_set_rust_fn;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

pub(super) fn pause(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(f) = sim.widgets.get_mut_visual(id) {
        f.cooldown_paused = true;
    }
    Ok(0)
}

pub(super) fn is_paused(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let v = sim
        .widgets
        .get(id)
        .map(|f| f.cooldown_paused)
        .unwrap_or(false);
    drop(sim);
    v.into_stack(state)
}

/// `Pause` and `IsPaused` of a Cooldown. The shared index has the methods of the
/// same name of the animation types; no other native type has them.
pub(crate) fn register_cooldown_playback_methods(
    state: &mut LuaState,
    index: GcRef<Table>,
) -> LuaResult<()> {
    table_set_rust_fn(state, index, "Pause", pause)?;
    table_set_rust_fn(state, index, "IsPaused", is_paused)
}
