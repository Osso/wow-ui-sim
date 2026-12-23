//! Local repair-all settlement. R88h153 did not establish the native pricing inputs.

use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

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
    /// None represents no resolved eligible merchant/player discount.
    pub discount: Option<RepairDiscount>,
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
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
#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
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
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
        return retail_price_damage(sim, id, lost).unwrap_or_default();
    }
    // INFERRED R88h153: preserve the prior non-Retail scenario pricing.
    let value = sim
        .item_info(id)
        .map_or(0, |item| u64::from(item.sell_price));
    (value * u64::from(lost)).div_ceil(u64::from(maximum)) as i64
}

fn retail_price_damage(sim: &SimState, id: u32, lost: u32) -> Option<i64> {
    let pricing = sim.merchant_repair_pricing.as_ref()?;
    let keys = pricing.item_keys.get(&id)?;
    let row = pricing
        .costs
        .get(&keys.cost)
        .or_else(|| pricing.costs.get(&keys.stored_cost))?;
    let item = sim.item_info(id)?;
    let cost_rate = subclass_rate(row, item.item_class?, item.item_subclass?)?;
    let quality_rate = pricing.quality.get(&keys.quality)?;
    // INFERRED composition of supplied rates; VERIFIED R88h214 conversion stages.
    let wear_product = lost as f32 * cost_rate * quality_rate;
    let base = ((wear_product + 0.5) as i64 as u32).max(1);
    let factor = 1.0 - discount_fraction(pricing.discount);
    Some((base as f32 * factor).round_ties_even() as i64)
}

fn subclass_rate(row: &RepairCostRow, class: u8, subclass: u8) -> Option<f32> {
    // VERIFIED R88h214: weapon 0–21 and armor 0–8 use their own columns.
    match class {
        2 => row.weapon.get(usize::from(subclass)).copied(),
        4 => row.armor.get(usize::from(subclass)).copied(),
        _ => None,
    }
}

fn discount_fraction(discount: Option<RepairDiscount>) -> f32 {
    // VERIFIED R88h214: caller supplies the resolved pair/predicate outcome.
    match discount {
        Some(RepairDiscount::FactionTier(4)) => 0.05,
        Some(RepairDiscount::FactionTier(5)) => 0.10,
        Some(RepairDiscount::FactionTier(6)) => 0.15,
        Some(RepairDiscount::FactionTier(7) | RepairDiscount::RaceFlag) => 0.20,
        _ => 0.0,
    }
}

pub(crate) fn repair_all(state: &mut LuaState) -> LuaResult<u32> {
    let guild_funded = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    if guild_funded || !pay_and_restore(&mut *borrow_state_mut(state)?) {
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

#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
enum EquippedRepair {
    NoPositiveQuote,
    InsufficientFunds,
    Repaired,
}

/// VERIFIED (Retail R88h234): repair mode has priority over equipped pickup.
/// INFERRED (R88h222/R88h234): settle a positive quote in place in the simulator.
#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
pub(crate) fn repair_equipped_click(state: &mut LuaState, slot: i32) -> LuaResult<bool> {
    use crate::lua_api::globals::real::cursor_presentation::REPAIR;
    let result = {
        let mut sim = borrow_state_mut(state)?;
        if sim.cursor_storage.presentation_base != REPAIR {
            return Ok(false);
        }
        pay_and_restore_equipped_item(&mut sim, slot)
    };
    match result {
        EquippedRepair::NoPositiveQuote => (),
        EquippedRepair::InsufficientFunds => report_equipped_repair_shortfall(state)?,
        EquippedRepair::Repaired => publish_equipped_repair(state)?,
    }
    Ok(true)
}

#[cfg(feature = "client-wrath")]
fn report_equipped_repair_shortfall(state: &mut LuaState) -> LuaResult<()> {
    // INFERRED: the original `UIErrorsFrame.lua` shows the text of `UI_ERROR_MESSAGE`.
    let message = crate::c_api::global_val(state, "ERR_NOT_ENOUGH_MONEY");
    dispatch_event_now(state, "UI_ERROR_MESSAGE", &[message])
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn report_equipped_repair_shortfall(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if ACTIVE != ClientProfile::Retail {
        return Ok(());
    }
    // VERIFIED (R88h235): native reporter ID 47 selects ERR_NOT_ENOUGH_MONEY.
    // INFERRED: use the existing distinct Lua message type and localized text.
    crate::lua_api::globals::real::game_message_info::dispatch_named_game_error(
        state,
        "LE_GAME_ERR_NOT_ENOUGH_MONEY",
        "ERR_NOT_ENOUGH_MONEY",
    )
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
fn publish_equipped_repair(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, "UPDATE_INVENTORY_DURABILITY", &[])?;
    #[cfg(feature = "client-wowforever")]
    dispatch_event_now(state, "UPDATE_INVENTORY_ALERTS", &[])?;
    dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    dispatch_event_now(state, "MERCHANT_UPDATE", &[])
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
fn pay_and_restore_equipped_item(sim: &mut SimState, slot: i32) -> EquippedRepair {
    let Some(cost) = equipped_repair_quote(sim, slot).filter(|&cost| cost > 0) else {
        return EquippedRepair::NoPositiveQuote;
    };
    if cost > sim.player.money {
        return EquippedRepair::InsufficientFunds;
    }
    let Some((current, maximum)) = sim.equipped_item_durability.get_mut(&slot) else {
        return EquippedRepair::NoPositiveQuote;
    };
    sim.player.money -= cost;
    *current = *maximum;
    EquippedRepair::Repaired
}
