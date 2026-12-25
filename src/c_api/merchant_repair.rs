//! Repair quotes and settlement. The formula is VERIFIED (answer 130) for Retail 70688 and
//! Mists 70631, and INFERRED for the other clients.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_data_profile::repair_costs::{REPAIR_COSTS, REPAIR_QUALITY};
use sim_inventory::CARRIED_BAG_IDS;

/// Answer 130 names an item field that multiplies the cost. No `ItemSparse` column of the
/// client tables has that name, so its values are UNKNOWN; 1 changes nothing.
const REPAIR_COST_MODIFIER: f32 = 1.0;

/// Supplied result of the resolved merchant/player discount predicate.
#[derive(Clone, Copy, Debug)]
pub enum RepairDiscount {
    FactionTier(u8),
    RaceFlag,
}

/// Wrath registers the two globals in its own table.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    LuaApiMut::register_function(lua, "GetRepairAllCost", quote_repair_all)?;
    LuaApiMut::register_function(lua, "RepairAllItems", repair_all)
}

pub(crate) fn quote_repair_all(state: &mut LuaState) -> LuaResult<u32> {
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
        if !CARRIED_BAG_IDS.contains(&bag) {
            return None;
        }
        item.durability.map(|durability| (item.item_id, durability))
    });
    let base = equipped.chain(bagged).fold(0i64, |cost, (id, durability)| {
        cost.saturating_add(base_cost(sim, id, durability))
    });
    Some(discounted(sim, base))
}

/// The individual owned-bag quote uses the same damage price as repair settlement.
pub(crate) fn bag_repair_quote(sim: &SimState, slot: (i32, i32)) -> Option<i64> {
    if !sim.merchant_frame_open
        || !sim.merchant_repair_capable
        || !CARRIED_BAG_IDS.contains(&slot.0)
    {
        return None;
    }
    let item = sim.bag_items.get(&slot)?;
    let base = base_cost(sim, item.item_id, item.durability?);
    Some(discounted(sim, base))
}

/// R88h214: equipped and bag tooltip quotes price the selected owned item.
pub(crate) fn equipped_repair_quote(sim: &SimState, slot: i32) -> Option<i64> {
    if !sim.merchant_frame_open || !sim.merchant_repair_capable {
        return None;
    }
    let item = sim.player.equipped_items.get(&slot)?;
    let durability = *sim.equipped_item_durability.get(&slot)?;
    let base = base_cost(sim, item.item_id, durability);
    Some(discounted(sim, base))
}

/// The cost before the discount. An undamaged item and an item without a rate cost nothing.
fn base_cost(sim: &SimState, id: u32, (current, maximum): (u32, u32)) -> i64 {
    let lost = maximum.saturating_sub(current);
    let Some(rate) = sim.item_info(id).and_then(cost_per_point) else {
        return 0;
    };
    if lost == 0 {
        return 0;
    }
    let cost = rate * lost as f32 * REPAIR_COST_MODIFIER;
    i64::from(((cost + 0.5) as u32).max(1))
}

/// An item level without a row uses the last row. The quality row is `2 * quality + 2`.
fn cost_per_point(item: &crate::items::ItemInfo) -> Option<f32> {
    let (weapon, armor) = usize::from(item.item_level)
        .checked_sub(1)
        .and_then(|index| REPAIR_COSTS.get(index))
        .or_else(|| REPAIR_COSTS.last())?;
    let subclass = usize::from(item.item_subclass?);
    let cost = match item.item_class? {
        2 => weapon.get(subclass),
        4 => armor.get(subclass),
        _ => None,
    }?;
    let factor = REPAIR_QUALITY.get(2 * usize::from(item.quality) + 1)?;
    Some(factor * f32::from(*cost))
}

fn discounted(sim: &SimState, base: i64) -> i64 {
    let factor = 1.0 - discount_fraction(sim.merchant_repair_discount);
    (base as f32 * factor).round_ties_even() as i64
}

fn discount_fraction(discount: Option<RepairDiscount>) -> f32 {
    // VERIFIED (R88h214, answer 130): Friendly, Honored, Revered and Exalted.
    match discount {
        Some(RepairDiscount::FactionTier(4)) => 0.05,
        Some(RepairDiscount::FactionTier(5)) => 0.10,
        Some(RepairDiscount::FactionTier(6)) => 0.15,
        Some(RepairDiscount::FactionTier(7) | RepairDiscount::RaceFlag) => 0.20,
        _ => 0.0,
    }
}

/// What a repair request did. The discounted price is compared with the money.
enum Settlement {
    NothingToRepair,
    InsufficientFunds,
    Repaired,
}

fn pay(sim: &mut SimState, quote: Option<i64>) -> Settlement {
    let Some(cost) = quote.filter(|&cost| cost > 0) else {
        return Settlement::NothingToRepair;
    };
    if cost > sim.player.money {
        return Settlement::InsufficientFunds;
    }
    sim.player.money -= cost;
    Settlement::Repaired
}

/// Sends the shortage error, and tells whether the repair happened.
fn is_repaired(state: &mut LuaState, settlement: Settlement) -> LuaResult<bool> {
    if matches!(settlement, Settlement::InsufficientFunds) {
        report_shortfall(state)?;
    }
    Ok(matches!(settlement, Settlement::Repaired))
}

pub(crate) fn repair_all(state: &mut LuaState) -> LuaResult<u32> {
    if Option::<bool>::from_stack(state, 1)?.unwrap_or(false) {
        return Ok(0);
    }
    let settlement = pay_and_restore(&mut *borrow_state_mut(state)?);
    if !is_repaired(state, settlement)? {
        return Ok(0);
    }
    dispatch_event_now(state, "UPDATE_INVENTORY_DURABILITY", &[])?;
    if cfg!(feature = "client-wowforever") {
        // VERIFIED R88h222: zero-argument event; settlement order INFERRED.
        dispatch_event_now(state, "UPDATE_INVENTORY_ALERTS", &[])?;
    }
    dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    dispatch_event_now(state, "MERCHANT_UPDATE", &[])?;
    Ok(0)
}

fn pay_and_restore(sim: &mut SimState) -> Settlement {
    let quote = repair_quote(sim);
    let settlement = pay(sim, quote);
    if matches!(settlement, Settlement::Repaired) {
        restore_owned_items(sim);
    }
    settlement
}

fn restore_owned_items(sim: &mut SimState) {
    for (slot, (current, maximum)) in &mut sim.equipped_item_durability {
        if sim.player.equipped_items.contains_key(slot) {
            *current = *maximum;
        }
    }
    for (&(bag, _), item) in &mut sim.bag_items {
        if CARRIED_BAG_IDS.contains(&bag) {
            if let Some((current, maximum)) = &mut item.durability {
                *current = *maximum;
            }
        }
    }
}

/// An active repair cursor consumes the click even if the item cannot be repaired.
pub(crate) fn repair_bag_click(state: &mut LuaState, slot: (i32, i32)) -> LuaResult<bool> {
    use crate::lua_api::globals::real::cursor_presentation::REPAIR;
    let settlement = {
        let mut sim = borrow_state_mut(state)?;
        if sim.cursor_storage.presentation_base != REPAIR {
            return Ok(false);
        }
        pay_and_restore_bag_item(&mut sim, slot)
    };
    if is_repaired(state, settlement)? {
        dispatch_event_now(state, "BAG_UPDATE", &[Val::Num(f64::from(slot.0))])?;
        dispatch_event_now(state, "BAG_UPDATE_DELAYED", &[])?;
        dispatch_event_now(state, "UPDATE_INVENTORY_DURABILITY", &[])?;
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
        dispatch_event_now(state, "MERCHANT_UPDATE", &[])?;
    }
    Ok(true)
}

fn pay_and_restore_bag_item(sim: &mut SimState, slot: (i32, i32)) -> Settlement {
    let quote = bag_repair_quote(sim, slot);
    let settlement = pay(sim, quote);
    if matches!(settlement, Settlement::Repaired)
        && let Some(item) = sim.bag_items.get_mut(&slot)
        && let Some((current, maximum)) = &mut item.durability
    {
        *current = *maximum;
    }
    settlement
}

/// VERIFIED (Retail R88h234): repair mode has priority over equipped pickup.
/// INFERRED (R88h222/R88h234): settle a positive quote in place in the simulator.
pub(crate) fn repair_equipped_click(state: &mut LuaState, slot: i32) -> LuaResult<bool> {
    use crate::lua_api::globals::real::cursor_presentation::REPAIR;
    let settlement = {
        let mut sim = borrow_state_mut(state)?;
        if sim.cursor_storage.presentation_base != REPAIR {
            return Ok(false);
        }
        pay_and_restore_equipped_item(&mut sim, slot)
    };
    if is_repaired(state, settlement)? {
        publish_equipped_repair(state)?;
    }
    Ok(true)
}

fn report_shortfall(state: &mut LuaState) -> LuaResult<()> {
    // VERIFIED (R88h235, answer 130): ERR_NOT_ENOUGH_MONEY through UI_ERROR_MESSAGE.
    crate::lua_api::globals::state_backed_queries::dispatch_named_game_error(
        state,
        "LE_GAME_ERR_NOT_ENOUGH_MONEY",
        "ERR_NOT_ENOUGH_MONEY",
    )
}

fn publish_equipped_repair(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, "UPDATE_INVENTORY_DURABILITY", &[])?;
    #[cfg(feature = "client-wowforever")]
    dispatch_event_now(state, "UPDATE_INVENTORY_ALERTS", &[])?;
    dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    dispatch_event_now(state, "MERCHANT_UPDATE", &[])
}

fn pay_and_restore_equipped_item(sim: &mut SimState, slot: i32) -> Settlement {
    let quote = equipped_repair_quote(sim, slot);
    let settlement = pay(sim, quote);
    if matches!(settlement, Settlement::Repaired)
        && let Some((current, maximum)) = sim.equipped_item_durability.get_mut(&slot)
    {
        *current = *maximum;
    }
    settlement
}
