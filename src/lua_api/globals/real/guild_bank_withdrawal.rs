//! INFERRED: Retail right-click guild-bank withdrawal stores an owned item in a
//! general-purpose player bag and consumes one permitted withdrawal.
use crate::c_api::cursor_hold;
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn auto_store_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
    let tab = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(index) = usize::try_from(tab).ok().and_then(|tab| tab.checked_sub(1)) else {
        return Ok(0);
    };
    let bag = withdraw_item(&mut sim, index, (tab, slot));
    drop(sim);
    if let Some(bag) = bag {
        use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
        dispatch_event_now(state, "GUILDBANKBAGSLOTS_CHANGED", &[])?;
        crate::c_api::new_items::publish_bag_receipt(state, bag)?;
    }
    Ok(0)
}

fn withdraw_item(sim: &mut SimState, index: usize, source: (i32, i32)) -> Option<i32> {
    if !can_withdraw(sim, index) {
        return None;
    }
    let item = sim.guild_bank_items.get(&source)?.clone();
    let bag = sim.inventory_mut().receive_bag_item(item)?;
    sim.guild_bank_items.remove(&source);
    consume_withdrawal(sim, index);
    Some(bag)
}

fn can_withdraw(sim: &SimState, index: usize) -> bool {
    sim.guild_bank_tabs
        .get(index)
        .is_some_and(|tab| tab.is_viewable && tab.remaining_withdrawals != 0)
}

fn consume_withdrawal(sim: &mut SimState, index: usize) {
    let tab = &mut sim.guild_bank_tabs[index];
    if tab.remaining_withdrawals > 0 {
        tab.remaining_withdrawals -= 1;
    }
}

pub(crate) fn split_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
    use crate::lua_api::state::CursorItemOrigin;
    let tab = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let count = i32::from_stack(state, 3)?;
    let item = split_stack(&mut *borrow_state_mut(state)?, (tab, slot), count);
    if let Some(item) = item {
        super::cursor_model::place_detached_item(
            state,
            item,
            CursorItemOrigin::GuildBank { tab, slot },
        )?;
        super::cursor_model::legacy_changed(state);
        dispatch_event_now(state, "GUILDBANKBAGSLOTS_CHANGED", &[])?;
    }
    Ok(0)
}

fn split_stack(
    sim: &mut SimState,
    source: (i32, i32),
    count: i32,
) -> Option<sim_inventory::BagItem> {
    let index = usize::try_from(source.0).ok()?.checked_sub(1)?;
    const MAX_TABS: usize = 8;
    const LAST_SLOT: i32 = 98;
    let valid_slot = index < MAX_TABS && (1..=LAST_SLOT).contains(&source.1);
    if !valid_slot || !sim.guild_bank_frame_open || sim.cursor_item.is_some() {
        return None;
    }
    if !can_withdraw(sim, index) {
        return None;
    }
    let item = sim.guild_bank_items.get_mut(&source)?;
    // The simulator settles a partial stack. R88h171's native limit comes
    // from ItemSparse, not from this live stack count.
    if count <= 0 || count >= item.stack_count {
        return None;
    }
    item.stack_count -= count;
    let split = sim_inventory::BagItem {
        stack_count: count,
        owned_identity: None,
        ..item.clone()
    };
    consume_withdrawal(sim, index);
    Some(split)
}

pub(crate) fn deposit_cursor_item(state: &mut LuaState) -> LuaResult<()> {
    let tab = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let deposited = deposit_stack(&mut *borrow_state_mut(state)?, (tab, slot));
    if let Some(source) = deposited {
        use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
        super::cursor_model::clear_and_announce(state)?;
        cursor_hold::publish_source(state, source)?;
        dispatch_event_now(state, "GUILDBANKBAGSLOTS_CHANGED", &[])?;
    }
    Ok(())
}

/// Returns the inventory slot that the item left, if any.
fn deposit_stack(sim: &mut SimState, destination: (i32, i32)) -> Option<Option<ItemSlot>> {
    use crate::lua_api::state::{CursorInfo, CursorItemOrigin};
    if !can_deposit_at(sim, destination) {
        return None;
    }
    let from_bags = matches!(
        sim.cursor_item,
        Some(CursorInfo::Item {
            origin: CursorItemOrigin::Bag { .. },
            ..
        })
    );
    if !from_bags {
        return None;
    }
    let (item, source) = cursor_hold::hand_over_held_item(sim)?;
    sim.guild_bank_items.insert(destination, item);
    Some(source)
}

fn can_deposit_at(sim: &SimState, destination: (i32, i32)) -> bool {
    // Blizzard_GuildBankUI.lua displays 98 slots per tab.
    const LAST_SLOT: i32 = 98;
    let (tab, slot) = destination;
    let Some(index) = usize::try_from(tab).ok().and_then(|tab| tab.checked_sub(1)) else {
        return false;
    };
    let permitted = sim
        .guild_bank_tabs
        .get(index)
        .is_some_and(|tab| tab.is_viewable && tab.can_deposit);
    sim.guild_bank_frame_open
        && permitted
        && (1..=LAST_SLOT).contains(&slot)
        && !sim.guild_bank_items.contains_key(&destination)
}
