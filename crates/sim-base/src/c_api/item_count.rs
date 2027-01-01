//! `C_Item.GetItemCount`: owned items by the place that holds them.
//! See `docs/specs/item-count.md`.

use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_charges::{charges_left, last_charge_destroys};
use crate::c_api::item_spell::item_equip::identity_at;
use crate::c_api::item_spell::selected_use_spell;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::state::classic_bag_layout::{BANK_CONTAINER, KEYRING_CONTAINER, layout};
use crate::lua_bridge::stack_val;
use rilua::Val;
use rilua::vm::state::LuaState;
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
pub struct CountScope {
    bank: bool,
    pub uses: bool,
    account_bank: bool,
}

const CARRIED: CountScope = CountScope {
    bank: false,
    uses: false,
    account_bank: false,
};

impl CountScope {
    pub fn from_arguments(state: &LuaState) -> Self {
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
pub fn is_carried_container(bag: i32) -> bool {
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

/// The slot belongs to what the character carries: all slots except those of bank bags.
pub(crate) fn is_carried_inventory_slot(sim: &SimState, slot: i32) -> bool {
    store_of_inventory_slot(sim, slot) == Some(Store::Carried)
}

/// Worn items, with the equipped bags that only `bag_info` records.
pub(crate) fn worn_items(sim: &SimState) -> impl Iterator<Item = (i32, u32)> + '_ {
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

pub fn count_items(sim: &SimState, item_id: u32, scope: &CountScope) -> i64 {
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

/// The pieces that the character carries, without a bank.
pub(crate) fn carried_count(sim: &SimState, item_id: u32) -> i64 {
    count_items(sim, item_id, &CARRIED)
}

/// The item has stacks of more than one piece.
pub fn stacks(sim: &SimState, item_id: u32) -> bool {
    sim.item_info(item_id)
        .is_some_and(|item| item.stackable > 1)
}

/// The number of casts that the supplied reagents of a spell permit; `None` for a spell without
/// reagents. No client table of the simulator has the reagents of a spell, and only these clients
/// have an input for them.
#[cfg(modern_retail_api)]
pub(crate) use super::c_spell_counts::reagent_casts;
#[cfg(not(modern_retail_api))]
pub fn reagent_casts(_sim: &SimState, _spell_id: u32) -> Option<i64> {
    None
}

pub fn use_spell_casts(sim: &SimState, item_id: u32) -> Option<i64> {
    let (spell_id, _) = selected_use_spell(item_id)?;
    reagent_casts(sim, spell_id)
}

/// The charges left of the carried items (clean-room 99).
pub fn carried_charges(sim: &SimState, item_id: u32) -> i64 {
    let stored = sim
        .bag_items
        .iter()
        .filter(|&(&(bag, _), item)| item.item_id == item_id && is_carried_container(bag))
        .map(|(_, item)| item.owned_identity);
    let worn = worn_items(sim)
        .filter(|&(slot, id)| id == item_id && is_carried_inventory_slot(sim, slot))
        .map(|(slot, _)| identity_at(sim, ItemSlot::Equipment(slot)));
    stored
        .chain(worn)
        .map(|identity| i64::from(charges_left(sim, item_id, identity)))
        .sum()
}

/// The count of an item in an action slot, without the bank. VERIFIED on Retail and Mists (clean room
/// answer 308, B): here the charges come before the casts, and 0 casts replace the pieces.
pub fn action_item_count(sim: &SimState, item_id: u32) -> i64 {
    let single = !stacks(sim, item_id);
    if single && last_charge_destroys(item_id) {
        return carried_charges(sim, item_id);
    }
    let casts = use_spell_casts(sim, item_id).filter(|_| single);
    casts.unwrap_or_else(|| count_items(sim, item_id, &CARRIED))
}
