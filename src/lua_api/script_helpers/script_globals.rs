//! Wrath: the globals `this`, `event`, `arg1`, `arg2`, ... of the running script.
//! Contract and evidence: `docs/specs/wrath-script-globals.md`.

use rilua::Val;
use rilua::vm::callinfo::TaintName;
use rilua::vm::state::LuaState;

use super::{table_get_str_ref, table_set_str_ref};

/// The highest stock reader is `arg13`. Values beyond the last name are not set.
const ARG_NAMES: [&str; 32] = [
    "arg1", "arg2", "arg3", "arg4", "arg5", "arg6", "arg7", "arg8", "arg9", "arg10", "arg11",
    "arg12", "arg13", "arg14", "arg15", "arg16", "arg17", "arg18", "arg19", "arg20", "arg21",
    "arg22", "arg23", "arg24", "arg25", "arg26", "arg27", "arg28", "arg29", "arg30", "arg31",
    "arg32",
];

/// Run a script with `args`, from the frame on, in the globals. Then put back the
/// earlier values, also when the script failed. The Lua stack holds them for the GC.
pub(super) fn with_script_globals<R>(
    state: &mut LuaState,
    is_event: bool,
    args: &[Val],
    run: impl FnOnce(&mut LuaState) -> R,
) -> R {
    let base = state.top;
    let taints = install(state, is_event, args);
    let result = run(state);
    for (index, (name, taint)) in global_names(is_event).zip(taints).enumerate() {
        let value = state.stack_get(base + index);
        replace_global(state, name, value, taint.as_deref());
    }
    state.top = base;
    result
}

fn global_names(is_event: bool) -> impl Iterator<Item = &'static str> {
    ["this"]
        .into_iter()
        .chain(is_event.then_some("event"))
        .chain(ARG_NAMES)
}

/// Set the globals and push the earlier values. Gives the earlier slot taints.
fn install(state: &mut LuaState, is_event: bool, args: &[Val]) -> Vec<Option<TaintName>> {
    state.ensure_stack(state.top + args.len());
    let mut taints = Vec::with_capacity(args.len());
    for (name, value) in global_names(is_event).zip(args) {
        let (old, taint) = replace_global(state, name, *value, None);
        let top = state.top;
        state.stack_set(top, old);
        state.top = top + 1;
        taints.push(taint);
    }
    taints
}

/// Raw write, so the source of the running code does not tag the slot.
fn replace_global(
    state: &mut LuaState,
    name: &'static str,
    value: Val,
    taint: Option<&str>,
) -> (Val, Option<TaintName>) {
    let key = state.gc.intern_string_static(name.as_bytes());
    let globals = state.global;
    let old = table_get_str_ref(state, globals, key);
    table_set_str_ref(state, globals, key, value);
    (old, replace_slot_taint(state, name, taint))
}

fn replace_slot_taint(state: &mut LuaState, name: &str, taint: Option<&str>) -> Option<TaintName> {
    let globals = state.global;
    let table = state.gc.tables.get_mut(globals)?;
    if taint.is_none() && !table.has_slot_taint() {
        return None;
    }
    let old = table.get_slot_taint_str(name.as_bytes()).cloned();
    match taint {
        Some(source) => table.set_slot_taint_str(name.as_bytes(), source),
        None => table.clear_slot_taint_str(name.as_bytes()),
    }
    old
}
