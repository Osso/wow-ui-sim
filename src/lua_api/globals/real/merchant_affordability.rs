//! Legacy merchant affordability query backed by host-supplied offer and inventory state.

use crate::c_api::parse_numeric_string;
use crate::items;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::{MerchantCostRecord, SimState};
use crate::lua_bridge::stack_val;
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const USAGE: &str = "Usage: CanAffordMerchantItem(index)";

fn can_afford_merchant_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = read_merchant_index(state)?;
    let Some(affordable) = merchant_offer_affordability(state, index)? else {
        return Ok(0);
    };
    state.push(Val::Bool(affordable));
    Ok(1)
}

fn read_merchant_index(state: &LuaState) -> LuaResult<i32> {
    let value = unwrap_secret(state, stack_val(state, 1))?;
    let number = match value {
        Val::Num(number) => Some(number),
        Val::Str(reference) => state
            .gc
            .string_arena
            .get(reference)
            .and_then(|string| parse_numeric_string(string.data())),
        _ => None,
    }
    .ok_or_else(|| rilua::runtime_error(USAGE))?;

    if !(f64::from(i32::MIN)..=f64::from(i32::MAX)).contains(&number) {
        return Err(rilua::runtime_error(format!(
            "integer overflow attempting to store {number:.6}"
        )));
    }
    Ok(number.trunc() as i32)
}

/// Retail/Forever read affordability through the filtered visible
/// row, so a filtered index selects the same offer as the list,
/// `GetMerchantItemID`, and the tooltip. Other profiles keep the
/// base raw-index behavior.
fn visible_offer_slot(sim: &SimState, index: i32) -> Option<usize> {
    let raw = usize::try_from(index.wrapping_sub(1)).ok()?;
    let retail_or_forever = matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    );
    if retail_or_forever {
        super::merchant_filter::visible_merchant_item(sim, raw).map(|(slot, _)| slot)
    } else {
        (raw < sim.merchant_items.len()).then_some(raw)
    }
}

fn merchant_offer_affordability(state: &mut LuaState, index: i32) -> LuaResult<Option<bool>> {
    let sim = borrow_state(state)?;
    let Some((slot_key, item_id)) = offer_slot_context(&sim, index) else {
        return Ok(None);
    };
    let category = sim
        .merchant_offer_categories
        .get(&slot_key)
        .copied()
        .unwrap_or(0);
    let item_requirement = sim.merchant_item_requirements.get(&item_id).copied();
    drop(sim);
    // R88i.5 is Retail evidence; leave other client profiles unchanged.
    if cfg!(feature = "client-retail") {
        let outcome = super::merchant_requirements::item_gate(
            category,
            item_requirement.as_ref(),
            |id, required| super::merchant_requirements::reputation_test(state, id, required),
        );
        if outcome != Some(true) {
            return Ok(outcome);
        }
    }
    let sim = borrow_state(state)?;
    let Some(costs) = sim.merchant_offer_costs.get(&slot_key) else {
        return Ok(None);
    };
    Ok(Some(is_offer_affordable(&sim, costs)))
}

fn offer_slot_context(sim: &SimState, index: i32) -> Option<(u32, u32)> {
    let slot = visible_offer_slot(sim, index)?;
    let &item_id = sim.merchant_items.get(slot)?;
    if item_id == 0 || !sim.player.present || items::get_item(item_id).is_none() {
        return None;
    }
    u32::try_from(slot).ok().map(|slot_key| (slot_key, item_id))
}

fn is_offer_affordable(sim: &SimState, costs: &MerchantCostRecord) -> bool {
    let has_money = u64::try_from(sim.player.money).is_ok_and(|money| money >= costs.price);
    let has_required_items = costs
        .item_costs
        .iter()
        .zip(costs.item_cost_counts)
        .all(|(&item_id, required)| has_required_item_count(sim, item_id, required));
    let has_required_currencies = costs
        .currency_costs
        .iter()
        .zip(costs.currency_cost_amounts)
        .all(|(&currency_id, required)| has_required_currency_amount(sim, currency_id, required));
    let other_record_requirements = !cfg!(feature = "client-retail")
        || super::merchant_requirements::cost_gate(
            costs.requirement_value,
            costs.requirement_mode,
            |required, mode| super::merchant_requirements::rating_test(sim, required, mode),
        );

    has_money && has_required_items && has_required_currencies && other_record_requirements
}

fn has_required_item_count(sim: &SimState, item_id: u32, required: u32) -> bool {
    if item_id == 0 || items::get_item(item_id).is_none() {
        return true;
    }
    let available = sim
        .bag_items
        .values()
        .filter(|item| item.item_id == item_id)
        .map(|item| u64::try_from(item.stack_count.max(0)).unwrap_or_default())
        .sum::<u64>();
    available >= u64::from(required)
}

fn has_required_currency_amount(sim: &SimState, currency_id: u32, required: u32) -> bool {
    if currency_id == 0 {
        return true;
    }
    let available = i32::try_from(currency_id)
        .ok()
        .and_then(|currency_id| sim.currency_info.get(&currency_id))
        .map_or(0, |currency| currency.quantity.max(0) as u32);
    available >= required
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "CanAffordMerchantItem", can_afford_merchant_item)
}
