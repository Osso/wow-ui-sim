//! Active loot transactions and group-loot roll durations.
use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::LootSlot;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        ACTIVE,
        ClientProfile::WowForever | ClientProfile::Retail | ClientProfile::Ptr
    ) {
        return Ok(());
    }
    // Forever LootDocumentation.lua:11–23.
    let ns = ensure_namespace(state, "C_Loot")?;
    table_set_rust_fn_static(state, ns, "GetLootRollDuration", roll_duration)?;
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        table_set_rust_fn_static(state, ns, "IsLegacyLootModeEnabled", legacy_loot_mode)?;
    }
    if ACTIVE != ClientProfile::WowForever {
        return Ok(());
    }
    // Forever LootFrameDocumentation.lua:11.
    let frame = ensure_namespace(state, "C_LootFrame")?;
    table_set_rust_fn_static(state, frame, "TryAutoLoot", try_auto_loot)
}

fn legacy_loot_mode(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.legacy_loot_mode;
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        builder.set_function("SetLegacyLootMode", set_legacy_loot_mode)
    } else {
        Ok(builder)
    }
}

fn set_legacy_loot_mode(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.legacy_loot_mode = enabled;
    Ok(0)
}

fn try_auto_loot(state: &mut LuaState) -> LuaResult<u32> {
    let slots = {
        let sim = borrow_state(state)?;
        if !sim.loot_frame_open {
            return Ok(0);
        }
        (0..sim.loot_slots.len())
            .filter(|&index| matches!(sim.loot_slot_at(index), Some(LootSlot::Item(_))))
            .collect::<Vec<_>>()
    };
    for index in slots {
        claim_slot(state, index)?;
    }
    let exhausted = !borrow_state(state)?.loot_frame_open;
    if exhausted {
        dispatch_event_now(state, "LOOT_CLOSED", &[])?;
    }
    Ok(0)
}

pub(crate) fn claim_slot(state: &mut LuaState, index: usize) -> LuaResult<()> {
    let bag = {
        let mut sim = borrow_state_mut(state)?;
        let Some(slot) = sim.loot_slot_at(index).cloned() else {
            return Ok(());
        };
        let bag = if let LootSlot::Item(item) = slot {
            let Some(bag) = sim.receive_bag_item(item) else {
                return Ok(());
            };
            Some(bag)
        } else {
            None
        };
        sim.clear_loot_slot(index);
        bag
    };
    dispatch_event_now(state, "LOOT_SLOT_CLEARED", &[Val::Num((index + 1) as f64)])?;
    if let Some(bag) = bag {
        super::new_items::publish_bag_receipt(state, bag)?;
    }
    Ok(())
}

fn roll_duration(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    // INFERRED: refresh keeps the original timer maximum, not its current value.
    let duration = borrow_state(state)?
        .world
        .loot_rolls
        .get(&id)
        .map(|roll| roll.roll_time);
    state.push(duration.map_or(Val::Nil, Val::Num));
    Ok(1)
}
