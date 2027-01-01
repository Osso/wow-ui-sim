use crate::c_api::ensure_namespace;
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::c_api::item_spell::c_container::container_item_link;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_items::c_api::item_spell::c_container::register_bank_sorts;
use sim_items::c_api::item_spell::c_container::register_battle_pay;
pub(crate) use sim_items::c_api::item_spell::c_container::register_c_item_upgrade;
use sim_items::c_api::item_spell::c_container::register_cleanup_and_search_methods;
use sim_items::c_api::item_spell::c_container::register_container_query_methods;

pub(crate) fn register_c_container(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Container")?;
    register_container_query_methods(state, table_ref)?;
    register_cleanup_and_search_methods(state, table_ref)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    register_bank_sorts(state, table_ref)?;
    #[cfg(not(feature = "client-wrath"))]
    crate::c_api::container_purchase::register(state, table_ref)?;
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "ShowContainerSellCursor",
        crate::c_api::container_item_queries::show_sell_cursor,
    )?;
    crate::c_api::container_quest::register(state)?;
    crate::c_api::container_socketing::register(state, table_ref)?;
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "SetBagPortraitTexture",
        crate::c_api::container_item_queries::bag_portrait,
    )?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        crate::c_api::container_item_queries::register(state)?;
    }
    register_battle_pay(state, table_ref)?;
    crate::c_api::container_inventory::register(state)
}
