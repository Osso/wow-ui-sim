use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::{MerchantCostRecord, SimState};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub const USAGE: &str = "Usage: local data = C_TooltipInfo.GetMerchantCostItem(slot, costIndex)";

/// Item class 10 is the money cost. The native selection block skips such an
/// item row entirely, which is why a purely monetary vendor cost has no ordinal.
const MONEY_ITEM_CLASS: u8 = 10;

pub enum MerchantCost {
    Item(u32, &'static crate::items::ItemInfo),
    Currency(u32),
}

/// A slot that does not resolve to a merchant offer, or an offer without a
/// supplied extended-cost record, selects nothing. Retail/Forever read the
/// slot through the filtered visible row, matching the list and affordability;
/// other profiles keep the base raw-index behavior.
pub fn select_cost(state: &LuaState, slot: usize, cost_index: usize) -> Option<MerchantCost> {
    let sim = borrow_state(state).ok()?;
    let resolved = visible_cost_slot(&sim, slot)?;
    let slot_key = u32::try_from(resolved).ok()?;
    if !sim
        .merchant_items
        .get(resolved)
        .is_some_and(|item_id| *item_id != 0)
    {
        return None;
    }
    let record = sim.merchant_offer_costs.get(&slot_key)?;
    selectable_costs(&sim, record).nth(cost_index)
}

fn visible_cost_slot(sim: &SimState, slot: usize) -> Option<usize> {
    let retail_or_forever = crate::client_profile::ACTIVE.shares_retail_12_api();
    if retail_or_forever {
        crate::lua_api::globals::real::merchant_filter::visible_merchant_item(sim, slot)
            .map(|(resolved, _)| resolved)
    } else {
        (slot < sim.merchant_items.len()).then_some(slot)
    }
}

/// The record's item costs in record order, then its currency costs in record
/// order (decomp Round 6 §2c).
fn selectable_costs<'a>(
    sim: &'a SimState,
    record: &'a MerchantCostRecord,
) -> impl Iterator<Item = MerchantCost> + 'a {
    let item_costs = record
        .item_costs
        .iter()
        .copied()
        .filter_map(move |item_id| selectable_item_cost(sim, item_id));
    let currency_costs = record
        .currency_costs
        .iter()
        .copied()
        .filter(|currency_id| *currency_id != 0)
        .map(MerchantCost::Currency);
    item_costs.chain(currency_costs)
}

/// Native item-cost skips: a zero identity, a failed sparse-item lookup, a
/// missing item row, and the money class leave no ordinal for the entry.
fn selectable_item_cost(sim: &SimState, item_id: u32) -> Option<MerchantCost> {
    if item_id == 0 {
        return None;
    }
    let item = sim.item_info(item_id)?;
    let class = crate::c_api::item_spell::item_spec_derive::item_class(item_id)?;
    (class != MONEY_ITEM_CLASS).then_some(MerchantCost::Item(item_id, item))
}

/// EMULATED: the native failure exit returns no values, or raises when a pending
/// error message exists (decomp Round 6 §2b). The simulator models no pending
/// merchant-cost error text, so every miss takes the no-values arm.
pub fn emulated_missing_tooltip() -> LuaResult<u32> {
    Ok(0)
}
