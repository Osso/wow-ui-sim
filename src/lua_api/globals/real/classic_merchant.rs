//! Merchant globals of Mists, Era and Anniversary over the shared offer model.
//!
//! Consumer: `Blizzard_UIPanels_Game/{TBC,Vanilla}/MerchantFrame.lua`.

use super::merchant_filter::get_merchant_item_id;
use super::merchant_repair::can_merchant_repair;
use rilua::LuaApiMut;
use rilua::LuaResult;
use sim_items::lua_api::globals::real::classic_merchant::get_merchant_item_info;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetMerchantItemInfo", get_merchant_item_info)?;
    LuaApiMut::register_function(lua, "GetMerchantItemID", get_merchant_item_id)?;
    LuaApiMut::register_function(lua, "CanMerchantRepair", can_merchant_repair)?;
    super::cursor_presentation::register_merchant_cursors(lua)?;
    crate::c_api::merchant_repair::register(lua)
}
