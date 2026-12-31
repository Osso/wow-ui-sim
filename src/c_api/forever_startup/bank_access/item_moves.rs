//! Bank item moves over the shared inventory. Placement order is INFERRED (R88h153).

use super::{item_allowed_in_bank, usable};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_data_profile::item_detail_table::item_details;
use sim_inventory::{ACCOUNT_BANK_TYPE, CARRIED_BAG_IDS, CHARACTER_BANK_TYPE};
use std::collections::BTreeSet;
use {
    super::read_bank_type,
    crate::c_api::item_location::read_numeric_item_slot,
    crate::c_api::item_spell::item_equip::{identity_at, is_refundable},
    crate::lua_api::methods::borrow_state,
    crate::lua_bridge::{stack_val, table_set_rust_fn_static},
    rilua::Val,
    rilua::vm::{gc::arena::GcRef, table::Table},
};

const TRADEGOODS_ITEM_CLASS: u8 = 7; // ItemConstantsDocumentation: Enum.ItemClass.Tradegoods.

type BagSlot = (i32, i32);

pub(super) fn register(state: &mut LuaState, bank: GcRef<Table>) -> LuaResult<()> {
    let item = crate::c_api::ensure_namespace(state, "C_Item")?;
    table_set_rust_fn_static(state, item, "CanBeRefunded", can_be_refunded)?;
    table_set_rust_fn_static(state, bank, "AutoDepositItemsIntoBank", auto_deposit)
}

fn can_be_refunded(state: &mut LuaState) -> LuaResult<u32> {
    let location = stack_val(state, 1);
    let slot = read_numeric_item_slot(state, location);
    let refundable = {
        let sim = borrow_state(state)?;
        slot.and_then(|slot| identity_at(&sim, slot))
            .and_then(|id| sim.item_equip.inputs.get(&id))
            .is_some_and(is_refundable)
    };
    state.push(Val::Bool(refundable));
    Ok(1)
}

fn auto_deposit(state: &mut LuaState) -> LuaResult<u32> {
    let bank = read_bank_type(stack_val(state, 1))?;
    let include_reagents =
        super::super::read_current_cvar(state, "bankAutoDepositReagents")?.as_deref() == Some("1");
    let mut sim = borrow_state_mut(state)?;
    let changed = deposit_all(&mut sim, bank, include_reagents);
    drop(sim);
    publish_bags(state, changed)?;
    Ok(0)
}

pub(crate) fn use_container_slot(
    state: &mut LuaState,
    source: BagSlot,
    target_bank: Option<i32>,
) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let source_bank = purchased_bank_type(&sim, source.0);
    // INFERRED: the Camelot bag window sends a bank type also while the bank is closed
    // (BankPanel stays shown in the hidden BankFrame), so only an open bank takes the item.
    let open_bank =
        target_bank.filter(|bank| sim.forever_startup.viewable_bank_types.contains(bank));
    let Some(bank) = source_bank.or(open_bank) else {
        return Ok(false);
    };
    let destination = if !usable(&sim.forever_startup, bank) {
        None
    } else if source_bank.is_some() {
        withdraw_stack(&mut sim, source)
    } else {
        deposit_stack(&mut sim, source, bank)
    };
    drop(sim);
    if let Some(destination) = destination {
        publish_bags(state, BTreeSet::from([source.0, destination]))?;
    }
    Ok(true)
}

fn publish_bags(state: &mut LuaState, bags: BTreeSet<i32>) -> LuaResult<()> {
    crate::c_api::new_items::publish_bag_receipts(state, bags)?;
    Ok(())
}

fn purchased_bank_type(sim: &SimState, bag: i32) -> Option<i32> {
    [CHARACTER_BANK_TYPE, ACCOUNT_BANK_TYPE]
        .into_iter()
        .find(|&bank| purchased_tabs(sim, bank).any(|tab| tab == bag))
}

fn purchased_tabs(sim: &SimState, bank: i32) -> impl Iterator<Item = i32> + '_ {
    sim.forever_startup
        .purchased_bank_tabs
        .get(&bank)
        .into_iter()
        .flatten()
        .filter_map(|tab| i32::try_from(tab.id).ok())
}

fn withdraw_stack(sim: &mut SimState, source: BagSlot) -> Option<i32> {
    let item = sim.bag_items.get(&source)?.clone();
    let bag = sim.inventory_mut().receive_bag_item(item)?;
    sim.inventory_mut().remove_bag_item(source);
    Some(bag)
}

fn vacant_bank_slot(sim: &SimState, bank: i32) -> Option<BagSlot> {
    purchased_tabs(sim, bank)
        .flat_map(|bag| (1..=sim.inventory().bag_num_slots(bag)).map(move |slot| (bag, slot)))
        .find(|slot| !sim.bag_items.contains_key(slot))
}

fn deposit_stack(sim: &mut SimState, source: BagSlot, bank: i32) -> Option<i32> {
    if !CARRIED_BAG_IDS.contains(&source.0) {
        return None;
    }
    let item = sim.bag_items.get(&source)?;
    if !item_allowed_in_bank(sim, bank, item.item_id) {
        return None;
    }
    let destination = vacant_bank_slot(sim, bank)?;
    let item = sim.inventory_mut().remove_bag_item(source)?;
    if bank == ACCOUNT_BANK_TYPE {
        if let Some(record) = item
            .owned_identity
            .and_then(|id| sim.item_equip.inputs.get_mut(&id))
        {
            record.refund_timer_delta = None;
        }
    }
    sim.inventory_mut().insert_new_bag_item(destination, item);
    Some(destination.0)
}

fn deposit_all(sim: &mut SimState, bank: i32, include_reagents: bool) -> BTreeSet<i32> {
    let mut changed = BTreeSet::new();
    let supported = sim
        .forever_startup
        .bank_access
        .get(&bank)
        .is_some_and(|access| access.auto_deposit);
    if !supported || !usable(&sim.forever_startup, bank) {
        return changed;
    }
    let sources: BTreeSet<_> = sim
        .bag_items
        .iter()
        .filter_map(|(&slot, item)| {
            (CARRIED_BAG_IDS.contains(&slot.0)
                && bulk_eligible(sim, bank, item.item_id, include_reagents))
            .then_some(slot)
        })
        .collect();
    for source in sources {
        if let Some(destination) = deposit_stack(sim, source, bank) {
            changed.extend([source.0, destination]);
        }
    }
    changed
}

fn bulk_eligible(sim: &SimState, bank: i32, id: u32, include_reagents: bool) -> bool {
    let Some(item) = sim.item_info(id) else {
        return false;
    };
    if bank == ACCOUNT_BANK_TYPE {
        let account_bound = item_details(id).binds_to_account();
        let reagent = item.item_class == Some(TRADEGOODS_ITEM_CLASS) || recipe_uses_item(id);
        return account_bound || (include_reagents && reagent);
    }
    bank == CHARACTER_BANK_TYPE
}

fn recipe_uses_item(id: u32) -> bool {
    use crate::lua_api::globals::profession_data::BLACKSMITHING_RECIPES;
    BLACKSMITHING_RECIPES
        .iter()
        .flat_map(|recipe| &recipe.reagents)
        .any(|reagent| reagent.item_id == id)
}
