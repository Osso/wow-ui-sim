use crate::c_api::classic_bag_slots;
use crate::c_api::item_spell::item_link_for_id;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

const FIRST_EQUIPMENT_SLOT_ID: i32 = 1;
use sim_inventory::{LAST_PROFESSION_SLOT_ID, is_named_bag_slot};

pub fn is_equipment_slot(slot: i32) -> bool {
    (FIRST_EQUIPMENT_SLOT_ID..=LAST_PROFESSION_SLOT_ID).contains(&slot)
}

/// The player has this inventory slot, with or without an item in it.
pub fn is_player_inventory_slot(sim: &SimState, slot: i32) -> bool {
    is_equipment_slot(slot)
        || is_named_bag_slot(slot)
        || crate::c_api::world_loot_object::is_equippable_spell_slot(slot)
        || classic_bag_slots::is_mirrored_slot(slot)
        || classic_bag_slots::bag_of_slot(sim, slot).is_some()
}

pub fn player_equipped_item_id(state: &mut LuaState, unit: &str, slot: i32) -> Option<u32> {
    if unit != "player" {
        return None;
    }
    let sim = borrow_state(state).ok()?;
    if let Some(item) = classic_bag_slots::mirrored_item(&sim, slot) {
        return Some(item.item_id);
    }
    if !is_player_inventory_slot(&sim, slot) {
        return None;
    }
    let bag = sim
        .bag_info
        .values()
        .find(|bag| bag.inventory_slot == Some(slot));
    sim.player
        .equipped_items
        .get(&slot)
        .map(|item| item.item_id)
        .or_else(|| bag.and_then(|bag| bag.item_id))
}

/// The link of the item that `unit` wears in `slot`.
pub fn inventory_item_link(
    state: &mut LuaState,
    unit: &str,
    slot: i32,
) -> LuaResult<Option<String>> {
    let Some(item_id) = player_equipped_item_id(state, unit, slot) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    Ok(captured_inventory_link(&sim, slot, item_id).or_else(|| item_link_for_id(&sim, item_id)))
}

/// The link that a bank item, key, equipped bag, enchanted or gemmed item carries.
fn captured_inventory_link(sim: &SimState, slot: i32, item_id: u32) -> Option<String> {
    if let Some(item) = classic_bag_slots::mirrored_item(sim, slot) {
        return item.hyperlink.clone();
    }
    sim.bag_info
        .values()
        .find(|bag| bag.inventory_slot == Some(slot) && bag.item_id == Some(item_id))
        .and_then(|bag| bag.hyperlink.clone())
        .or_else(|| sim.player.equipped_items.get(&slot)?.hyperlink.clone())
}
