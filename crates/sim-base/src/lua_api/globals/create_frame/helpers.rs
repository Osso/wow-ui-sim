//! Low-level helpers shared by the dropdown, template, and top-level modules.

use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::call_function_state;
use crate::lua_api::methods::call_function_state_multi;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::frame_ref;
use crate::lua_api::methods::registry_get;
use crate::lua_api::methods::registry_table_or_create;
use crate::lua_api::methods::table_set;
use crate::lua_api::script_helpers::{
    current_rust_args, new_rust_script_closure, rust_closure_upvalues,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// ---------------------------------------------------------------------------
// Mixin helpers
// ---------------------------------------------------------------------------

pub fn apply_frame_mixins(
    state: &mut LuaState,
    frame_id: u64,
    mixins: Option<&str>,
) -> LuaResult<()> {
    let Some(mixins) = mixins else {
        return Ok(());
    };

    for mixin_name in mixins
        .split(',')
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        apply_frame_mixin(state, frame_id, mixin_name, None)?;
    }
    Ok(())
}

fn apply_frame_mixin(
    state: &mut LuaState,
    frame_id: u64,
    mixin_name: &str,
    source: Option<&str>,
) -> LuaResult<()> {
    apply_frame_mixin_with_partitions(state, frame_id, mixin_name, source, None, None, false)
}

pub fn apply_frame_mixin_with_partitions(
    state: &mut LuaState,
    frame_id: u64,
    mixin_name: &str,
    source: Option<&str>,
    target_partition: Option<&str>,
    inbound_partition: Option<&str>,
    secure_delegates: bool,
) -> LuaResult<()> {
    let mixin_val = match source {
        Some("secure") => resolve_secure_or_scoped_global_path(state, mixin_name),
        Some("local") => resolve_local_template_path(state, mixin_name),
        _ => resolve_default_mixin_path(state, mixin_name),
    };
    if !matches!(mixin_val, Val::Table(_)) {
        warn_bad_mixin(state, frame_id, mixin_name);
        return Ok(());
    }
    if source == Some("secure")
        || target_partition.is_some()
        || inbound_partition.is_some()
        || secure_delegates
    {
        apply_xml_mixin_helper(
            state,
            frame_id,
            mixin_val,
            target_partition,
            inbound_partition,
            secure_delegates,
        );
        return Ok(());
    }

    copy_table_into_frame(state, frame_id, mixin_val);
    if mixin_name == "EditModeSystemMixin" {
        seed_edit_mode_base_method_aliases(state, frame_id)?;
    }
    Ok(())
}

fn seed_edit_mode_base_method_aliases(state: &mut LuaState, frame_id: u64) -> LuaResult<()> {
    let frame = frame_ref(state, frame_id)?;
    for (method_name, alias_name) in [
        ("SetScale", "SetScaleBase"),
        ("SetPoint", "SetPointBase"),
        ("ClearAllPoints", "ClearAllPointsBase"),
        ("SetShown", "SetShownBase"),
        ("Show", "ShowBase"),
        ("Hide", "HideBase"),
        ("IsShown", "IsShownBase"),
    ] {
        let method_key = create_string(state, method_name);
        let method = state.gettable(frame, method_key)?;
        if !matches!(method, Val::Function(_)) {
            return Err(rilua::runtime_error(format!(
                "EditModeSystemMixin requires callable frame method {method_name}"
            )));
        }
        table_set(state, frame, alias_name, method);
    }
    Ok(())
}

/// The warning about a mixin name that gives no table. The object keeps its other mixins
/// (clean-room answer 698).
pub fn warn_bad_mixin(state: &mut LuaState, object_id: u64, mixin_name: &str) {
    use crate::lua_api::frame::methods::core_state::identity::{object_type_name, public_name};
    let label = borrow_state(state).ok().and_then(|sim| {
        let object = sim.widgets.get(object_id)?;
        Some(
            public_name(object)
                .unwrap_or_else(|| object_type_name(object))
                .to_owned(),
        )
    });
    let label = label.unwrap_or_default();
    let message = format!("{label}: Has bad mixin: {mixin_name}");
    crate::lua_api::warnings::queue_operation_warning_state(state, message);
}

fn apply_xml_mixin_helper(
    state: &mut LuaState,
    frame_id: u64,
    mixin_val: Val,
    target_partition: Option<&str>,
    inbound_partition: Option<&str>,
    secure_delegates: bool,
) {
    let helper = resolve_global_path(state, "__wow_apply_xml_mixin");
    let Ok(frame) = frame_ref(state, frame_id) else {
        return;
    };
    let args = [
        frame,
        mixin_val,
        optional_string_val(state, target_partition),
        optional_string_val(state, inbound_partition),
        Val::Bool(secure_delegates),
    ];
    let _ = call_function_state(state, helper, &args);
}

fn optional_string_val(state: &mut LuaState, value: Option<&str>) -> Val {
    value
        .map(|value| create_string(state, value))
        .unwrap_or(Val::Nil)
}

fn resolve_default_mixin_path(state: &mut LuaState, path: &str) -> Val {
    let addon_local = resolve_local_template_path(state, path);
    if addon_local != Val::Nil {
        return addon_local;
    }

    let scoped_or_global = resolve_scoped_or_global_path(state, path);
    if scoped_or_global != Val::Nil {
        return scoped_or_global;
    }

    let secureenv = registry_get(state, "__secureenv");
    resolve_table_path(state, secureenv, path)
}

/// The global that a generated XML chunk names in a `mixin` or a `KeyValue`: raw reads, as in the
/// client (answer 384). The XML of a secure addon looks into the secure environment first.
pub fn resolve_xml_global(state: &mut LuaState, path: &str) -> Val {
    let secure_addon =
        borrow_state(state).is_ok_and(|sim| sim.loading_addon_secure_env == Some(true));
    if secure_addon {
        let secureenv = registry_get(state, "__secureenv");
        let value = resolve_table_path(state, secureenv, path);
        if value != Val::Nil {
            return value;
        }
    }
    resolve_scoped_or_global_path(state, path)
}

pub(super) fn resolve_scoped_or_global_path(state: &mut LuaState, path: &str) -> Val {
    let scoped_env = {
        borrow_state(state)
            .ok()
            .and_then(|sim| sim.loading_scoped_script_env)
    };
    if let Some(scoped_env) = scoped_env {
        let current = resolve_table_path(state, scoped_env, path);
        if current != Val::Nil {
            return current;
        }
    }
    resolve_global_path(state, path)
}

pub(super) fn resolve_global_path(state: &mut LuaState, path: &str) -> Val {
    let current = resolve_table_path(state, Val::Table(state.global), path);
    if current != Val::Nil {
        return current;
    }
    let secureenv = registry_get(state, "__secureenv");
    resolve_table_path(state, secureenv, path)
}

pub(super) fn resolve_local_template_path(state: &mut LuaState, path: &str) -> Val {
    let globals = Val::Table(state.global);
    let local_source =
        crate::lua_api::methods::table_get_static(state, globals, "__wow_loading_addon_table");
    resolve_table_path(state, local_source, path)
}

fn resolve_secure_or_scoped_global_path(state: &mut LuaState, path: &str) -> Val {
    let secureenv = registry_get(state, "__secureenv");
    let secure_value = resolve_table_path(state, secureenv, path);
    if secure_value != Val::Nil {
        return secure_value;
    }
    resolve_scoped_or_global_path(state, path)
}

/// An empty name has no value: the lookup must not give the root itself.
fn resolve_table_path(state: &mut LuaState, root: Val, path: &str) -> Val {
    let mut current = root;
    for segment in path.split('.').map(str::trim) {
        let Val::Table(table_ref) = current else {
            return Val::Nil;
        };
        let key = state.gc.intern_string(segment.as_bytes());
        current = state
            .gc
            .tables
            .get(table_ref)
            .map(|table| table.get_str(key, &state.gc.string_arena))
            .unwrap_or(Val::Nil);
    }
    current
}

/// As in the client, only the own entries of the mixin: no metamethod runs (answer 384).
fn copy_table_into_frame(state: &mut LuaState, frame_id: u64, source: Val) {
    let Val::Table(source_ref) = source else {
        return;
    };
    let frame = frame_ref(state, frame_id).ok();
    let Some(Val::Table(frame_ref_val)) = frame else {
        return;
    };

    if let Some(methods_ref) = secure_mixin_methods_table(state, source_ref) {
        copy_secure_mixin_entries_into_frame(state, frame_ref_val, methods_ref);
        return;
    }
    copy_table_entries_into_frame(state, frame_ref_val, source_ref);
}

fn secure_mixin_methods_table(
    state: &mut LuaState,
    source_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> Option<rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>> {
    let key = state.gc.intern_string_static(b"__secureMixinMethods");
    let secureenv = registry_get(state, "__secureenv");
    if let Some(methods) = mixin_methods_from_registry(state, secureenv, key, source_ref) {
        return Some(methods);
    }
    let global = Val::Table(state.global);
    mixin_methods_from_registry(state, global, key, source_ref)
}

fn mixin_methods_from_registry(
    state: &LuaState,
    registry: Val,
    key: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
    source_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> Option<rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>> {
    let Val::Table(registry_ref) = registry else {
        return None;
    };
    let registry_table = state.gc.tables.get(registry_ref)?;
    let methods_registry = registry_table.get_str(key, &state.gc.string_arena);
    let Val::Table(methods_registry_ref) = methods_registry else {
        return None;
    };
    let methods = state
        .gc
        .tables
        .get(methods_registry_ref)?
        .get(Val::Table(source_ref), &state.gc.string_arena);
    match methods {
        Val::Table(methods_ref) => Some(methods_ref),
        _ => None,
    }
}

fn copy_secure_mixin_entries_into_frame(
    state: &mut LuaState,
    frame_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    source_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) {
    let array_values = state
        .gc
        .tables
        .get(source_ref)
        .map(|table| table.array_slice().to_vec())
        .unwrap_or_default();
    let source = Val::Table(source_ref);
    let hash_entries: Vec<_> = collect_hash_entries(state, source_ref)
        .into_iter()
        .map(|(key, value)| (key, secure_mixin_applied_value(state, source, key, value)))
        .collect();
    write_frame_entries(state, frame_ref, source_ref, array_values, hash_entries);
}

fn secure_mixin_applied_value(state: &mut LuaState, source: Val, key: Val, value: Val) -> Val {
    if !matches!(value, Val::Function(_)) {
        return value;
    }
    secure_mixin_delegate(state, source, key, value)
}

fn secure_mixin_delegate(state: &mut LuaState, source: Val, key: Val, method: Val) -> Val {
    let Val::Table(cache_ref) = registry_table_or_create(state, "__wow_secure_mixin_delegates")
    else {
        return method;
    };
    let source_cache = table_value(state, cache_ref, source);
    let source_cache_ref = match source_cache {
        Val::Table(source_cache_ref) => source_cache_ref,
        _ => {
            let created = create_table(state);
            let Val::Table(created_ref) = created else {
                return method;
            };
            write_table_value(state, cache_ref, source, created);
            created_ref
        }
    };
    let cached = table_value(state, source_cache_ref, key);
    if matches!(cached, Val::Function(_)) {
        return cached;
    }
    let wrapped = new_rust_script_closure(
        state,
        invoke_secure_mixin_method,
        "SecureMixinMethod",
        vec![method],
    );
    write_table_value(state, source_cache_ref, key, wrapped);
    wrapped
}

fn table_value(
    state: &LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    key: Val,
) -> Val {
    state
        .gc
        .tables
        .get(table_ref)
        .map(|table| table.get(key, &state.gc.string_arena))
        .unwrap_or(Val::Nil)
}

fn write_table_value(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    key: Val,
    value: Val,
) {
    if let Some(table) = state.gc.tables.get_mut(table_ref) {
        let _ = table.raw_set(key, value, &state.gc.string_arena);
    }
    state.gc.barrier_back(table_ref);
}

fn invoke_secure_mixin_method(state: &mut LuaState) -> LuaResult<u32> {
    let upvalues = rust_closure_upvalues(state)?;
    let Some(Val::Function(method)) = upvalues.first().copied() else {
        return Ok(0);
    };
    let args: Vec<Val> = current_rust_args(state)
        .into_iter()
        .map(|arg| {
            if matches!(arg, Val::Function(_)) {
                new_rust_script_closure(
                    state,
                    invoke_wrapped_secure_argument,
                    "SecureMixinArgument",
                    vec![arg],
                )
            } else {
                arg
            }
        })
        .collect();
    let results = call_function_state_multi(state, Val::Function(method), &args)?;
    push_results(state, &results);
    Ok(results.len() as u32)
}

fn invoke_wrapped_secure_argument(state: &mut LuaState) -> LuaResult<u32> {
    let upvalues = rust_closure_upvalues(state)?;
    let Some(Val::Function(callback)) = upvalues.first().copied() else {
        return Ok(0);
    };
    let args = current_rust_args(state);
    let results = call_function_state_multi(state, Val::Function(callback), &args)?;
    push_results(state, &results);
    Ok(results.len() as u32)
}

fn push_results(state: &mut LuaState, results: &[Val]) {
    for value in results {
        state.push(*value);
    }
}

fn copy_table_entries_into_frame(
    state: &mut LuaState,
    frame_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    source_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) {
    let array_values = state
        .gc
        .tables
        .get(source_ref)
        .map(|table| table.array_slice().to_vec())
        .unwrap_or_default();
    let hash_entries = collect_hash_entries(state, source_ref);
    write_frame_entries(state, frame_ref, source_ref, array_values, hash_entries);
}

/// The store of an XML `mixin=`: as the client's Mixin, each field takes the
/// tag of the running source, and a tagged source field spreads its tag.
fn write_frame_entries(
    state: &mut LuaState,
    frame_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    source_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    array_values: Vec<Val>,
    hash_entries: Vec<(Val, Val)>,
) {
    let array_entries = array_values
        .into_iter()
        .enumerate()
        .map(|(index, value)| (Val::Num((index + 1) as f64), value));
    // This runs in the caller's frame, not in a Mixin call of its own: a tag
    // read from a field must end with the loop.
    let own_taint = state
        .call_stack
        .get(state.ci)
        .and_then(|call| call.taint.clone());
    for (key, value) in array_entries.chain(hash_entries) {
        rilua::api::taint_from_slot(state, source_ref, key);
        if let Some(table) = state.gc.tables.get_mut(frame_ref) {
            let _ = table.raw_set(key, value, &state.gc.string_arena);
        }
        rilua::api::taint_stored_slot(state, frame_ref, key);
    }
    crate::lua_api::taint::set_frame_taint(state, own_taint.as_deref());
    state.gc.barrier_back(frame_ref);
}

fn collect_hash_entries(
    state: &LuaState,
    source_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> Vec<(Val, Val)> {
    state
        .gc
        .tables
        .get(source_ref)
        .map(|table| table.hash_entries())
        .unwrap_or_default()
}
