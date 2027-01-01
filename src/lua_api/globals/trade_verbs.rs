use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_items::lua_api::globals::trade_verbs::TRADE_SLOTS;
use sim_items::lua_api::globals::trade_verbs::TradeItemOwner;
use sim_items::lua_api::globals::trade_verbs::accept_trade;
use sim_items::lua_api::globals::trade_verbs::cancel_trade;
use sim_items::lua_api::globals::trade_verbs::click_trade_button;
use sim_items::lua_api::globals::trade_verbs::close_trade;
use sim_items::lua_api::globals::trade_verbs::get_player_trade_money;
use sim_items::lua_api::globals::trade_verbs::get_target_trade_money;
use sim_items::lua_api::globals::trade_verbs::get_trade_player_item_info;
use sim_items::lua_api::globals::trade_verbs::get_trade_player_item_link;
use sim_items::lua_api::globals::trade_verbs::get_trade_target_item_info;
use sim_items::lua_api::globals::trade_verbs::get_trade_target_item_link;
use sim_items::lua_api::globals::trade_verbs::initiate_trade;
pub(super) use sim_items::lua_api::globals::trade_verbs::register_admin;
use sim_items::lua_api::globals::trade_verbs::register_c_trade_info;
use sim_items::lua_api::globals::trade_verbs::set_cursor_item_slot;
pub(crate) use sim_items::lua_api::globals::trade_verbs::set_trade_currency;
use sim_items::lua_api::globals::trade_verbs::stack_i32;
use sim_items::lua_api::globals::trade_verbs::trade_slot_item;

/// A spell that waits for an item takes the item that the trade partner shows in the last slot, which is not traded.
/// The other slots and a click without a waiting spell do nothing (VERIFIED on Retail and Forever, clean room 657).
fn click_target_trade_button(state: &mut LuaState) -> LuaResult<u32> {
    if stack_i32(state, 1) != Some(TRADE_SLOTS as i32) {
        return Ok(0);
    }
    let item = trade_slot_item(state, &TradeItemOwner::Target);
    super::combat_verbs::targeting_cursor::take_item(state, item.map(|(item_id, _)| item_id))?;
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "InitiateTrade", initiate_trade)?;
    LuaApiMut::register_function(lua, "AcceptTrade", accept_trade)?;
    LuaApiMut::register_function(
        lua,
        "CancelTradeAccept",
        crate::c_api::c_trade_info::cancel_trade_accept,
    )?;
    LuaApiMut::register_function(lua, "CancelTrade", cancel_trade)?;
    LuaApiMut::register_function(lua, "CloseTrade", close_trade)?;
    LuaApiMut::register_function(lua, "SetTradeCurrency", set_trade_currency)?;
    LuaApiMut::register_function(lua, "SetCursorItemSlot", set_cursor_item_slot)?;
    LuaApiMut::register_function(lua, "GetPlayerTradeMoney", get_player_trade_money)?;
    LuaApiMut::register_function(lua, "GetTargetTradeMoney", get_target_trade_money)?;
    LuaApiMut::register_function(lua, "GetTradePlayerItemInfo", get_trade_player_item_info)?;
    LuaApiMut::register_function(lua, "GetTradeTargetItemInfo", get_trade_target_item_info)?;
    LuaApiMut::register_function(lua, "GetTradePlayerItemLink", get_trade_player_item_link)?;
    LuaApiMut::register_function(lua, "GetTradeTargetItemLink", get_trade_target_item_link)?;
    LuaApiMut::register_function(lua, "ClickTradeButton", click_trade_button)?;
    LuaApiMut::register_function(lua, "ClickTargetTradeButton", click_target_trade_button)?;
    register_c_trade_info(lua.state_mut())?;
    Ok(())
}
