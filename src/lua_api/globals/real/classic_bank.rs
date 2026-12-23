//! Bank globals of the classic clients' `BankFrame.lua`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::classic_bag_layout::{ClassicBagLayout, layout};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

/// `Enum.PlayerInteractionType.Banker`.
const BANKER_INTERACTION: i32 = 8;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    if layout().is_none() {
        return Ok(());
    }
    let methods: &[(&str, rilua::RustFn)] = &[
        ("BankButtonIDToInvSlotID", bank_button_id_to_inv_slot_id),
        ("GetBankSlotCost", get_bank_slot_cost),
        ("GetNumBankSlots", get_num_bank_slots),
        ("PurchaseSlot", purchase_slot),
    ];
    for &(name, function) in methods {
        LuaApiMut::register_function(lua, name, function)?;
    }
    // The 12340 `BankFrame.lua` has neither bag filters nor this index query.
    if ACTIVE != ClientProfile::Wrath {
        register_bag_filter_globals(lua)?;
    }
    Ok(())
}

fn register_bag_filter_globals(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(
        lua,
        "GetFirstBagBankSlotIndex",
        get_first_bag_bank_slot_index,
    )?;
    // INFERRED: client constants of the 1..5 bag filter numbering.
    lua.exec(
        "LE_BAG_FILTER_FLAG_IGNORE_CLEANUP = 1
         LE_BAG_FILTER_FLAG_EQUIPMENT = 2
         LE_BAG_FILTER_FLAG_CONSUMABLES = 3
         LE_BAG_FILTER_FLAG_TRADE_GOODS = 4
         LE_BAG_FILTER_FLAG_JUNK = 5
         NUM_LE_BAG_FILTER_FLAGS = 5",
    )?;
    Ok(())
}

fn active_layout() -> LuaResult<&'static ClassicBagLayout> {
    layout().ok_or_else(|| runtime_error("classic bank global on a modern client"))
}

fn get_num_bank_slots(state: &mut LuaState) -> LuaResult<u32> {
    let slots = borrow_state(state)?.bank_purchased_slots;
    let full = slots >= active_layout()?.bank_bag_slots;
    state.push(Val::Num(f64::from(slots)));
    state.push(Val::Bool(full));
    Ok(2)
}

/// `GetBankSlotCost(purchased)`: the price of the next bank bag slot.
fn get_bank_slot_cost(state: &mut LuaState) -> LuaResult<u32> {
    let purchased = i32::from_stack(state, 1).unwrap_or(0);
    let cost = active_layout()?.slot_cost(purchased);
    state.push(Val::Num(cost as f64));
    Ok(1)
}

/// `PurchaseSlot()` only asks the server; `complete_purchase` is the answer.
fn purchase_slot(state: &mut LuaState) -> LuaResult<u32> {
    let layout = active_layout()?;
    let (open, purchased, money) = {
        let sim = borrow_state(state)?;
        (
            sim.bank_frame_open,
            sim.bank_purchased_slots,
            sim.player.money,
        )
    };
    if !open || purchased >= layout.bank_bag_slots {
        return Ok(0);
    }
    if money < layout.slot_cost(purchased) {
        publish_not_enough_money(state)?;
        return Ok(0);
    }
    borrow_state_mut(state)?.bank_slot_purchase_pending = true;
    Ok(0)
}

/// UI error 0x131 (Mists, VERIFIED); the 12340 event carries the text only.
pub(crate) fn publish_not_enough_money(state: &mut LuaState) -> LuaResult<()> {
    const NOT_ENOUGH_MONEY_ERROR: f64 = 0x131 as f64;
    let text = crate::c_api::global_val(state, "ERR_NOT_ENOUGH_MONEY");
    let args = [Val::Num(NOT_ENOUGH_MONEY_ERROR), text];
    let first = usize::from(ACTIVE == ClientProfile::Wrath);
    dispatch_event_now(state, "UI_ERROR_MESSAGE", &args[first..])
}

/// The server's answer to `PurchaseSlot`: take the money and add the slot.
pub(crate) fn complete_purchase(state: &mut LuaState) -> LuaResult<()> {
    let layout = active_layout()?;
    {
        let mut sim = borrow_state_mut(state)?;
        let purchased = sim.bank_purchased_slots;
        let cost = layout.slot_cost(purchased);
        if purchased >= layout.bank_bag_slots || sim.player.money < cost {
            return Ok(());
        }
        sim.player.money -= cost;
        sim.bank_purchased_slots = purchased + 1;
    }
    dispatch_event_now(state, "PLAYERBANKBAGSLOTS_CHANGED", &[])?;
    dispatch_event_now(state, "PLAYER_MONEY", &[])
}

/// Open the bank, as a talk with a banker does.
pub(crate) fn open_bank_frame(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.bank_frame_open = true;
        sim.active_player_interactions.insert(BANKER_INTERACTION);
    }
    dispatch_event_now(state, "BANKFRAME_OPENED", &[])?;
    publish_interaction(state, "PLAYER_INTERACTION_MANAGER_FRAME_SHOW")?;
    Ok(0)
}

/// `CloseBankFrame()` acts only while the banker interaction is active.
pub(crate) fn close_bank_frame(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if !std::mem::take(&mut sim.bank_frame_open) {
            return Ok(0);
        }
        sim.active_player_interactions.remove(&BANKER_INTERACTION);
    }
    dispatch_event_now(state, "BANKFRAME_CLOSED", &[])?;
    publish_interaction(state, "PLAYER_INTERACTION_MANAGER_FRAME_HIDE")?;
    Ok(0)
}

fn publish_interaction(state: &mut LuaState, event: &str) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let banker = Val::Num(f64::from(BANKER_INTERACTION));
    dispatch_event_now(state, event, &[banker])
}

/// `BankButtonIDToInvSlotID(id, isBag)`. The 12340 bank bag buttons carry their
/// container number, the others the bank bag index.
fn bank_button_id_to_inv_slot_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    // VERIFIED (Mists): only a number marks a bag; `true` reads the bank item.
    let is_bag = matches!(stack_val(state, 2), Val::Num(_));
    let layout = active_layout()?;
    let slot = match (is_bag, ACTIVE) {
        (false, _) => layout.bank_inventory_base + id,
        (true, ClientProfile::Wrath) => {
            layout.bank_bag_inventory_slot(id - sim_inventory::LAST_CARRIED_BAG_ID)
        }
        (true, _) => layout.bank_bag_inventory_slot(id),
    };
    state.push(Val::Num(f64::from(slot)));
    Ok(1)
}

fn get_first_bag_bank_slot_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = active_layout()?.first_bag_slot_index;
    state.push(Val::Num(f64::from(index)));
    Ok(1)
}
