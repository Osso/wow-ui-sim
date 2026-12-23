//! Buyback reads; collection contents are an explicit simulator scenario.

use crate::items;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaError, LuaResult, RuntimeError, Val};

/// A sold stack's configured read snapshot, independent of merchant stock.
/// Price is total copper; availability/usability/binding are supplied, not inferred from item type.
#[derive(Debug, Clone)]
pub struct BuybackItem {
    /// Original owned stack for a local sale; supplied rows only have read data.
    pub owned_item: Option<sim_inventory::BagItem>,
    pub item_id: u32,
    pub quantity: u32,
    pub price: u64,
    pub num_available: i32,
    pub is_usable: bool,
    pub is_bound: bool,
}

pub(crate) fn buyback_at(state: &LuaState) -> LuaResult<Option<BuybackItem>> {
    let index = i64::from_stack(state, 1)?;
    let slot = usize::try_from(index)
        .ok()
        .and_then(|index| index.checked_sub(1));
    let model = borrow_state(state)?;
    Ok(slot.and_then(|slot| model.merchant_buyback_items.get(slot).cloned()))
}

fn unknown_item(item_id: u32) -> LuaError {
    LuaError::Runtime(RuntimeError {
        message: format!("unknown buyback item {item_id}: item metadata is not modeled"),
        level: 1,
        traceback: vec![],
    })
}

fn get_num_buyback_items(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.merchant_buyback_items.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_buyback_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(entry) = buyback_at(state)? else {
        return Ok(0);
    };
    let item = items::get_item(entry.item_id).ok_or_else(|| unknown_item(entry.item_id))?;
    let name = create_string(state, item.name);
    state.push(name);
    state.push(Val::Num(item.icon_file_data_id as f64));
    state.push(Val::Num(entry.price as f64));
    state.push(Val::Num(entry.quantity as f64));
    state.push(Val::Num(entry.num_available as f64));
    state.push(Val::Bool(entry.is_usable));
    state.push(Val::Bool(entry.is_bound));
    Ok(7)
}

fn get_buyback_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let Some(entry) = buyback_at(state)? else {
        return Ok(0);
    };
    let link = match &entry.owned_item {
        Some(item) => crate::c_api::item_spell::container_item_link(item),
        None => crate::c_api::item_spell::item_link_for_id(entry.item_id),
    };
    let link = link.ok_or_else(|| unknown_item(entry.item_id))?;
    let link = create_string(state, &link);
    state.push(link);
    Ok(1)
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    // The original Camelot MerchantFrame.lua:674–710,790–798 uses these globals.
    #[cfg(feature = "client-wowforever")]
    super::merchant_purchases::register_all(lua)?;
    LuaApiMut::register_function(lua, "GetNumBuybackItems", get_num_buyback_items)?;
    LuaApiMut::register_function(lua, "GetBuybackItemInfo", get_buyback_item_info)?;
    LuaApiMut::register_function(lua, "GetBuybackItemLink", get_buyback_item_link)
}

/// Appends a sold stack to the buyback tab: `itemID, quantity, price, usable, bound`.
/// INFERRED: a buyback slot offers its whole stack (`numAvailable = -1`).
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
pub(crate) fn add_buyback_item(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
    use crate::lua_api::methods::borrow_state_mut;
    use rilua::runtime_error;

    let usage = "Usage: A_Admin.AddBuybackItem(itemID, quantity, price, isUsable, isBound)";
    let item_id = u32::from_stack(state, 1)?;
    let quantity = u32::from_stack(state, 2)?;
    let price = f64::from_stack(state, 3)?;
    if crate::items::get_item(item_id).is_none() || quantity == 0 || !(price >= 0.0) {
        return Err(runtime_error(usage));
    }
    let entry = BuybackItem {
        owned_item: None,
        item_id,
        quantity,
        price: price as u64,
        num_available: -1,
        is_usable: bool::from_stack(state, 4)?,
        is_bound: bool::from_stack(state, 5)?,
    };
    borrow_state_mut(state)?.merchant_buyback_items.push(entry);
    dispatch_event_now(state, "MERCHANT_UPDATE", &[])?;
    Ok(0)
}
