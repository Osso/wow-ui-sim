use crate::loader::stack_taint::with_secure_stack;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::script_helpers::{
    ScriptBinding, get_script as get_rilua_script, get_script_taint, set_script_binding_with_taint,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The stock layout frames do not see a size change that the client makes. This tells the
/// nearest one, as its own `SetWidth` hooks do.
pub fn mark_nearest_layout_parent_dirty(state: &mut LuaState, id: u64) {
    if is_loading_addon(state) {
        return;
    }

    for ancestor_id in self_and_ancestors(state, id).into_iter().skip(1) {
        let Ok(frame) = frame_ref(state, ancestor_id) else {
            continue;
        };
        // The client does not call MarkDirty here: this bridge must not make
        // the caller of Show or SetWidth the source of the layout's OnUpdate.
        let marked = with_secure_stack(state, |state| {
            mark_layout_frame_dirty(state, ancestor_id, frame)
        });
        if let Ok(true) = marked {
            break;
        }
    }
}

/// Call the stock `MarkDirty` of a layout frame and put the OnUpdate scripts back. MarkDirty can
/// replace these scripts and collect garbage: the Lua stack keeps them until they are back.
fn mark_layout_frame_dirty(state: &mut LuaState, frame_id: u64, frame: Val) -> LuaResult<bool> {
    if !call_frame_method(state, frame, "IsLayoutFrame")?.is_truthy() {
        return Ok(false);
    }
    let previous_on_updates = on_update_snapshot(state, frame_id);
    let saved_top = state.top;
    for &(_, script, _) in &previous_on_updates {
        state.push(script);
    }
    let result = call_frame_method(state, frame, "MarkDirty");
    restore_custom_on_updates(state, previous_on_updates);
    state.top = saved_top;
    result.map(|_| true)
}

/// Nil when the frame does not have the method.
fn call_frame_method(state: &mut LuaState, frame: Val, name: &str) -> LuaResult<Val> {
    let key = Val::Str(state.gc.intern_string(name.as_bytes()));
    match state.gettable(frame, key)? {
        method @ Val::Function(_) => call_function_state(state, method, &[frame]),
        _ => Ok(Val::Nil),
    }
}

fn self_and_ancestors(state: &LuaState, id: u64) -> Vec<u64> {
    let Ok(sim) = borrow_state(state) else {
        return Vec::new();
    };
    std::iter::successors(Some(id), |id| {
        sim.widgets.get(*id).and_then(|frame| frame.parent_id)
    })
    .collect()
}

type OnUpdateEntry = (u64, Val, Option<rilua::vm::callinfo::TaintName>);

fn on_update_snapshot(state: &mut LuaState, id: u64) -> Vec<OnUpdateEntry> {
    self_and_ancestors(state, id)
        .into_iter()
        .filter_map(|frame_id| {
            let handler = get_rilua_script(state, frame_id, "OnUpdate")?;
            let taint = get_script_taint(state, frame_id, "OnUpdate", ScriptBinding::Normal);
            Some((frame_id, handler, taint))
        })
        .collect()
}

fn restore_custom_on_updates(state: &mut LuaState, previous_on_updates: Vec<OnUpdateEntry>) {
    for (frame_id, previous_on_update, taint) in previous_on_updates {
        let current_on_update = get_rilua_script(state, frame_id, "OnUpdate");
        if current_on_update != Some(previous_on_update) {
            set_script_binding_with_taint(
                state,
                frame_id,
                "OnUpdate",
                ScriptBinding::Normal,
                previous_on_update,
                taint.as_deref(),
            );
        }
    }
}

fn is_loading_addon(state: &mut LuaState) -> bool {
    borrow_state(state)
        .map(|sim| sim.loading_addon_index.is_some())
        .unwrap_or(false)
}
