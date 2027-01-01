use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::table_get_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_edit_mode::AbsentCaches;
use sim_edit_mode::CacheLoad;
use sim_edit_mode::CacheText;
use sim_edit_mode::EditModeProfile;
use sim_edit_mode::EditModeValue;
use sim_edit_mode::ImportProblems;
use sim_edit_mode::LayoutContext;
use sim_edit_mode::LayoutSnapshot;
use sim_edit_mode::default_account_settings;

/// Edit Mode differences of the client selected for this build.
pub const PROFILE: EditModeProfile = {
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

pub fn layout_context(state: &mut LuaState) -> LuaResult<LayoutContext> {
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
pub fn game_rule_14_active(state: &mut LuaState) -> bool {
    let key = super::c_game_rules::key_from_id(state, 14);
    borrow_state(state).is_ok_and(|sim| {
        sim.game_rules
            .numeric_rule_is_active_by_id(14, key.as_ref())
    })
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

pub fn build_default_account_settings(state: &mut LuaState) -> Vec<EditModeValue> {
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
