//! `C_Item.GetItemCount`: owned items by the place that holds them.
//! See `docs/specs/item-count.md`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::classic_bag_layout::{BANK_CONTAINER, KEYRING_CONTAINER, layout};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_data_profile::item_charges::ITEM_CHARGES;
use sim_inventory::{ACCOUNT_BANK_TYPE, CARRIED_BAG_IDS, modern_bank_type};

/// `Enum.BagIndex.Keyring` of Forever; Retail and PTR keep a bank there.
const FOREVER_KEYRING: i32 = -1;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Store {
    Carried,
    Bank,
    AccountBank,
}

/// The optional arguments of `GetItemCount`. `includeReagentBank` has no effect on a
/// client without a reagent bank: VERIFIED on Retail and PTR (clean-room 99), INFERRED
/// on the others.
struct CountScope {
    bank: bool,
    uses: bool,
    account_bank: bool,
}

impl CountScope {
    const CARRIED: Self = Self {
        bank: false,
        uses: false,
        account_bank: false,
    };

    fn from_arguments(state: &LuaState) -> Self {
        let is_set = |index| !matches!(stack_val(state, index), Val::Nil | Val::Bool(false));
        Self {
            bank: is_set(2),
            uses: is_set(3),
            account_bank: is_set(5),
        }
    }

    fn includes(&self, store: Store) -> bool {
        match store {
            Store::Carried => true,
            Store::Bank => self.bank,
            Store::AccountBank => self.account_bank,
        }
    }
}

/// The container belongs to what the character carries: a carried bag or the
/// keyring.
pub(crate) fn is_carried_container(bag: i32) -> bool {
    store_of_container(bag) == Some(Store::Carried)
}

fn store_of_container(bag: i32) -> Option<Store> {
    if CARRIED_BAG_IDS.contains(&bag) {
        return Some(Store::Carried);
    }
    if let Some(layout) = layout() {
        return match bag {
            KEYRING_CONTAINER => Some(Store::Carried),
            BANK_CONTAINER => Some(Store::Bank),
            _ => layout.bank_bag_index(bag).map(|_| Store::Bank),
        };
    }
    match (bag, modern_bank_type(bag)) {
        (FOREVER_KEYRING, _) if ACTIVE == ClientProfile::WowForever => Some(Store::Carried),
        (BANK_CONTAINER, _) => Some(Store::Bank),
        (_, Some(ACCOUNT_BANK_TYPE)) => Some(Store::AccountBank),
        (_, bank) => bank.map(|_| Store::Bank),
    }
}

/// A bag in a bank bag slot is a bank item, although it sits in an inventory slot.
fn store_of_inventory_slot(sim: &SimState, slot: i32) -> Option<Store> {
    let bag = sim
        .bag_info
        .iter()
        .find(|(_, info)| info.inventory_slot == Some(slot));
    bag.map_or(Some(Store::Carried), |(&bag, _)| store_of_container(bag))
}

/// Worn items, with the equipped bags that only `bag_info` records.
fn worn_items(sim: &SimState) -> impl Iterator<Item = (i32, u32)> + '_ {
    let equipped = &sim.player.equipped_items;
    let bags = sim.bag_info.values().filter_map(move |info| {
        let slot = info.inventory_slot?;
        (!equipped.contains_key(&slot)).then_some((slot, info.item_id?))
    });
    equipped
        .iter()
        .map(|(&slot, item)| (slot, item.item_id))
        .chain(bags)
}

fn count_items(sim: &SimState, item_id: u32, scope: &CountScope) -> i64 {
    let included = |store: Option<Store>| store.is_some_and(|store| scope.includes(store));
    let stored: i64 = sim
        .bag_items
        .iter()
        .filter(|&(&(bag, _), item)| item.item_id == item_id && included(store_of_container(bag)))
        .map(|(_, item)| i64::from(item.stack_count))
        .sum();
    let worn = worn_items(sim)
        .filter(|&(slot, id)| id == item_id && included(store_of_inventory_slot(sim, slot)))
        .count() as i64;
    stored + worn
}

/// Charges of an unstackable item that its last charge destroys. INFERRED: the item
/// has all of them; the simulator does not track used ones.
fn destroying_charges(item_id: u32) -> Option<i64> {
    ITEM_CHARGES
        .binary_search_by_key(&item_id, |&(item, _)| item)
        .ok()
        .map(|index| i64::from(ITEM_CHARGES[index].1))
}

/// The charge scan replaces the count and reads only carried items (clean-room 99).
fn count_with_uses(sim: &SimState, item_id: u32, count: i64) -> i64 {
    match destroying_charges(item_id) {
        Some(charges) if count > 0 => charges * count_items(sim, item_id, &CountScope::CARRIED),
        _ => count,
    }
}

pub(crate) fn get_item_count(state: &mut LuaState) -> LuaResult<u32> {
    let item_id =
        super::item_spell::parse_item_id_key(state, stack_val(state, 1)).unwrap_or_default();
    let scope = CountScope::from_arguments(state);
    let count = {
        let sim = borrow_state(state)?;
        let count = count_items(&sim, item_id, &scope);
        if scope.uses {
            count_with_uses(&sim, item_id, count)
        } else {
            count
        }
    };
    state.push(Val::Num(count as f64));
    Ok(1)
}
