//! Inventory / interaction probe globals.
//!
//! Migrates 6 entries off `GLOBAL_FALSE_STUBS` onto real Rust impls:
//!
//! - `IsInventoryItemLocked(slot)` — cursor is carrying that equipped slot.
//! - `IsEquippableItem(itemId)`    — `equippable_items.contains(id)`.
//! - `IsConsumableItem(itemId)`    — `consumable_items.contains(id)`.
//! - `CanLootUnit(unit)`           — `unit is dead AND is_enemy`.
//! - `CanMerchant()`               — `SimState.merchant_frame_open`.
//! - `CanInspect(unit, showError?)` — unit resolves to a player-like entity.
//! - `NotifyInspect(unit)`         — signal `INSPECT_READY` with the unit's
//!                                   GUID at the next timer boundary.
//! - `GetInventoryItemID/Link/Texture/Quality/Count` — player equipment
//!   queries plus bag-slot texture fallbacks.

use super::missing_surface::item_link_for_id;
use crate::c_api::item_spell::{c_item_is_consumable_item, c_item_is_equippable_item};
use crate::event::{Event, EventArg};
use crate::items;
use crate::lua_api::SimState;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state_types::CursorInfo;
use crate::lua_api::timer_layout::defer_rust_event;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const FIRST_EQUIPMENT_SLOT_ID: i32 = 1;
use sim_inventory::{LAST_PROFESSION_SLOT_ID, is_named_bag_slot};
const DURABILITY_ALERT_SLOT_IDS: [i32; 11] = [1, 3, 5, 6, 7, 8, 9, 10, 16, 17, 18];
const DURABILITY_WARNING_STATUS: i32 = 1;
const DURABILITY_BROKEN_STATUS: i32 = 2;

pub(crate) fn is_equipment_slot(slot: i32) -> bool {
    (FIRST_EQUIPMENT_SLOT_ID..=LAST_PROFESSION_SLOT_ID).contains(&slot)
}

fn stack_i32(state: &mut LuaState, index: i32) -> Option<i32> {
    match stack_val(state, index) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    }
}

/// `IsInventoryItemLocked(slot)` includes modeled item locks and equipment drags.
fn is_inventory_item_locked(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = stack_i32(state, 1) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let locked = {
        let st = borrow_state(state)?;
        matches!(
            &st.cursor_item,
            Some(CursorInfo::Item {
                origin: crate::lua_api::state_types::CursorItemOrigin::Equipped { slot: s },
                ..
            }) if *s == slot,
        ) || st
            .keystone
            .is_locked(crate::c_api::c_challenge_mode::KeystoneLocation::Equipment(
                slot,
            ))
    };
    state.push(Val::Bool(locked));
    Ok(1)
}

/// `CanLootUnit(unit)` — true when the unit is dead and is an enemy.
/// Sim only models combat-relevant loot windows on current_target.
fn can_loot_unit(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let can = {
        let st = borrow_state(state)?;
        match unit.as_str() {
            "target" => st
                .current_target
                .as_ref()
                .is_some_and(|t| t.health <= 0 && t.is_enemy),
            "focus" => st
                .current_focus
                .as_ref()
                .is_some_and(|t| t.health <= 0 && t.is_enemy),
            _ => false,
        }
    };
    state.push(Val::Bool(can));
    Ok(1)
}

/// `CanMerchant()` — true when a merchant frame is open.
fn can_merchant(state: &mut LuaState) -> LuaResult<u32> {
    let b = borrow_state(state)?.merchant_frame_open;
    state.push(Val::Bool(b));
    Ok(1)
}

/// `CanInspect(unit, showError?)` — true for player-like units (player,
/// party members, friendly targets that are players).
fn can_inspect(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let can = {
        let st = borrow_state(state)?;
        can_inspect_unit(&st, &unit)
    };
    state.push(Val::Bool(can));
    Ok(1)
}

fn notify_inspect(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    #[cfg(feature = "client-retail")]
    {
        let mut sim = borrow_state_mut(state)?;
        sim.inspect_specialization_cache = None;
        sim.scenario_observations.inspect_talent_loadout = Default::default();
    }
    let guid = {
        let st = borrow_state(state)?;
        if !can_inspect_unit(&st, &unit) {
            return Ok(0);
        }
        existing_guid_for_unit(&st, &unit).unwrap_or_default()
    };
    if guid.is_empty() {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    {
        sim.inspect_honor.selected_guid = Some(guid.clone());
    }
    #[cfg(feature = "client-mists")]
    {
        sim.pvp_ratings.selected_guid = Some(guid.clone());
    }
    sim.events.push(Event {
        name: "INSPECT_READY".to_string(),
        args: vec![EventArg::String(guid)],
    });
    drop(sim);
    defer_rust_event(state, deliver_inspect_ready, "INSPECT_READY")?;
    Ok(0)
}

/// Signal the queued `INSPECT_READY` replies at the next timer boundary; the
/// native reply is asynchronous and nothing else drains the event queue.
fn deliver_inspect_ready(state: &mut LuaState) -> LuaResult<u32> {
    let mut replies = Vec::new();
    {
        let mut sim = borrow_state_mut(state)?;
        let queued = sim.events.drain();
        for event in queued {
            match (event.name.as_str(), event.args.first()) {
                ("INSPECT_READY", Some(EventArg::String(guid))) => replies.push(guid.clone()),
                _ => sim.events.push(event),
            }
        }
    }
    for guid in replies {
        let guid = create_string(state, &guid);
        dispatch_event_now(state, "INSPECT_READY", &[guid])?;
    }
    Ok(0)
}

fn can_inspect_unit(st: &SimState, unit: &str) -> bool {
    match unit {
        "player" | "pet" | "vehicle" => true,
        "target" => st
            .current_target
            .as_ref()
            .is_some_and(|target| target.is_player),
        "focus" => st
            .current_focus
            .as_ref()
            .is_some_and(|target| target.is_player),
        other => crate::lua_api::globals::unit_api::parse_party_index(other)
            .is_some_and(|idx| st.party_group_active && idx < st.party_members.len()),
    }
}

pub(super) fn player_equipped_item_id(state: &mut LuaState, unit: &str, slot: i32) -> Option<u32> {
    if unit != "player" {
        return None;
    }
    let sim = borrow_state(state).ok()?;
    let bag = sim
        .bag_info
        .values()
        .find(|bag| bag.inventory_slot == Some(slot));
    let is_equipment_slot = is_equipment_slot(slot)
        || is_named_bag_slot(slot)
        || crate::c_api::world_loot_object::is_equippable_spell_slot(slot);
    if !is_equipment_slot && bag.is_none() {
        return None;
    }
    sim.player
        .equipped_items
        .get(&slot)
        .map(|item| item.item_id)
        .or_else(|| bag.and_then(|bag| bag.item_id))
}

fn fallback_icon_for_slot(slot: i32) -> f64 {
    match slot {
        2 => 133311.0,       // Necklace
        11 | 12 => 133358.0, // Ring
        13 | 14 => 338783.0, // Trinket
        _ => 134400.0,       // Question mark fallback
    }
}

fn inventory_item_texture_for_slot(slot: i32, item_id: u32) -> f64 {
    items::get_item(item_id)
        .map(|item| {
            if item.icon_file_data_id == 0 {
                fallback_icon_for_slot(slot)
            } else {
                item.icon_file_data_id as f64
            }
        })
        .unwrap_or_else(|| fallback_icon_for_slot(slot))
}

fn get_inventory_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let Some(slot) = stack_i32(state, 2) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    match player_equipped_item_id(state, &unit, slot) {
        Some(item_id) => state.push(Val::Num(item_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_inventory_item_texture(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let Some(slot) = stack_i32(state, 2) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    if unit != "player" {
        state.push(Val::Nil);
        return Ok(1);
    }
    if let Some(item_id) = player_equipped_item_id(state, &unit, slot) {
        state.push(Val::Num(inventory_item_texture_for_slot(slot, item_id)));
        return Ok(1);
    }
    if is_named_bag_slot(slot) {
        let texture =
            crate::lua_api::methods::create_string(state, "Interface\\Icons\\INV_Misc_Bag_08");
        state.push(texture);
        return Ok(1);
    }
    state.push(Val::Nil);
    Ok(1)
}

fn get_inventory_item_link(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let Some(slot) = stack_i32(state, 2) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let Some(item_id) = player_equipped_item_id(state, &unit, slot) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let captured = borrow_state(state)?
        .bag_info
        .values()
        .find(|bag| bag.inventory_slot == Some(slot) && bag.item_id == Some(item_id))
        .and_then(|bag| bag.hyperlink.clone());
    match captured.or_else(|| item_link_for_id(item_id)) {
        Some(link) => {
            let link = crate::lua_api::methods::create_string(state, &link);
            state.push(link);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn get_inventory_item_broken(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let Some(slot) = stack_i32(state, 2) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let durability = equipped_item_durability(state, slot)?;
    let broken = player_equipped_item_id(state, &unit, slot).is_some()
        && durability.is_some_and(|(current, _)| current == 0);
    state.push(Val::Bool(broken));
    Ok(1)
}

fn get_inventory_item_durability(state: &mut LuaState) -> LuaResult<u32> {
    let slot = stack_i32(state, 1)
        .filter(|&slot| player_equipped_item_id(state, "player", slot).is_some());
    let Some(slot) = slot else {
        return Ok(push_missing_inventory_durability(state));
    };
    let (current, maximum) = equipped_item_durability(state, slot)?.unwrap_or((100, 100));
    if cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    )) && maximum == 0
    {
        return Ok(0);
    }
    state.push(Val::Num(f64::from(current)));
    state.push(Val::Num(f64::from(maximum)));
    Ok(2)
}

fn push_missing_inventory_durability(state: &mut LuaState) -> u32 {
    // VERIFIED R88h247 (Retail) and R88h222 (Forever): missing pair returns no values.
    if cfg!(any(
        feature = "client-retail",
        feature = "client-wowforever"
    )) {
        return 0;
    }
    state.push(Val::Nil);
    1
}

fn equipped_item_durability(state: &mut LuaState, slot: i32) -> LuaResult<Option<(u32, u32)>> {
    Ok(borrow_state(state)?
        .equipped_item_durability
        .get(&slot)
        .copied())
}

fn get_inventory_alert_status(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = stack_i32(state, 1).filter(|index| (1..=11).contains(index)) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let slot = DURABILITY_ALERT_SLOT_IDS[(index - 1) as usize];
    let status = {
        let sim = borrow_state(state)?;
        inventory_alert_status(&sim, slot)
    };
    // VERIFIED (R88h222): the Forever getter returns one number for a stored alert slot.
    let value = match status {
        Some(status) => Val::Num(f64::from(status)),
        None if cfg!(feature = "client-wowforever") => Val::Num(0.0),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

fn inventory_alert_status(state: &SimState, slot: i32) -> Option<i32> {
    if !state.player.equipped_items.contains_key(&slot) {
        return None;
    }
    let (current, maximum) = state
        .equipped_item_durability
        .get(&slot)
        .copied()
        .unwrap_or((100, 100));
    if current == 0 {
        Some(DURABILITY_BROKEN_STATUS)
    } else if current < maximum {
        Some(DURABILITY_WARNING_STATUS)
    } else {
        None
    }
}

fn get_inventory_item_equipped_unusable(state: &mut LuaState) -> LuaResult<u32> {
    let _unit = Option::<String>::from_stack(state, 1)?;
    let _slot = stack_i32(state, 2);
    state.push(Val::Bool(false));
    Ok(1)
}

fn get_inventory_item_quality(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let Some(slot) = stack_i32(state, 2) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let Some(item_id) = player_equipped_item_id(state, &unit, slot) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let quality = items::get_item(item_id)
        .map(|item| item.quality as f64)
        .unwrap_or(0.0);
    state.push(Val::Num(quality));
    Ok(1)
}

fn get_inventory_item_count(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let Some(slot) = stack_i32(state, 2) else {
        state.push(Val::Num(0.0));
        return Ok(1);
    };
    let count = player_equipped_item_id(state, &unit, slot)
        .map(|_| 1.0)
        .unwrap_or(0.0);
    state.push(Val::Num(count));
    Ok(1)
}

fn register_inspect(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "NotifyInspect", notify_inspect)?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    super::real::inspect_honor::register(lua)?;
    #[cfg(feature = "client-mists")]
    super::real::mists_inspect_pvp::register(lua)?;
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsInventoryItemLocked", is_inventory_item_locked)?;
    if crate::client_profile::ACTIVE.has_legacy_item_globals() {
        LuaApiMut::register_function(lua, "IsEquippableItem", c_item_is_equippable_item)?;
        LuaApiMut::register_function(lua, "IsConsumableItem", c_item_is_consumable_item)?;
    }
    LuaApiMut::register_function(lua, "CanLootUnit", can_loot_unit)?;
    LuaApiMut::register_function(lua, "CanMerchant", can_merchant)?;
    LuaApiMut::register_function(lua, "CanInspect", can_inspect)?;
    register_inspect(lua)?;
    LuaApiMut::register_function(lua, "GetInventoryItemID", get_inventory_item_id)?;
    LuaApiMut::register_function(lua, "GetInventoryItemTexture", get_inventory_item_texture)?;
    LuaApiMut::register_function(lua, "GetInventoryItemLink", get_inventory_item_link)?;
    LuaApiMut::register_function(lua, "GetInventoryItemBroken", get_inventory_item_broken)?;
    LuaApiMut::register_function(
        lua,
        "GetInventoryItemDurability",
        get_inventory_item_durability,
    )?;
    LuaApiMut::register_function(lua, "GetInventoryAlertStatus", get_inventory_alert_status)?;
    LuaApiMut::register_function(
        lua,
        "GetInventoryItemEquippedUnusable",
        get_inventory_item_equipped_unusable,
    )?;
    LuaApiMut::register_function(lua, "GetInventoryItemQuality", get_inventory_item_quality)?;
    LuaApiMut::register_function(lua, "GetInventoryItemCount", get_inventory_item_count)?;
    Ok(())
}
