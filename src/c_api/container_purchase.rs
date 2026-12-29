//! R88k.2 conditional normal-return contract. A purchase writes the records
//! (`merchant_purchases::record_refund`); when the server sends them is UNKNOWN.
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_equip::{ensure_identity, identity_at};
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::{HashMap, HashSet};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use {
    super::container_purchase_args::{self, PurchaseSlot},
    crate::lua_api::methods::{create_table, table_set_static},
    crate::lua_api::state::SimState,
    crate::lua_bridge::table_set_rust_fn_static,
    rilua::vm::{gc::arena::GcRef, table::Table},
};

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) const USAGE: &str = "Usage: local info = C_Container.GetContainerItemPurchaseInfo(containerIndex, slotIndex, isEquipped)";

#[derive(Debug, Clone, Default)]
pub struct PurchaseInputs {
    /// Native zero-based inventory slots and container identifiers; identity is
    /// host-supplied, not item template ID. No guessed legacy bag conversion.
    pub inventory: HashMap<i32, u64>,
    pub containers: HashMap<(i32, i32), u64>,
    pub inventory_count: i32,
    pub carried_count: i32,
    pub container_counts: HashMap<i32, i32>,
    pub records: HashMap<u64, PurchaseRecord>,
    pub details: HashMap<u64, PurchaseDetails>,
    pub excluded_identity: Option<u64>,
    pub refund_clock: i64,
    /// Supplied classification of an owned item, not its template or bag slot.
    pub battle_pay: HashSet<u64>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PurchaseRecord {
    pub money: u64,
    pub expiration: i64,
    pub item_quantities: [i64; 5],
    pub currency_quantities: [i64; 5],
    /// Each pair is the native modification value and its supplied flags check.
    /// The unknown item-flags predicate/writer is not reconstructed.
    pub modifications: [(i64, bool); 4],
}

/// Supplied display fields at the same indices as the native quantity arrays.
#[derive(Debug, Clone, Default)]
pub struct PurchaseDetails {
    pub items: [Option<PurchaseComponent>; 5],
    pub currencies: [Option<PurchaseComponent>; 5],
}

#[derive(Debug, Clone)]
pub struct PurchaseComponent {
    pub icon_file_id: Option<u32>,
    /// Item hyperlink or currency display name, depending on the component kind.
    pub text: String,
}

impl PurchaseInputs {
    /// The record and the seconds of an item that can still be refunded.
    pub(crate) fn refundable(&self, identity: u64) -> Option<(&PurchaseRecord, i128)> {
        if self.excluded_identity == Some(identity) {
            return None;
        }
        let record = self.records.get(&identity)?;
        let seconds = i128::from(record.expiration) - i128::from(self.refund_clock) + 7200;
        (seconds > 0).then_some((record, seconds))
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
impl PurchaseInputs {
    fn item(&self, container: i32, slot: i32, equipped: bool) -> Option<u64> {
        if equipped {
            return (0..30)
                .contains(&slot)
                .then(|| self.inventory.get(&slot).copied())
                .flatten();
        }
        if (0..16).contains(&container) {
            let count = self.container_counts.get(&container).copied().unwrap_or(0);
            return (0..count)
                .contains(&slot)
                .then(|| self.containers.get(&(container, slot)).copied())
                .flatten();
        }
        if container >= 16 || container == -2 {
            return None;
        }
        let (offset, limit) = match container {
            -1 => (35, self.carried_count),
            -3 => (63, 6),
            -4 => (100, 5),
            _ => (0, self.inventory_count),
        };
        if !(0..limit).contains(&slot) {
            return None;
        }
        let index = offset + slot;
        (index < self.inventory_count)
            .then(|| self.inventory.get(&index).copied())
            .flatten()
    }
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn live_purchase(
    sim: &SimState,
    (container, slot, equipped): PurchaseSlot,
) -> Option<(u64, &PurchaseRecord, i128)> {
    if !sim.player.present {
        return None;
    }
    let input = &sim.purchase_inputs;
    let identity = input.item(container, slot, equipped)?;
    let (record, seconds) = input.refundable(identity)?;
    Some((identity, record, seconds))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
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

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn publish_record(state: &mut LuaState, record: &PurchaseRecord, seconds: i128) {
    let table = create_table(state);
    table_set_static(state, table, "money", Val::Num(record.money as f64));
    table_set_static(
        state,
        table,
        "itemCount",
        Val::Num(record.item_quantities.iter().filter(|&&q| q > 0).count() as f64),
    );
    table_set_static(state, table, "refundSeconds", Val::Num(seconds as f64));
    table_set_static(
        state,
        table,
        "currencyCount",
        Val::Num(
            record
                .currency_quantities
                .iter()
                .filter(|&&q| q > 0)
                .count() as f64,
        ),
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

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod parts;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod refund;

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        namespace,
        "GetContainerItemPurchaseInfo",
        purchase_info,
    )?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        namespace,
        "ContainerRefundItemPurchase",
        refund::confirm,
    )?;
    parts::register(state, namespace)
}
