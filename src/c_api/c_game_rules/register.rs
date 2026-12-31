//! C_GameRules namespace publication in globals bootstrap order.

use super::{
    is_account_key_bindings_enabled, is_hardcore_active, is_self_found_allowed, queries::*,
};
use crate::c_api::{game_mode, game_mode_display};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::create_table;
use crate::lua_bridge::{table_set_rust_fn, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

fn install_on_c_game_rules(state: &mut LuaState) -> LuaResult<()> {
    let table = ensure_c_game_rules_table(state);
    register_common(state, table)?;
    register_profile_queries(state, table)?;
    // Wrath ships no generated GameRules documentation for these members.
    if ACTIVE != ClientProfile::Wrath {
        register_documented_queries(state, table)?;
    }
    Ok(())
}

fn register_common(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    let entries: &[(&'static str, rilua::RustFn)] = &[
        ("IsGameRuleActive", is_game_rule_active),
        ("GetGameRuleAsFloat", get_game_rule_as_float),
        ("GetGameRuleAsInt", get_game_rule_as_int),
        ("GetGameRuleAsString", get_game_rule_as_string),
        ("IsPlunderstorm", is_plunderstorm),
        ("GetActiveGameMode", get_active_game_mode),
        ("GetGameModeGlueScreenName", get_game_mode_glue_screen_name),
        ("GetNumDisplayedGameModes", get_num_displayed_game_modes),
        (
            "GetDisplayedGameModeRecordIDAtIndex",
            get_displayed_game_mode_record_id_at_index,
        ),
        ("DoesGameModeHavePromo", does_game_mode_have_promo),
        ("IsGameModeEnabled", is_game_mode_enabled),
    ];
    for &(name, function) in entries {
        table_set_rust_fn(state, table, name, function)?;
    }
    Ok(())
}

fn register_profile_queries(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    if game_mode_display::modern_profile() || game_mode_display::classic_profile() {
        table_set_rust_fn(
            state,
            table,
            "GetCurrentGameModeDisplayInfo",
            game_mode_display::current_display,
        )?;
    }
    // The rule IDs of the classic clients are INFERRED from Forever.
    if ACTIVE == ClientProfile::WowForever || ACTIVE.has_classic_glue() {
        table_set_rust_fn_static(state, table, "IsHardcoreActive", is_hardcore_active)?;
        table_set_rust_fn_static(state, table, "IsSelfFoundAllowed", is_self_found_allowed)?;
    }
    if ACTIVE.uses_retail_model() {
        table_set_rust_fn_static(
            state,
            table,
            "IsAccountKeyBindingsEnabled",
            is_account_key_bindings_enabled,
        )?;
    }
    Ok(())
}

fn register_documented_queries(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    let entries: &[(&'static str, rilua::RustFn)] = &[
        ("IsStandard", game_mode::is_standard),
        (
            "IsPersonalResourceDisplayEnabled",
            crate::c_api::game_rules_personal_resource::is_enabled,
        ),
        (
            "GetGameRuleAsFrameStrata",
            crate::c_api::game_rules_strata::query,
        ),
        (
            "IsMultiActionBarVisibilityForced",
            crate::c_api::game_rules_visibility::is_forced,
        ),
        (
            "GetGameModeDisplayInfoByRecordID",
            get_game_mode_display_info_by_record_id,
        ),
        ("IsWoWHack", is_wowhack),
        ("GetCurrentEventRealmQueues", get_current_event_realm_queues),
    ];
    for &(name, function) in entries {
        table_set_rust_fn(state, table, name, function)?;
    }
    Ok(())
}

/// Resolve `_G.C_GameRules` to a `GcRef<Table>`, creating the namespace
/// table if it doesn't exist yet. Mirrors the pattern used by
/// `ensure_c_*_table` in the other `C_*` modules.
fn ensure_c_game_rules_table(state: &mut LuaState) -> GcRef<Table> {
    let key = state.gc.intern_string_static(b"C_GameRules");
    let global = state.global;
    let existing = state
        .gc
        .tables
        .get(global)
        .map(|t| t.get_str(key, &state.gc.string_arena));
    if let Some(Val::Table(r)) = existing {
        return r;
    }
    let new_val = create_table(state);
    let Val::Table(new_ref) = new_val else {
        unreachable!("create_table must return a table");
    };
    if let Some(global_table) = state.gc.tables.get_mut(global) {
        let _ = global_table.raw_set(Val::Str(key), new_val, &state.gc.string_arena);
    }
    state.gc.barrier_back(global);
    new_ref
}

/// INFERRED (R88ak Mists 5.5.4.70631 applied to 5.5.4.70268, Era and Anniversary):
/// publish the current-mode getter for the selected Classic GlueGameLogo consumer.
fn register_current_game_mode_record_id(state: &mut LuaState) -> LuaResult<()> {
    if game_mode_display::classic_profile() {
        let namespace = ensure_c_game_rules_table(state);
        game_mode_display::register_classic_current_record_id(state, namespace)?;
    } else if game_mode_display::modern_profile() {
        let namespace = ensure_c_game_rules_table(state);
        game_mode_display::register_modern_current_record_id(state, namespace)?;
        #[cfg(feature = "retail-12-1-5")]
        game_mode_display::mode_selection::register(state)?;
    }
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    install_on_c_game_rules(lua.state_mut())?;
    register_current_game_mode_record_id(lua.state_mut())?;
    crate::c_api::experience_preset::register(lua.state_mut())?;
    crate::c_api::ptr_i4_game_rules::register(lua.state_mut())
}
