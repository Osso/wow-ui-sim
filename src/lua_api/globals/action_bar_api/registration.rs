use super::*;
#[cfg(modern_retail_api)]
use crate::lua_api::globals::inventory_verbs::put_action_in_slot;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaApiMut;
use rilua::LuaResult;
#[cfg(feature = "client-wrath")]
use rilua::RustFn;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::table::Table;
use sim_combat::lua_api::globals::action_bar_api::registration::ActionBarMethod;
use sim_combat::lua_api::globals::action_bar_api::registration::ensure_namespace_table;
use sim_combat::lua_api::globals::action_bar_api::registration::install_action_bar_methods;
use sim_combat::lua_api::globals::action_bar_api::registration::register_basic_slot_methods;
use sim_combat::lua_api::globals::action_bar_api::registration::register_cooldown_slot_methods;
use sim_combat::lua_api::globals::action_bar_api::registration::register_general_methods;
use sim_combat::lua_api::globals::action_bar_api::registration::register_page_methods;
use sim_combat::lua_api::globals::action_bar_api::registration::register_pet_slot_methods;
use sim_combat::lua_api::globals::action_bar_api::registration::register_state_queries;
use sim_combat::lua_api::globals::action_bar_api::registration::register_stateful_methods;

const SLOT_MUTATION_METHODS: &[ActionBarMethod] = &[
    // The classic clients do not have this name (clean room 353 and the wowless lists).
    #[cfg(modern_retail_api)]
    ("PutActionInSlot", put_action_in_slot),
    ("ForceUpdateAction", force_update_action),
    ("GetProfessionQualityInfo", get_profession_quality_info),
];

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    let table_ref = ensure_namespace_table(state, C_ACTION_BAR);
    crate::c_api::c_action_bar::register_profile_methods(state)?;
    crate::c_api::action_button_hover::register(state)?;
    register_general_methods(state, table_ref)?;
    register_page_methods(state, table_ref)?;
    register_state_queries(state, table_ref)?;
    register_basic_slot_methods(state, table_ref)?;
    register_cooldown_slot_methods(state, table_ref)?;
    register_pet_slot_methods(state, table_ref)?;
    register_stateful_methods(state, table_ref)?;
    register_slot_mutation_methods(state, table_ref)?;
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(
        state,
        "IsAttackAction",
        super::targeting::is_attack_action_flag,
    )?;
    // The original Wrath bars read these globals: `ActionButton.lua`, `BonusActionBarFrame.lua`.
    #[cfg(feature = "client-wrath")]
    for (name, query) in [
        ("GetActionBarPage", get_action_bar_page as RustFn),
        ("ChangeActionBarPage", set_action_bar_page),
        ("GetBonusBarOffset", get_bonus_bar_offset),
        ("GetMultiCastBarOffset", get_multicast_bar_offset),
        (
            "IsUsableAction",
            crate::c_api::action_usability::is_usable_action,
        ),
        ("GetActionCount", get_action_count),
        ("IsConsumableAction", is_consumable_action),
        ("IsStackableAction", is_stackable_action),
        ("IsEquippedAction", is_equipped_action),
    ] {
        LuaApiMut::register_function(state, name, query)?;
    }
    // These approved legacy consumers share the namespaced state-backed query.
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Wrath | crate::client_profile::ClientProfile::Mists
    ) {
        LuaApiMut::register_function(state, "IsAutoRepeatAction", is_auto_repeat_action)?;
    }
    if cfg!(any(
        feature = "retail-12-0-0",
        feature = "client-wowforever",
        classic_client_api
    )) {
        table_set_rust_fn_static(
            state,
            table_ref,
            "UnregisterActionUIButton",
            crate::c_api::c_action_bar::unregister_action_ui_button,
        )?;
    }
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-wowforever",
        classic_client_api
    ))]
    crate::c_api::c_action_bar_queries::register(state, table_ref)?;
    crate::c_api::action_macros::register(state, table_ref)?;
    crate::c_api::c_action_bar_spell_slots::register(state, table_ref)?;
    Ok(())
}

fn register_slot_mutation_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    install_action_bar_methods(state, table_ref, SLOT_MUTATION_METHODS)
}
