//! C_EditMode Lua adapter and host cache loading (Retail, PTR, Forever,
//! Mists, Era and Anniversary; Wrath publishes no Edit Mode surface).
//!
//! Native shape: clean-room answers for lanes retire-workarounds-100
//! and -100b (handoff dirs). Cache loading is host-side only; there is
//! no native `__LoadCache` Lua API.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get_static, val_to_string,
};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_edit_mode::{
    AbsentCaches, CacheLoad, CacheText, EditModeKey, EditModeProfile, EditModeValue,
    ImportProblems, LayoutContext, LayoutSnapshot, default_account_settings,
};

mod additions;
mod share_codec;

/// Edit Mode differences of the client selected for this build.
pub(crate) const PROFILE: EditModeProfile = {
    use crate::client_profile::{ACTIVE, ClientProfile};
    match ACTIVE {
        ClientProfile::Retail => EditModeProfile::Retail,
        ClientProfile::Ptr => EditModeProfile::Ptr,
        ClientProfile::WowForever => EditModeProfile::WowForever,
        ClientProfile::Wrath
        | ClientProfile::Mists
        | ClientProfile::Era
        | ClientProfile::Anniversary => EditModeProfile::Classic,
    }
};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = super::ensure_namespace(state, "C_EditMode")?;
    register_cache_methods(state, namespace)?;
    Ok(())
}

fn register_cache_methods(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetAccountSettings", get_account_settings)?;
    table_set_rust_fn_static(state, namespace, "GetLayouts", get_layouts)?;
    table_set_rust_fn_static(state, namespace, "SaveLayouts", save_layouts)?;
    additions::register(state, namespace)?;
    share_codec::register(state, namespace)?;
    table_set_rust_fn_static(state, namespace, "SetActiveLayout", set_active_layout)?;
    table_set_rust_fn_static(state, namespace, "SetAccountSetting", set_account_setting)?;
    // VERIFIED (Q8): exists on Retail, PTR, Forever, Mists. No-op model;
    // native side-effects beyond callability are UNKNOWN.
    table_set_rust_fn_static(state, namespace, "OnEditModeExit", on_edit_mode_exit)?;
    // Retail EditModeManagerDocumentation.lua:60; Forever:69.
    table_set_rust_fn_static(state, namespace, "IsValidLayoutName", is_valid_layout_name)
}

fn is_valid_layout_name(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let Val::Str(_) = value else {
        return Err(rilua::runtime_error("IsValidLayoutName requires a string"));
    };
    let name = val_to_string(state, value)
        .ok_or_else(|| rilua::runtime_error("IsValidLayoutName requires UTF-8"))?;
    // INFERRED: names are plain, non-empty single-line labels, not text markup.
    let valid =
        !name.trim().is_empty() && !name.chars().any(char::is_control) && !name.contains('|');
    state.push(Val::Bool(valid));
    Ok(1)
}

/// VERIFIED (items 56e, 65): the native client saves here and at shutdown.
fn on_edit_mode_exit(state: &mut LuaState) -> LuaResult<u32> {
    let rule_14 = game_rule_14_active(state);
    borrow_state_mut(state)?.save_edit_mode_changes(rule_14);
    Ok(0)
}

fn get_account_settings(state: &mut LuaState) -> LuaResult<u32> {
    let defaults = build_default_account_settings(state);
    let settings = {
        let mut sim = borrow_state_mut(state)?;
        sim.edit_mode_cache.account_settings(defaults)
    };
    let value = value_to_lua(state, &EditModeValue::array(settings))?;
    state.push(value);
    Ok(1)
}

fn get_layouts(state: &mut LuaState) -> LuaResult<u32> {
    let value = build_layout_info(state)?;
    state.push(value);
    Ok(1)
}

fn build_layout_info(state: &mut LuaState) -> LuaResult<Val> {
    let context = layout_context(state)?;
    let result = borrow_state(state)?
        .edit_mode_cache
        .published_layouts(context);
    value_to_lua(state, &result)
}

fn layout_context(state: &mut LuaState) -> LuaResult<LayoutContext> {
    let rule_14 = game_rule_14_active(state);
    let sim = borrow_state(state)?;
    Ok(LayoutContext {
        spec_index: sim.player.active_spec_index,
        gamepad: sim.input_interface_style == sim_input::InputInterfaceStyle::Gamepad,
        rule_14,
    })
}

/// CharacterlessLogin. It hides Character layouts and stops every save. Only a nonzero
/// value is active: VERIFIED on Retail, PTR, Mists and Forever (item 70), INFERRED on Era,
/// Anniversary and Wrath.
pub(crate) fn game_rule_14_active(state: &mut LuaState) -> bool {
    let key = super::c_game_rules::key_from_id(state, 14);
    borrow_state(state).is_ok_and(|sim| {
        sim.game_rules
            .numeric_rule_is_active_by_id(14, key.as_ref())
    })
}

fn save_layouts(state: &mut LuaState) -> LuaResult<u32> {
    let input = stack_val(state, 1);
    if !matches!(input, Val::Table(_)) {
        // VERIFIED (Q10): wrong argument type raises.
        return Err(rilua::runtime_error(
            "SaveLayouts requires an EditModeLayouts table",
        ));
    }
    let input = copy_lua_value(state, input)?;
    borrow_state_mut(state)?.edit_mode_cache.save_layouts(input);
    Ok(0)
}

fn set_active_layout(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (item 56d): only a uint32 passes. 0 and an index above the last
    // layout change nothing but still publish.
    let index = match stack_val(state, 1) {
        Val::Num(index) if (0.0..=f64::from(u32::MAX)).contains(&index) => index,
        _ => {
            return Err(rilua::runtime_error(
                "SetActiveLayout requires a layout index",
            ));
        }
    };
    let context = layout_context(state)?;
    borrow_state_mut(state)?
        .edit_mode_cache
        .set_active_layout(index, context);
    if publish_gate_open(state, context.rule_14)? {
        publish_layouts(state)?;
    }
    Ok(0)
}

/// VERIFIED (item 56a): SetActiveLayout publishes only with both caches loaded
/// and the player in the world; Retail also with game rule 14. The host loads
/// the caches before world entry, so they need no separate state.
fn publish_gate_open(state: &LuaState, rule_14: bool) -> LuaResult<bool> {
    let retail_rule = rule_14 && PROFILE == EditModeProfile::Retail;
    Ok(retail_rule || borrow_state(state)?.in_world)
}

/// Publish an added or deleted layout. VERIFIED (item 62a, Forever): an import
/// before the client is ready waits for the next event. INFERRED: the other
/// clients and deletions use the same gate.
fn publish_layout_change(state: &mut LuaState, rule_14: bool) -> LuaResult<()> {
    if publish_gate_open(state, rule_14)? {
        publish_layouts(state)?;
    }
    Ok(())
}

/// VERIFIED (item 56a): handlers run before the calling function returns.
fn publish_layouts(state: &mut LuaState) -> LuaResult<()> {
    let args = take_layout_event_args(state)?;
    dispatch_event_now(state, "EDIT_MODE_LAYOUTS_UPDATED", &args)
}

/// The full layout info and the reconcile flag, which this event clears
/// (VERIFIED item 62a).
pub(crate) fn take_layout_event_args(state: &mut LuaState) -> LuaResult<[Val; 2]> {
    let layout_info = build_layout_info(state)?;
    let reconcile = borrow_state_mut(state)?.edit_mode_cache.take_reconcile();
    Ok([layout_info, Val::Bool(reconcile)])
}

fn set_account_setting(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (Q10): wrong type raises.
    let (Val::Num(setting), Val::Num(value)) = (stack_val(state, 1), stack_val(state, 2)) else {
        return Err(rilua::runtime_error(
            "SetAccountSetting requires a setting id and a numeric value",
        ));
    };
    let defaults = build_default_account_settings(state);
    borrow_state_mut(state)?
        .edit_mode_cache
        .set_account_setting(setting, value, defaults);
    Ok(0)
}

/// Host-side cache entry point (VERIFIED Q1: no native Lua `__LoadCache`).
/// Returns why a file was not fully read.
pub fn load_caches(
    state: &mut LuaState,
    account_cache: CacheText<'_>,
    character_cache: CacheText<'_>,
) -> ImportProblems {
    let preset_count = preset_count_for(state);
    let default_settings = build_default_account_settings(state);
    let Ok(mut sim) = borrow_state_mut(state) else {
        return ImportProblems::default();
    };
    let input = CacheLoad {
        account: account_cache,
        character: character_cache,
        preset_count,
        default_settings,
    };
    sim.edit_mode_cache.load(input)
}

/// Apply a captured server state after the cache files. It selects the layout for the present
/// specialization, or for the first one without a specialization.
pub(crate) fn apply_snapshot(
    state: &mut LuaState,
    snapshot: &LayoutSnapshot,
    absent: AbsentCaches,
) -> LuaResult<bool> {
    let default_settings = build_default_account_settings(state);
    let mut context = layout_context(state)?;
    context.spec_index = context.spec_index.max(1);
    let mut sim = borrow_state_mut(state)?;
    Ok(sim
        .edit_mode_cache
        .apply_snapshot(snapshot, absent, default_settings, context))
}

fn build_default_account_settings(state: &mut LuaState) -> Vec<EditModeValue> {
    let ids = enum_numeric_values(state, "EditModeAccountSetting");
    default_account_settings(&ids)
}

fn enum_numeric_values(state: &mut LuaState, name: &'static str) -> Vec<f64> {
    let enum_namespace = crate::c_api::global_val(state, "Enum");
    let enum_table = table_get_static(state, enum_namespace, name);
    let Val::Table(table_ref) = enum_table else {
        return Vec::new();
    };
    let Some(table) = state.gc.tables.get(table_ref) else {
        return Vec::new();
    };
    let mut values: Vec<f64> = table
        .hash_entries()
        .into_iter()
        .filter_map(|(_, value)| match value {
            Val::Num(number) => Some(number),
            _ => None,
        })
        .collect();
    values.sort_by(f64::total_cmp);
    values
}

fn enum_field_number(
    state: &mut LuaState,
    enum_name: &'static str,
    field_name: &'static str,
) -> Option<f64> {
    let enum_namespace = crate::c_api::global_val(state, "Enum");
    let enum_table = table_get_static(state, enum_namespace, enum_name);
    table_get_static(state, enum_table, field_name).as_number()
}

fn preset_count_for(state: &mut LuaState) -> f64 {
    if let Some(count) = enum_field_number(state, "EditModePresetLayoutsMeta", "NumValues") {
        return count;
    }
    PROFILE.preset_count()
}

pub(crate) fn copy_lua_value(state: &mut LuaState, value: Val) -> LuaResult<EditModeValue> {
    match value {
        Val::Nil => Ok(EditModeValue::Nil),
        Val::Bool(value) => Ok(EditModeValue::Boolean(value)),
        Val::Num(value) => Ok(EditModeValue::Number(value)),
        Val::Str(_) => Ok(EditModeValue::String(
            val_to_string(state, value).unwrap_or_default(),
        )),
        Val::Table(table_ref) => copy_lua_table(state, table_ref),
        _ => Err(rilua::runtime_error(
            "C_EditMode layout values must be tables, strings, numbers, booleans, or nil",
        )),
    }
}

fn copy_lua_table(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<EditModeValue> {
    use rilua::table_security::{TableAccess, check_table_access};
    check_table_access(state, table_ref, None, TableAccess::Index)?;
    let table = state
        .gc
        .tables
        .get(table_ref)
        .ok_or_else(|| rilua::runtime_error("table has been collected"))?;
    let array = table.array_slice().to_vec();
    let hash = table.hash_entries();
    let mut entries = Vec::new();
    for (index, value) in array.into_iter().enumerate() {
        if value != Val::Nil {
            entries.push((
                EditModeKey::Number((index + 1) as f64),
                copy_lua_value(state, value)?,
            ));
        }
    }
    for (key, value) in hash {
        let key = copy_lua_key(state, key)?;
        entries.push((key, copy_lua_value(state, value)?));
    }
    Ok(EditModeValue::Table(entries))
}

fn copy_lua_key(state: &LuaState, key: Val) -> LuaResult<EditModeKey> {
    match key {
        Val::Num(value) => Ok(EditModeKey::Number(value)),
        Val::Str(_) => val_to_string(state, key)
            .map(EditModeKey::String)
            .ok_or_else(|| rilua::runtime_error("C_EditMode layout key is not a string")),
        _ => Err(rilua::runtime_error(
            "C_EditMode layout keys must be strings or numbers",
        )),
    }
}

fn value_to_lua(state: &mut LuaState, value: &EditModeValue) -> LuaResult<Val> {
    match value {
        EditModeValue::Nil => Ok(Val::Nil),
        EditModeValue::Boolean(value) => Ok(Val::Bool(*value)),
        EditModeValue::Number(value) => Ok(Val::Num(*value)),
        EditModeValue::String(value) => Ok(create_string(state, value)),
        EditModeValue::Table(entries) => table_to_lua(state, entries),
    }
}

fn table_to_lua(state: &mut LuaState, entries: &[(EditModeKey, EditModeValue)]) -> LuaResult<Val> {
    let table = create_table(state);
    state.push(table);
    let Val::Table(table_ref) = table else {
        unreachable!()
    };
    let handle = rilua::Table::from_gc_ref(table_ref);
    for (key, value) in entries {
        let key = key_to_lua(state, key)?;
        let value = value_to_lua(state, value)?;
        handle.raw_set(state, key, value)?;
    }
    Ok(state.pop())
}

fn key_to_lua(state: &mut LuaState, key: &EditModeKey) -> LuaResult<Val> {
    match key {
        EditModeKey::Number(value) => Ok(Val::Num(*value)),
        EditModeKey::String(value) => Ok(create_string(state, value)),
    }
}
