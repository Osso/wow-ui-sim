//! Shared PTR/Forever SD/HD inputs and PTR-only 70493 consumer declarations.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_bridge::table_set_rust_fn;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use sim_system::c_api::ptr_i4_game_rules::is_hardcore_active;
use sim_system::c_api::ptr_i4_game_rules::is_rewards_shop_enabled_rules;
use sim_system::c_api::ptr_i4_game_rules::is_rewards_shop_enabled_store;
use sim_system::c_api::ptr_i4_game_rules::is_self_found_allowed;
use sim_system::c_api::ptr_i4_game_rules::register_recent_allies_categories;
use sim_system::c_api::ptr_i4_game_rules::register_shared_game_rules;
use sim_system::c_api::ptr_i4_game_rules::register_splash_queries;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        return Ok(());
    }
    let (namespace, enums) = register_shared_game_rules(state)?;
    if ACTIVE == ClientProfile::Ptr {
        register_ptr_game_rules(state, namespace, enums)?;
    }
    Ok(())
}

fn register_ptr_game_rules(
    state: &mut LuaState,
    namespace: GcRef<Table>,
    enums: Val,
) -> LuaResult<()> {
    #[cfg(feature = "client-ptr")]
    register_ptr_models(state)?;
    let store = super::helpers::ensure_namespace(state, "C_StorePublic")?;
    table_set_rust_fn(
        state,
        store,
        "IsRewardsShopEnabled",
        is_rewards_shop_enabled_store,
    )?;
    table_set_rust_fn(
        state,
        namespace,
        "IsRewardsShopEnabled",
        is_rewards_shop_enabled_rules,
    )?;
    table_set_rust_fn(state, namespace, "IsHardcoreActive", is_hardcore_active)?;
    table_set_rust_fn(
        state,
        namespace,
        "IsSelfFoundAllowed",
        is_self_found_allowed,
    )?;
    register_splash_queries(state, namespace)?;
    register_recent_allies_categories(state, enums);
    Ok(())
}

#[cfg(feature = "client-ptr")]
fn register_ptr_models(state: &mut LuaState) -> LuaResult<()> {
    super::ptr_store_override::register(state)?;
    super::ptr_functions::register(state)?;
    super::talebound::register(state)
}
