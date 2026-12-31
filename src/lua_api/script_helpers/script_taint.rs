//! Taint source of each script entry: the source current at its installation.
//!
//! VERIFIED (requests 78 and 80): XML loading and `SetScript` store the current
//! source beside the function; dispatch runs the handler under it. No stored
//! value means the native NULL source: secure code installed the script.

use rilua::Val;
use rilua::vm::callinfo::TaintName;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::string::LuaString;

use super::{
    ScriptBinding, registry_table, registry_table_or_create, script_frame_table,
    script_handler_key_ref, table_get_str_ref, table_set_str_ref,
};

impl ScriptBinding {
    pub(super) fn taint_registry_key(self) -> &'static str {
        match self {
            Self::Precall => "__script_taints_pre",
            Self::Normal => "__script_taints",
            Self::Postcall => "__script_taints_post",
        }
    }
}

pub(crate) fn get_script_taint(
    state: &mut LuaState,
    widget_id: u64,
    handler_name: &str,
    binding: ScriptBinding,
) -> Option<TaintName> {
    let handler_key = script_handler_key_ref(state, handler_name);
    get_script_taint_ref(state, widget_id, handler_key, binding)
}

pub(super) fn get_script_taint_ref(
    state: &mut LuaState,
    widget_id: u64,
    handler_key: GcRef<LuaString>,
    binding: ScriptBinding,
) -> Option<TaintName> {
    let taints = registry_table(state, binding.taint_registry_key())?;
    let handlers = script_frame_table(state, taints, widget_id, false)?;
    let Val::Str(taint) = table_get_str_ref(state, handlers, handler_key) else {
        return None;
    };
    let taint = state.gc.string_arena.get(taint)?;
    Some(String::from_utf8_lossy(taint.data()).into())
}

pub(super) fn store_script_taint(
    state: &mut LuaState,
    widget_id: u64,
    handler_name: &str,
    binding: ScriptBinding,
    taint: Option<&str>,
) {
    let key = binding.taint_registry_key();
    let taints = match taint {
        Some(_) => Some(registry_table_or_create(state, key)),
        None => registry_table(state, key),
    };
    let Some(taints) = taints else {
        return;
    };
    let Some(handlers) = script_frame_table(state, taints, widget_id, taint.is_some()) else {
        return;
    };
    let handler_key = script_handler_key_ref(state, handler_name);
    let value = taint.map_or(Val::Nil, |taint| {
        Val::Str(state.gc.intern_string(taint.as_bytes()))
    });
    table_set_str_ref(state, handlers, handler_key, value);
}
