//! Inventory pickup verbs that move items through `SimState.cursor_item`
//! and the existing `bag_items` / `equipped_items` maps.
//!
//! Migrates 7 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `PickupContainerItem(bag, slot)` — bag → cursor
//! - `PickupInventoryItem(slot)`      — equip slot → cursor
//! - `PickupBagFromSlot(slot)`        — bag container slot → cursor
//!   (bag container slots are the same equipment slot range covered by
//!    `PickupInventoryItem`; this is a named alias for the bag slots 20-23)
//! - `PickupMerchantItem(index)`      — supplied merchant offer → cursor
//! - `PutItemInBackpack()`            — cursor item → backpack slot 1-16
//! - `PutItemInBag(slot)`             — cursor item → equipped bag slot
//! - `EquipCursorItem(slot)`          — cursor → equip slot
//! - `DeleteCursorItem()`             — clears cursor
//! - `PlaceAction(slot)`              — cursor action → action bar slot (PTR swaps occupied slots)
//!
//! Registered from `register_tail_globals` after `missing_surface` so the
//! Rust impls supersede any `stub_nil` entries that slipped through.

use crate::c_api::classic_bag_slots;
use crate::c_api::container_inventory::{
    equip_cursor_item, pickup_container_item, pickup_inventory_item, split_container_item,
    use_container_item,
};
use crate::c_api::cursor_hold;
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::real::merchant_pickup::pickup_merchant_item;
use crate::lua_api::globals::real::merchant_purchases::{Destination, checkout_held_offer};
use crate::lua_api::globals::real::texture_result::stored_path;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::state_types::CursorInfo;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub(crate) use sim_base::lua_api::globals::inventory_verbs::cancel_cursor_payload;
use sim_items::lua_api::globals::inventory_verbs::action_cursor_at_slot;
use sim_items::lua_api::globals::inventory_verbs::clear_cursor;
use sim_items::lua_api::globals::inventory_verbs::cursor_has_item;
use sim_items::lua_api::globals::inventory_verbs::cursor_has_macro;
use sim_items::lua_api::globals::inventory_verbs::delete_cursor_item;
use sim_items::lua_api::globals::inventory_verbs::drop_cursor_money;
use sim_items::lua_api::globals::inventory_verbs::get_cursor_info;
use sim_items::lua_api::globals::inventory_verbs::get_cursor_money;
use sim_items::lua_api::globals::inventory_verbs::has_action;
use sim_items::lua_api::globals::inventory_verbs::pickup_action;
use sim_items::lua_api::globals::inventory_verbs::pickup_player_money;
use sim_items::lua_api::globals::inventory_verbs::place_action;
use sim_items::lua_api::globals::inventory_verbs::push_action_info;
use sim_items::lua_api::globals::inventory_verbs::push_cursor_kind_id;
#[cfg(modern_retail_api)]
pub(crate) use sim_items::lua_api::globals::inventory_verbs::put_action_in_slot;
use sim_items::lua_api::globals::inventory_verbs::register_cursor_payload_queries;
use sim_items::lua_api::globals::inventory_verbs::stack_i32;
use sim_items::lua_api::globals::inventory_verbs::stack_u32;

fn place_cursor_item_in_backpack(state: &mut LuaState) -> LuaResult<u32> {
    if checkout_held_offer(state, Destination::Bag(0))? {
        state.push(Val::Bool(true));
        return Ok(1);
    }
    if cursor_hold::held_item(&*borrow_state(state)?).is_none()
        || !cursor_hold::drop_in_bag(state, 0)?
    {
        return Ok(0);
    }
    state.push(Val::Bool(true));
    Ok(1)
}

/// `PickupBagFromSlot(slot)` — alias for `PickupInventoryItem` targeted at
/// the bag container slot range. Shares the same implementation.
fn pickup_bag_from_slot(state: &mut LuaState) -> LuaResult<u32> {
    pickup_inventory_item(state)
}

fn get_action_texture(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_u32(state, 1);
    let texture = match slot {
        Some(slot) => crate::c_api::c_action_bar::action_texture_path(state, slot)?,
        None => None,
    };
    match texture {
        Some(path) => {
            let path_val = create_string(state, &stored_path(&path));
            state.push(path_val);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_action_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_u32(state, 1);
    let action = slot.and_then(|slot| action_cursor_at_slot(state, slot));
    if let (Some(slot), Some(CursorInfo::Macro { macro_index })) = (slot, &action) {
        return push_macro_action_info(state, slot, *macro_index);
    }
    push_action_info(state, action)
}

/// The original clients return two values. The clients that share the Retail API return
/// what the macro shows.
fn push_macro_action_info(state: &mut LuaState, slot: u32, macro_index: u32) -> LuaResult<u32> {
    if !ACTIVE.shares_retail_12_api() {
        return push_cursor_kind_id(state, "macro", macro_index);
    }
    let info = crate::c_api::action_macros::macro_action_info(state, slot, macro_index)?;
    push_cursor_kind_id(state, "macro", info.id)?;
    let subtype = create_string(state, info.subtype);
    state.push(subtype);
    Ok(3)
}

/// `PutItemInBackpack()` — move a cursor item into the first free backpack
/// slot. Silent no-op for non-item cursors or when the backpack is full.
fn put_item_in_backpack(state: &mut LuaState) -> LuaResult<u32> {
    place_cursor_item_in_backpack(state)
}

/// `PutItemInBag(slot)` — put a held bag into a bag slot, or another held item into
/// the bag there. Slot 0 is the backpack.
fn put_item_in_bag(state: &mut LuaState) -> LuaResult<u32> {
    let Some(bag_slot) = stack_i32(state, 1) else {
        return Ok(0);
    };
    if bag_slot == 0 {
        return place_cursor_item_in_backpack(state);
    }
    let had_item = classic_bag_slots::put_in_bag_slot(state, bag_slot)?;
    state.push(Val::Bool(had_item));
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    register_inventory_transfers(lua)?;
    register_cursor_verbs(lua)
}

fn register_inventory_transfers(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "PickupContainerItem", pickup_container_item)?;
    if crate::client_profile::ACTIVE.has_legacy_item_globals() {
        LuaApiMut::register_function(lua, "SplitContainerItem", split_container_item)?;
    }
    LuaApiMut::register_function(lua, "UseContainerItem", use_container_item)?;
    LuaApiMut::register_function(lua, "PickupInventoryItem", pickup_inventory_item)?;
    LuaApiMut::register_function(lua, "PickupBagFromSlot", pickup_bag_from_slot)?;
    LuaApiMut::register_function(lua, "PickupAction", pickup_action)?;
    LuaApiMut::register_function(lua, "HasAction", has_action)?;
    LuaApiMut::register_function(lua, "GetActionTexture", get_action_texture)?;
    LuaApiMut::register_function(lua, "GetActionInfo", get_action_info)?;
    LuaApiMut::register_function(lua, "PickupMerchantItem", pickup_merchant_item)?;
    LuaApiMut::register_function(lua, "PutItemInBackpack", put_item_in_backpack)?;
    LuaApiMut::register_function(lua, "PutItemInBag", put_item_in_bag)?;
    LuaApiMut::register_function(lua, "EquipCursorItem", equip_cursor_item)?;
    register_auto_equip(lua)
}

fn register_auto_equip(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Retail and Forever PlayerScriptDocumentation.lua:38; Mists :37. The Wrath paper doll
    // calls it too (FrameXML/PaperDollFrame.lua:151).
    LuaApiMut::register_function(
        lua,
        "AutoEquipCursorItem",
        crate::c_api::container_inventory::auto_equip_cursor_item,
    )?;
    Ok(())
}

fn register_cursor_verbs(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "DeleteCursorItem", delete_cursor_item)?;
    LuaApiMut::register_function(lua, "ClearCursor", clear_cursor)?;
    LuaApiMut::register_function(lua, "GetCursorInfo", get_cursor_info)?;
    LuaApiMut::register_function(lua, "CursorHasItem", cursor_has_item)?;
    register_cursor_payload_queries(lua)?;
    if crate::lua_api::globals::real::macro_getters::USE_MODELED_MACRO_GETTERS {
        LuaApiMut::register_function(lua, "CursorHasMacro", cursor_has_macro)?;
    }
    LuaApiMut::register_function(lua, "PlaceAction", place_action)?;
    LuaApiMut::register_function(
        lua,
        "UseInventoryItem",
        crate::c_api::container_inventory::use_inventory_item,
    )?;
    LuaApiMut::register_function(lua, "PickupPlayerMoney", pickup_player_money)?;
    LuaApiMut::register_function(lua, "DropCursorMoney", drop_cursor_money)?;
    LuaApiMut::register_function(lua, "GetCursorMoney", get_cursor_money)?;
    Ok(())
}
