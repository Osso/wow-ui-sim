//! `C_Item` GUID queries and script item locks over the bag-item model.
//!
//! The simulator issues bag item GUIDs as `Item-<bag>-<slot>-<itemID>`
//! (`C_Item.GetItemGUID`). A GUID resolves only while that bag slot still
//! holds the same item. A worn item has the GUID that a host supplied, or the token
//! `Item-Owned-<identity>`. The text of a native item GUID is not modeled.

use super::item_equip::dispatch_lock_transition;
use super::item_equip::ensure_identity;
use super::item_equip::find_identity_slot;
use super::item_equip::parse_owned_tooltip_guid;
use super::item_equip::set_lock_reason;
use crate::c_api::cursor_hold;
use crate::c_api::item_location::{ItemSlot, read_numeric_item_slot};
use crate::c_api::item_spell::container_item_link;
use crate::c_api::item_spell::parse_item_guid;
use crate::lua_api::SimState;
use crate::lua_api::globals::inventory_probes::inventory_item_link;
use crate::lua_api::globals::real::cursor_model;
#[cfg(ptr_forever_api)]
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};
pub(crate) use sim_base::c_api::item_spell::item_guid::item_guid_at;
use sim_base::c_api::item_spell::item_guid::supplied_guid_place;
use sim_base::lua_api::globals::real::usage_errors::usage_error;

/// Simulator-internal lock reason bit for `C_Item.LockItem`; not a native value.
const SCRIPT_LOCK_REASON: u32 = 4;

/// ItemDocumentation.lua:544/:749/:764/:1498 (Retail), :566/:771/:786/:1535 (Forever).
pub(super) fn register_guid_queries(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "GetItemIDByGUID", get_item_id_by_guid)?;
    table_set_rust_fn_static(state, table, "GetItemLinkByGUID", get_item_link_by_guid)?;
    table_set_rust_fn_static(state, table, "GetItemLocation", get_item_location)?;
    #[cfg(ptr_forever_api)]
    {
        table_set_rust_fn_static(state, table, "DeleteItem", delete_item)?;
        table_set_rust_fn_static(state, table, "ConfirmDeleteItem", confirm_delete_item)?;
    }
    table_set_rust_fn_static(state, table, "IsItemGUIDInInventory", is_guid_in_inventory)
}

/// ItemDocumentation.lua:1621/:1631/:1683/:1693 (Retail), and
/// :1658/:1668/:1720/:1730 (Forever 70707). INFERRED shared owned-item locks.
pub(super) fn register_lock_requests(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table, "LockItem", lock_item)?;
    table_set_rust_fn_static(state, table, "UnlockItem", unlock_item)?;
    table_set_rust_fn_static(state, table, "LockItemByGUID", lock_item_by_guid)?;
    table_set_rust_fn_static(state, table, "UnlockItemByGUID", unlock_item_by_guid)
}

/// The place of the item that a GUID names.
pub fn resolve_guid(sim: &SimState, guid: &str) -> Option<ItemSlot> {
    if let Some(identity) = parse_owned_tooltip_guid(guid) {
        return find_identity_slot(sim, identity);
    }
    if let Some(place) = supplied_guid_place(sim, guid) {
        return Some(place);
    }
    let (bag, slot, item_id) = parse_item_guid(guid)?;
    let place = ItemSlot::Bag(bag, slot);
    (place.item_id(sim) == Some(item_id)).then_some(place)
}

fn read_guid(state: &LuaState, usage: &str) -> LuaResult<String> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    if !matches!(value, Val::Str(_)) {
        return Err(usage_error(state, 1, usage));
    }
    String::from_stack(state, 1)
}

fn resolved_guid(state: &LuaState, usage: &str) -> LuaResult<Option<ItemSlot>> {
    let guid = read_guid(state, usage)?;
    Ok(resolve_guid(&*borrow_state(state)?, &guid))
}

fn get_item_id_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local itemID = C_Item.GetItemIDByGUID(itemGUID)";
    let place = resolved_guid(state, USAGE)?;
    let item_id = place.and_then(|place| place.item_id(&*borrow_state(state).ok()?));
    state.push(item_id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn get_item_link_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local itemLink = C_Item.GetItemLinkByGUID(itemGUID)";
    let link = match resolved_guid(state, USAGE)? {
        Some(ItemSlot::Bag(bag, slot)) => {
            let sim = borrow_state(state)?;
            let item = sim.bag_items.get(&(bag, slot));
            item.and_then(|item| container_item_link(&sim, item))
        }
        Some(ItemSlot::Equipment(slot)) => inventory_item_link(state, "player", slot)?,
        None => None,
    };
    let value = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(value);
    Ok(1)
}

fn is_guid_in_inventory(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local valid = C_Item.IsItemGUIDInInventory(itemGUID)";
    let found = resolved_guid(state, USAGE)?.is_some();
    state.push(Val::Bool(found));
    Ok(1)
}

/// ItemSparse.Bonding of a quest item.
#[cfg(ptr_forever_api)]
const BIND_QUEST: u8 = 4;

/// The client refuses to delete these (answer 632). Forever does not have them.
#[cfg(ptr_forever_api)]
const INDESTRUCTIBLE_ITEMS: [u32; 2] = [122270, 122284];

/// `C_Item.ConfirmDeleteItem(itemGUID)`. The usage text and the event are VERIFIED (answer 543); the
/// client can also delete at once, by a test that is UNKNOWN. INFERRED: the client asks first, and a
/// quest item has the quest warning.
#[cfg(ptr_forever_api)]
fn confirm_delete_item(state: &mut LuaState) -> LuaResult<u32> {
    let guid = read_guid(state, "Usage: C_Item.ConfirmDeleteItem(itemGUID)")?;
    if is_indestructible(&*borrow_state(state)?, &guid) {
        dispatch_named_game_error(
            state,
            "LE_GAME_ERR_ITEM_CANT_BE_DESTROYED",
            "ERR_ITEM_CANT_BE_DESTROYED",
        )?;
        return Ok(0);
    }
    let Some((name, quality, bonding)) = deletable_item(&*borrow_state(state)?, &guid) else {
        return Ok(0);
    };
    let quest_warning = f64::from(u8::from(bonding == BIND_QUEST));
    let args = [
        create_string(state, name),
        Val::Num(f64::from(quality)),
        Val::Num(f64::from(bonding)),
        Val::Num(quest_warning),
        create_string(state, &guid),
    ];
    dispatch_event_now(state, "DELETE_ITEM_CONFIRM", &args)?;
    Ok(0)
}

#[cfg(ptr_forever_api)]
fn is_indestructible(sim: &SimState, guid: &str) -> bool {
    let item = resolve_guid(sim, guid).and_then(|place| place.item_id(sim));
    item.is_some_and(|id| INDESTRUCTIBLE_ITEMS.contains(&id))
}

/// The name, the quality and the binding of an item in a bag that no other action holds.
#[cfg(ptr_forever_api)]
fn deletable_item(sim: &SimState, guid: &str) -> Option<(&'static str, u8, u8)> {
    let place = resolve_guid(sim, guid).filter(|place| matches!(place, ItemSlot::Bag(..)))?;
    if super::item_equip::is_locked_at(sim, place) {
        return None;
    }
    let item_id = place.item_id(sim)?;
    let item = sim.item_info(item_id)?;
    let bonding = super::item_spec_derive::item_bonding(item_id).unwrap_or(0);
    Some((item.name, item.quality, bonding))
}

// `ItemDocumentation.lua` of PTR and Forever. INFERRED local owned-stack removal. The deletion of a
// worn item is not modeled.
#[cfg(ptr_forever_api)]
fn delete_item(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: C_Item.DeleteItem(itemGUID)";
    let Some(ItemSlot::Bag(bag, slot)) = resolved_guid(state, USAGE)? else {
        return Ok(0);
    };
    {
        let mut sim = borrow_state_mut(state)?;
        if super::item_equip::is_locked_at(&sim, ItemSlot::Bag(bag, slot)) {
            return Ok(0);
        }
        sim.inventory_mut().remove_bag_item((bag, slot));
    }
    crate::c_api::new_items::publish_bag_receipt(state, bag)?;
    Ok(0)
}

fn get_item_location(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local itemLocation = C_Item.GetItemLocation(itemGUID)";
    let Some(place) = resolved_guid(state, USAGE)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let location = crate::c_api::c_cursor::item_location_val(state, place.cursor_origin());
    state.push(location);
    Ok(1)
}

fn set_script_lock(state: &mut LuaState, slot: ItemSlot, locked: bool) -> LuaResult<u32> {
    let (changed, held) = {
        let mut sim = borrow_state_mut(state)?;
        let Some(identity) = ensure_identity(&mut sim, slot) else {
            return Ok(0);
        };
        let changed = set_lock_reason(&mut sim, slot, identity, SCRIPT_LOCK_REASON, locked);
        (changed, cursor_hold::held_slot(&sim) == Some(slot))
    };
    if locked && held {
        // INFERRED: the script lock takes over the lock of the drag, so no lock event comes.
        cursor_model::clear_and_announce(state)?;
    }
    if changed {
        dispatch_lock_transition(state, slot, locked)?;
    }
    Ok(0)
}

fn location_slot(state: &mut LuaState, api: &str) -> LuaResult<ItemSlot> {
    let location = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    read_numeric_item_slot(state, location)
        .ok_or_else(|| runtime_error(format!("C_Item.{api}: expected item location")))
}

fn lock_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = location_slot(state, "LockItem")?;
    set_script_lock(state, slot, true)
}

fn unlock_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = location_slot(state, "UnlockItem")?;
    set_script_lock(state, slot, false)
}

fn lock_item_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: C_Item.LockItemByGUID(itemGUID)";
    match resolved_guid(state, USAGE)? {
        Some(slot) => set_script_lock(state, slot, true),
        None => Ok(0),
    }
}

fn unlock_item_by_guid(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: C_Item.UnlockItemByGUID(itemGUID)";
    match resolved_guid(state, USAGE)? {
        Some(slot) => set_script_lock(state, slot, false),
        None => Ok(0),
    }
}
