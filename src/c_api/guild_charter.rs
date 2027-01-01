//! Local registrar quote and receipt of a named, owned charter.
use crate::lua_api::globals::state_backed_queries::{
    dispatch_event_now, dispatch_named_game_error,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, val_to_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;

// INFERRED for both current profiles from the Blizzard game manuals:
// Retail Game Manual p.140, Classic Game Manual p.147. Current native quote UNKNOWN.
const CHARTER_COST_COPPER: i64 = 1000;
// INFERRED for the pinned profiles from the historical Guild Charter item 5863.
// See docs/specs/retail-visible-ui-17.md for evidence and limits.
const CHARTER_ITEM_ID: u32 = 5863;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(state, state.global, "GetGuildCharterCost", quote)?;
    table_set_rust_fn_static(state, state.global, "BuyGuildCharter", purchase)
}

/// VERIFIED (clean-room answer 458): the client looks for a charter in the bags and needs no open
/// registrar. The request for a charter that it finds has no answer: guild creation is not modeled.
pub(crate) fn turn_in(state: &mut LuaState) -> LuaResult<u32> {
    if carried_item(&*borrow_state(state)?, CHARTER_ITEM_ID).is_none() {
        dispatch_named_game_error(
            state,
            "LE_GAME_ERR_NO_GUILD_CHARTER",
            "ERR_NO_GUILD_CHARTER",
        )?;
    }
    Ok(0)
}

fn quote(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(CHARTER_COST_COPPER as f64));
    Ok(1)
}

fn purchase(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let label = super::global_val(state, "GUILD_CHARTER");
    let label = val_to_string(state, label)
        .ok_or_else(|| rilua::runtime_error("BuyGuildCharter: guild charter label unavailable"))?;
    let bag = receive_charter(&mut *borrow_state_mut(state)?, name, label);
    if let Some(bag) = bag {
        super::new_items::publish_bag_receipt(state, bag)?;
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    Ok(0)
}

fn receive_charter(sim: &mut SimState, name: String, label: String) -> Option<i32> {
    if name.trim().is_empty() || sim.world.guild_name.is_some() {
        return None;
    }
    let bag = receive_charter_item(sim, CHARTER_ITEM_ID, CHARTER_COST_COPPER, &label)?;
    sim.world.guild_charter_name = Some(name);
    Some(bag)
}

/// Pays for a charter and puts it in a bag. Nothing happens without the money, without space, or with a
/// second charter of the same kind.
pub(crate) fn receive_charter_item(
    sim: &mut SimState,
    item_id: u32,
    cost: i64,
    label: &str,
) -> Option<i32> {
    if sim.player.money < cost || owns_item(sim, item_id) {
        return None;
    }
    let receipt = BagItem {
        owned_identity: None,
        item_id,
        stack_count: 1,
        hyperlink: Some(format!("|Hitem:{item_id}|h[{label}]|h")),
        durability: None,
        applied_transmog: None,
    };
    let bag = sim.inventory_mut().receive_bag_item(receipt)?;
    sim.player.money -= cost;
    Some(bag)
}

/// The slot of an item in the backpack or an equipped bag.
pub(crate) fn carried_item(sim: &SimState, item_id: u32) -> Option<(i32, i32)> {
    sim.bag_items
        .iter()
        .find(|((bag, _), item)| (0..=4).contains(bag) && item.item_id == item_id)
        .map(|(slot, _)| *slot)
}

fn owns_item(sim: &SimState, item_id: u32) -> bool {
    sim.bag_items.values().any(|item| item.item_id == item_id)
}
