//! R88k.2 conditional normal-return contract. A purchase writes the records
//! (`merchant_purchases::record_refund`); when the server sends them is UNKNOWN.
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::{ensure_identity, identity_at};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{HashMap, HashSet};
#[cfg(not(feature = "client-wrath"))]
use {
    super::container_purchase_args,
    crate::lua_api::methods::{create_table, table_set_static},
    crate::lua_bridge::table_set_rust_fn_static,
    rilua::vm::{gc::arena::GcRef, table::Table},
};

#[cfg(not(feature = "client-wrath"))]
mod parts;
pub(crate) mod refund;

#[cfg(not(feature = "client-wrath"))]
pub(super) const USAGE: &str = "Usage: local info = C_Container.GetContainerItemPurchaseInfo(containerIndex, slotIndex, isEquipped)";

#[derive(Debug, Clone, Default)]
pub struct PurchaseInputs {
    /// By the identity of the owned item, not its template ID.
    pub records: HashMap<u64, PurchaseRecord>,
    pub excluded_identity: Option<u64>,
    /// Supplied classification of an owned item, not its template or bag slot.
    pub battle_pay: HashSet<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PurchaseRecord {
    pub money: u64,
    /// Second of the simulator clock.
    pub purchased_at: i64,
    /// Paid items: item ID and count, both above 0.
    pub items: Vec<(u32, u32)>,
    /// Paid currencies: currency ID and stored amount, both above 0.
    pub currencies: Vec<(u32, u32)>,
    /// Each pair is the native modification value and its supplied flags check.
    /// The unknown item-flags predicate/writer is not reconstructed.
    pub modifications: [(i64, bool); 4],
}

/// The refund clock counts whole seconds.
pub(crate) fn refund_clock(sim: &SimState) -> i64 {
    sim.clock_elapsed().as_secs() as i64
}

/// The record and the seconds left of an item that can still be refunded.
pub(crate) fn refundable(sim: &SimState, identity: u64) -> Option<(&PurchaseRecord, i64)> {
    if sim.purchase_inputs.excluded_identity == Some(identity) {
        return None;
    }
    let record = sim.purchase_inputs.records.get(&identity)?;
    let seconds = record.purchased_at + 7200 - refund_clock(sim);
    (seconds > 0).then_some((record, seconds))
}

/// The purchase of the item in `slot`, while it can be refunded.
pub(crate) fn live_purchase(sim: &SimState, slot: ItemSlot) -> Option<(u64, &PurchaseRecord, i64)> {
    let identity = recorded_purchase(sim, slot)?;
    let (record, seconds) = refundable(sim, identity)?;
    Some((identity, record, seconds))
}

/// The identity of the item in `slot` if it has a purchase record. R88k.2: the bank (-1), the
/// containers above 16 and the inventory slots above 30 have none.
pub(crate) fn recorded_purchase(sim: &SimState, slot: ItemSlot) -> Option<u64> {
    let has_purchases = match slot {
        ItemSlot::Bag(bag, _) => bag != -1 && bag <= 16,
        ItemSlot::Equipment(slot) => (1..=30).contains(&slot),
    };
    if !sim.player.present || !has_purchases {
        return None;
    }
    identity_at(sim, slot).filter(|identity| sim.purchase_inputs.records.contains_key(identity))
}

#[cfg(not(feature = "client-wrath"))]
fn purchase_info(state: &mut LuaState) -> LuaResult<u32> {
    let slot = container_purchase_args::read(state)?;
    let info = live_purchase(&*borrow_state(state)?, slot)
        .map(|(_, record, seconds)| (record.clone(), seconds));
    let Some((record, seconds)) = info else {
        return Ok(0);
    };
    publish_record(state, &record, seconds);
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn publish_record(state: &mut LuaState, record: &PurchaseRecord, seconds: i64) {
    let table = create_table(state);
    table_set_static(state, table, "money", Val::Num(record.money as f64));
    table_set_static(
        state,
        table,
        "itemCount",
        Val::Num(record.items.len() as f64),
    );
    table_set_static(state, table, "refundSeconds", Val::Num(seconds as f64));
    table_set_static(
        state,
        table,
        "currencyCount",
        Val::Num(record.currencies.len() as f64),
    );
    table_set_static(
        state,
        table,
        "hasEnchants",
        Val::Bool(
            record
                .modifications
                .iter()
                .any(|&(value, allowed)| value != 0 && allowed),
        ),
    );
    state.push(table);
}

// INFERRED: positive classifications are supplied by the scenario. Missing
// item lookup remains false, as documented for the bounded native observation.
pub(crate) fn is_battle_pay_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = ItemSlot::Bag(i32::from_stack(state, 1)?, i32::from_stack(state, 2)?);
    let result = {
        let sim = borrow_state(state)?;
        sim.player.present
            && identity_at(&sim, slot)
                .is_some_and(|id| sim.purchase_inputs.battle_pay.contains(&id))
    };
    state.push(Val::Bool(result));
    Ok(1)
}

pub(crate) fn set_battle_pay_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = ItemSlot::Bag(i32::from_stack(state, 1)?, i32::from_stack(state, 2)?);
    let classified = bool::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let identity = ensure_identity(&mut sim, slot)
        .ok_or_else(|| rilua::runtime_error("SetBagItemBattlePay requires an occupied bag slot"))?;
    if classified {
        sim.purchase_inputs.battle_pay.insert(identity);
    } else {
        sim.purchase_inputs.battle_pay.remove(&identity);
    }
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetContainerItemPurchaseInfo",
        purchase_info,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "ContainerRefundItemPurchase",
        refund::confirm,
    )?;
    parts::register(state, namespace)
}
