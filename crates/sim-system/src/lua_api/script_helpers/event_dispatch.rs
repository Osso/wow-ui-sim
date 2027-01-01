use super::ScriptHandlerLookup;
use crate::c_api::on_update_modes::OnUpdateMode;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::frame_ref;
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::string::LuaString;
use rustc_hash::FxHashSet;
use sim_base::lua_api::script_helpers::event_dispatch::call_update_bindings;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_base::lua_api::script_helpers::event_dispatch::collect_all_event_listeners;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_base::lua_api::script_helpers::event_dispatch::collect_individual_listeners;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_base::lua_api::script_helpers::event_dispatch::collect_widget_registry_listeners;
pub use sim_base::lua_api::script_helpers::event_dispatch::fire_named_event_state;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use std::collections::HashSet;
const ON_UPDATE_MODE_KEY: &str = "__onUpdateMode";

/// W21: the event-specific bucket comes last. INFERRED: enumerate the
/// all-event list first and preserve a second explicit registration.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn registered_frame_ids(state: &mut LuaState, event: &str) -> Vec<u64> {
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    collect_all_event_listeners(state, &mut result, &mut seen);
    collect_individual_listeners(state, event, &mut result, &mut seen);
    collect_widget_registry_listeners(state, event, &mut result, &mut seen);
    result
}

/// The pass before the walk: which frames with a handler qualify by mode and visibility.
/// Returns them in walk order.
pub fn settle_on_update_frames(lua: &mut LuaState) -> rilua::LuaResult<Vec<u64>> {
    let mode_key = lua.gc.intern_string_static(ON_UPDATE_MODE_KEY.as_bytes());
    let frame_ids: Vec<u64> = borrow_state(lua)?.on_update_frames.iter().collect();
    let mut qualified = FxHashSet::default();
    for frame_id in frame_ids {
        let frame = frame_ref(lua, frame_id)?;
        let mode = on_update_mode_of(lua, frame, mode_key)?;
        if qualifies_for_on_update(lua, frame_id, mode) {
            qualified.insert(frame_id);
        }
    }
    let mut sim = borrow_state_mut(lua)?;
    let sim = &mut *sim;
    let widgets = &sim.widgets;
    Ok(sim
        .on_update_frames
        .settle(&qualified, |id| widgets.get(id).and_then(|f| f.parent_id)))
}

/// Dispatch OnUpdate handlers of the settled frames via rilua. A frame that an earlier handler
/// hides still runs; one whose handler is gone does not (VERIFIED: clean-room answer 513).
///
/// This is the rilua equivalent of `on_update::fire`. It iterates the
/// `__on_update_scripts` registry table and calls each handler with
/// `(frame, elapsed)` arguments.
///
/// Callers should pause GC before calling this and step GC after.
pub fn dispatch_on_update(
    lua: &mut LuaState,
    frame_ids: &[u64],
    elapsed: f64,
) -> rilua::LuaResult<()> {
    let elapsed_val = Val::Num(elapsed);
    let mode_key = lua.gc.intern_string_static(ON_UPDATE_MODE_KEY.as_bytes());
    let mut lookup = ScriptHandlerLookup::new(lua, "OnUpdate");
    for &frame_id in frame_ids {
        let state = &mut *lua;
        let frame_val = frame_ref(state, frame_id)?;
        let handlers = lookup.handlers(state, frame_id);
        if handlers.is_empty() {
            super::report_failed_handler_if_marked(state, frame_id, "OnUpdate");
            continue;
        };
        if on_update_mode_of(lua, frame_val, mode_key)?.is_one_shot() {
            disable_on_update_mode(&mut *lua, frame_id)?;
        }
        call_update_bindings(lua, frame_id, frame_val, elapsed_val, &handlers)?;
    }
    Ok(())
}

fn qualifies_for_on_update(state: &mut LuaState, frame_id: u64, mode: OnUpdateMode) -> bool {
    if mode == OnUpdateMode::Disabled {
        return false;
    }
    if !mode.requires_visibility() {
        return true;
    }
    borrow_state(state)
        .map(|sim| sim.widgets.is_ancestor_visible(frame_id))
        .unwrap_or(false)
}

fn on_update_mode_of(
    state: &LuaState,
    frame: Val,
    mode_key: GcRef<LuaString>,
) -> rilua::LuaResult<OnUpdateMode> {
    let stored = match frame {
        Val::Table(table) => state
            .gc
            .tables
            .get(table)
            .map_or(Val::Nil, |t| t.get_str(mode_key, &state.gc.string_arena)),
        _ => Val::Nil,
    };
    OnUpdateMode::from_stored_value(stored)
}

fn disable_on_update_mode(state: &mut LuaState, frame_id: u64) -> rilua::LuaResult<()> {
    let frame = frame_ref(state, frame_id)?;
    crate::lua_api::methods::table_set_static(
        state,
        frame,
        ON_UPDATE_MODE_KEY,
        OnUpdateMode::Disabled.value(),
    );
    Ok(())
}
