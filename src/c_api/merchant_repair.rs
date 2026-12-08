//! Local repair-all settlement. R88h153 did not establish the native pricing inputs.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// Supplied pricing keys; their native derivation is UNKNOWN (R88h214).
#[derive(Clone, Copy, Debug)]
pub struct RepairItemKeys {
    pub cost: u32,
    pub stored_cost: u32,
    pub quality: u32,
}

#[derive(Clone, Debug, Default)]
pub struct RepairCostRow {
    pub weapon: [f32; 22],
    pub armor: [f32; 9],
}

/// Supplied result of the resolved merchant/player discount predicate.
#[derive(Clone, Copy, Debug)]
pub enum RepairDiscount {
    FactionTier(u8),
    RaceFlag,
}

#[derive(Clone, Debug, Default)]
pub struct RepairPricing {
    pub item_keys: std::collections::HashMap<u32, RepairItemKeys>,
    pub costs: std::collections::HashMap<u32, RepairCostRow>,
    pub quality: std::collections::HashMap<u32, f32>,
    pub discount: Option<RepairDiscount>,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetRepairAllCost", quote_repair_all)?;
    LuaApiMut::register_function(lua, "RepairAllItems", repair_all)
}

fn quote_repair_all(state: &mut LuaState) -> LuaResult<u32> {
    let cost = repair_quote(&*borrow_state(state)?);
    state.push(Val::Num(cost.unwrap_or_default() as f64));
    if let Some(cost) = cost {
        state.push(Val::Bool(cost > 0));
        return Ok(2);
    }
    Ok(1)
}

fn repair_quote(sim: &SimState) -> Option<i64> {
    if !sim.merchant_frame_open || !sim.merchant_repair_capable {
        return None;
    }
    let equipped = sim
        .equipped_item_durability
        .iter()
        .filter_map(|(slot, &durability)| {
            sim.player
                .equipped_items
                .get(slot)
                .map(|item| (item.item_id, durability))
        });
    let bagged = sim.bag_items.iter().filter_map(|(&(bag, _), item)| {
        if !(0..=5).contains(&bag) {
            return None;
        }
        item.durability.map(|durability| (item.item_id, durability))
    });
    Some(equipped.chain(bagged).fold(0i64, |cost, (id, durability)| {
        cost.saturating_add(price_damage(sim, id, durability))
    }))
}

/// The individual owned-bag quote uses the same damage price as repair settlement.
pub(crate) fn bag_repair_quote(sim: &SimState, slot: (i32, i32)) -> Option<i64> {
    if !sim.merchant_frame_open || !sim.merchant_repair_capable || !(0..=5).contains(&slot.0) {
        return None;
    }
    let item = sim.bag_items.get(&slot)?;
    Some(price_damage(sim, item.item_id, item.durability?))
}

/// R88h214: equipped and bag tooltip quotes price the selected owned item.
#[cfg(feature = "client-retail")]
pub(crate) fn equipped_repair_quote(sim: &SimState, slot: i32) -> Option<i64> {
    if !sim.merchant_frame_open || !sim.merchant_repair_capable {
        return None;
    }
    let item = sim.player.equipped_items.get(&slot)?;
    let durability = *sim.equipped_item_durability.get(&slot)?;
    Some(price_damage(sim, item.item_id, durability))
}

fn price_damage(sim: &SimState, id: u32, (current, maximum): (u32, u32)) -> i64 {
    let lost = maximum.saturating_sub(current);
    if lost == 0 {
        return 0;
    }
    // INFERRED (R88h153): price the lost fraction of durability at vendor value.
    let value = sim
        .item_info(id)
        .map_or(0, |item| u64::from(item.sell_price));
    (value * u64::from(lost)).div_ceil(u64::from(maximum)) as i64
}

fn repair_all(state: &mut LuaState) -> LuaResult<u32> {
    let guild_funded = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    if guild_funded || !pay_and_restore(&mut *borrow_state_mut(state)?) {
        return Ok(0);
    }
    dispatch_event_now(state, "UPDATE_INVENTORY_DURABILITY", &[])?;
    dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    dispatch_event_now(state, "MERCHANT_UPDATE", &[])?;
    Ok(0)
}

fn pay_and_restore(sim: &mut SimState) -> bool {
    let Some(cost) = repair_quote(sim).filter(|&cost| cost > 0 && sim.player.money >= cost) else {
        return false;
    };
    sim.player.money -= cost;
    for (slot, (current, maximum)) in &mut sim.equipped_item_durability {
        if sim.player.equipped_items.contains_key(slot) {
            *current = *maximum;
        }
    }
    for (&(bag, _), item) in &mut sim.bag_items {
        if (0..=5).contains(&bag) {
            if let Some((current, maximum)) = &mut item.durability {
                *current = *maximum;
            }
        }
    }
    true
}

/// An active repair cursor consumes the click even if the item cannot be repaired.
pub(crate) fn repair_bag_click(state: &mut LuaState, slot: (i32, i32)) -> LuaResult<bool> {
    use crate::lua_api::globals::real::cursor_presentation::REPAIR;
    let repaired = {
        let mut sim = borrow_state_mut(state)?;
        if sim.cursor_storage.presentation_base != REPAIR {
            return Ok(false);
        }
        pay_and_restore_bag_item(&mut sim, slot)
    };
    if repaired {
        dispatch_event_now(state, "BAG_UPDATE", &[Val::Num(f64::from(slot.0))])?;
        dispatch_event_now(state, "BAG_UPDATE_DELAYED", &[])?;
        dispatch_event_now(state, "UPDATE_INVENTORY_DURABILITY", &[])?;
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
        dispatch_event_now(state, "MERCHANT_UPDATE", &[])?;
    }
    Ok(true)
}

fn pay_and_restore_bag_item(sim: &mut SimState, slot: (i32, i32)) -> bool {
    let Some(cost) =
        bag_repair_quote(sim, slot).filter(|&cost| cost > 0 && sim.player.money >= cost)
    else {
        return false;
    };
    sim.player.money -= cost;
    if let Some(item) = sim.bag_items.get_mut(&slot) {
        if let Some((current, maximum)) = &mut item.durability {
            *current = *maximum;
        }
    }
    true
}
