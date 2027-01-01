//! The runeforge powers, supplied items and prices, and the close request of the runeforge interaction.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::c_legendary_crafting::RuneforgeAvailability;
pub use sim_base::c_api::c_legendary_crafting::RuneforgeInteraction;
#[cfg(modern_retail_api)]
use sim_base::c_api::c_legendary_crafting::RuneforgePower;
#[cfg(modern_retail_api)]
use sim_items::c_api::c_legendary_crafting::LEGENDARY_CRAFT_SPELL_ID;
use sim_items::c_api::c_legendary_crafting::close_runeforge_interaction;
#[cfg(modern_retail_api)]
use sim_items::c_api::c_legendary_crafting::get_craft_spell_id;
#[cfg(modern_retail_api)]
use sim_items::c_api::c_legendary_crafting::missing_observation;
#[cfg(modern_retail_api)]
use sim_items::c_api::c_legendary_crafting::push_ids;
#[cfg(modern_retail_api)]
use sim_items::c_api::c_legendary_crafting::push_record;
pub(crate) use sim_items::c_api::c_legendary_crafting::register_admin;
use sim_items::c_api::c_legendary_crafting::register_catalog_queries;
use sim_items::c_api::c_legendary_crafting::register_open_queries;

#[cfg(modern_retail_api)]
mod catalog;
#[cfg(modern_retail_api)]
mod crafting;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_LegendaryCrafting")?;
    // LegendaryCraftingDocumentation.lua:11 in Retail, PTR and Forever.
    table_set_rust_fn_static(
        state,
        namespace,
        "CloseRuneforgeInteraction",
        close_runeforge_interaction,
    )?;
    #[cfg(modern_retail_api)]
    catalog::register(state, namespace)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(
        state,
        namespace,
        "GetRuneforgeLegendaryCraftSpellID",
        get_craft_spell_id,
    )?;
    #[cfg(modern_retail_api)]
    crafting::register(state, namespace)?;
    if ACTIVE.shares_retail_12_api() {
        register_open_queries(state, namespace)?;
        register_catalog_queries(state, namespace)?;
    }
    Ok(())
}
