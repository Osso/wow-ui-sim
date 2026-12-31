//! Active loot transactions and group-loot roll durations.
use crate::c_api::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::group_loot;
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
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(state, ns, "IsLegacyLootModeEnabled", legacy_loot_mode)?;
    }
    if ACTIVE != ClientProfile::WowForever {
        return Ok(());
    }
    // Forever LootFrameDocumentation.lua:11.
    let frame = ensure_namespace(state, "C_LootFrame")?;
    table_set_rust_fn_static(state, frame, "TryAutoLoot", try_auto_loot)?;
    #[cfg(feature = "client-wowforever")]
    register_gamepad_auto_loot(state)?;
    Ok(())
}

#[cfg(feature = "client-wowforever")]
fn register_gamepad_auto_loot(state: &mut LuaState) -> LuaResult<()> {
    let auto_loot = ensure_namespace(state, "C_AutoLoot")?;
    table_set_rust_fn_static(
        state,
        auto_loot,
        "SetUseAutoLootToggle",
        set_gamepad_auto_loot,
    )
}

#[cfg(feature = "client-wowforever")]
fn set_gamepad_auto_loot(state: &mut LuaState) -> LuaResult<u32> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    let Val::Bool(value) = value else {
        return Err(rilua::runtime_error(
            "C_AutoLoot.SetUseAutoLootToggle: expected Boolean",
        ));
    };
    borrow_state_mut(state)?
        .world_loot_objects
        .gamepad_auto_loot = Some(value);
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
pub(super) fn auto_loot_interaction(state: &mut LuaState) -> LuaResult<()> {
    if resolve_auto_loot(state)? {
        try_auto_loot(state)?;
    }
    Ok(())
}

// R88h245: the explicit gamepad byte wins; the physical modifier inverts the base.
#[cfg(feature = "client-wowforever")]
fn resolve_auto_loot(state: &mut LuaState) -> LuaResult<bool> {
    use crate::lua_api::methods::{call_function_state, create_string};
    use sim_input::InputInterfaceStyle;
    let base = {
        let sim = borrow_state(state)?;
        if sim.input_interface_style == InputInterfaceStyle::Gamepad
            && let Some(choice) = sim.world_loot_objects.gamepad_auto_loot
        {
            return Ok(choice);
        }
        sim.cvars.get("autoLootDefault").as_deref() == Some("1")
    };
    let query = super::global_val(state, "IsModifiedClick");
    let action = create_string(state, "AUTOLOOTTOGGLE");
    let modified = call_function_state(state, query, &[action])?;
    Ok(base ^ matches!(modified, Val::Bool(true)))
}

fn legacy_loot_mode(state: &mut LuaState) -> LuaResult<u32> {
    let enabled = borrow_state(state)?.legacy_loot_mode;
    state.push(Val::Bool(enabled));
    Ok(1)
}

pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    if ACTIVE.shares_retail_12_api() {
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

pub(crate) fn try_auto_loot(state: &mut LuaState) -> LuaResult<u32> {
    let slots = {
        let sim = borrow_state(state)?;
        if !sim.loot_frame_open {
            return Ok(0);
        }
        (0..sim.loot_slots.len())
            .filter(|&index| is_auto_lootable(sim.loot_slot_at(index)))
            .filter(|&index| !group_loot::is_master_loot(&sim, index))
            .collect::<Vec<_>>()
    };
    for index in slots {
        group_loot::request_slot(state, index)?;
    }
    let exhausted = !borrow_state(state)?.loot_frame_open;
    if exhausted {
        dispatch_event_now(state, "LOOT_CLOSED", &[])?;
    }
    Ok(0)
}

fn is_auto_lootable(slot: Option<&LootSlot>) -> bool {
    matches!(slot, Some(LootSlot::Item(_) | LootSlot::Coin { .. }))
}

pub(crate) fn claim_slot(state: &mut LuaState, index: usize) -> LuaResult<()> {
    let (bag, coins) = {
        let mut sim = borrow_state_mut(state)?;
        let Some(slot) = sim.loot_slot_at(index).cloned() else {
            return Ok(());
        };
        let mut received = (None, false);
        match slot {
            LootSlot::Item(item) => {
                let Some(bag) = sim.inventory_mut().receive_bag_item(item) else {
                    return Ok(());
                };
                received.0 = Some(bag);
            }
            LootSlot::Coin { copper } => {
                sim.player.money += copper as i64;
                received.1 = true;
            }
            LootSlot::Currency { .. } => {}
        }
        sim.clear_loot_slot(index);
        received
    };
    dispatch_event_now(state, "LOOT_SLOT_CLEARED", &[Val::Num((index + 1) as f64)])?;
    if coins {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    if let Some(bag) = bag {
        super::new_items::publish_bag_receipt(state, bag)?;
    }
    Ok(())
}

/// Another player receives the content of the slot.
pub(crate) fn give_slot_away(state: &mut LuaState, index: usize) -> LuaResult<()> {
    borrow_state_mut(state)?.clear_loot_slot(index);
    dispatch_event_now(state, "LOOT_SLOT_CLEARED", &[Val::Num((index + 1) as f64)])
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
