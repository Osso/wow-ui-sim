use crate::c_api::item_spell::{c_item_is_consumable_item, c_item_is_equippable_item};
use rilua::LuaApiMut;
pub(crate) use sim_base::lua_api::globals::inventory_probes::inventory_item_link;
pub(super) use sim_base::lua_api::globals::inventory_probes::player_equipped_item_id;
use sim_items::lua_api::globals::inventory_probes::can_inspect;
use sim_items::lua_api::globals::inventory_probes::can_loot_unit;
use sim_items::lua_api::globals::inventory_probes::can_merchant;
use sim_items::lua_api::globals::inventory_probes::get_inventory_alert_status;
use sim_items::lua_api::globals::inventory_probes::get_inventory_item_broken;
use sim_items::lua_api::globals::inventory_probes::get_inventory_item_count;
use sim_items::lua_api::globals::inventory_probes::get_inventory_item_durability;
use sim_items::lua_api::globals::inventory_probes::get_inventory_item_equipped_unusable;
use sim_items::lua_api::globals::inventory_probes::get_inventory_item_id;
use sim_items::lua_api::globals::inventory_probes::get_inventory_item_link;
use sim_items::lua_api::globals::inventory_probes::get_inventory_item_quality;
use sim_items::lua_api::globals::inventory_probes::get_inventory_item_texture;
use sim_items::lua_api::globals::inventory_probes::is_inventory_item_locked;
use sim_items::lua_api::globals::inventory_probes::notify_inspect;

fn register_inspect(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "NotifyInspect", notify_inspect)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    super::real::inspect_honor::register(lua)?;
    #[cfg(classic_client_api)]
    super::real::classic_inspect_pvp::register(lua)?;
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsInventoryItemLocked", is_inventory_item_locked)?;
    if crate::client_profile::ACTIVE.has_legacy_item_globals() {
        LuaApiMut::register_function(lua, "IsEquippableItem", c_item_is_equippable_item)?;
        LuaApiMut::register_function(lua, "IsConsumableItem", c_item_is_consumable_item)?;
    }
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        let dressable = crate::c_api::item_spell::dressable_item::is_dressable_item;
        LuaApiMut::register_function(lua, "IsDressableItem", dressable)?;
    }
    LuaApiMut::register_function(lua, "CanLootUnit", can_loot_unit)?;
    LuaApiMut::register_function(lua, "CanMerchant", can_merchant)?;
    LuaApiMut::register_function(lua, "CanInspect", can_inspect)?;
    register_inspect(lua)?;
    LuaApiMut::register_function(lua, "GetInventoryItemID", get_inventory_item_id)?;
    LuaApiMut::register_function(lua, "GetInventoryItemTexture", get_inventory_item_texture)?;
    LuaApiMut::register_function(lua, "GetInventoryItemLink", get_inventory_item_link)?;
    LuaApiMut::register_function(lua, "GetInventoryItemBroken", get_inventory_item_broken)?;
    LuaApiMut::register_function(
        lua,
        "GetInventoryItemDurability",
        get_inventory_item_durability,
    )?;
    LuaApiMut::register_function(lua, "GetInventoryAlertStatus", get_inventory_alert_status)?;
    LuaApiMut::register_function(
        lua,
        "GetInventoryItemEquippedUnusable",
        get_inventory_item_equipped_unusable,
    )?;
    LuaApiMut::register_function(lua, "GetInventoryItemQuality", get_inventory_item_quality)?;
    LuaApiMut::register_function(lua, "GetInventoryItemCount", get_inventory_item_count)?;
    Ok(())
}
