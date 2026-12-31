//! All clients except Retail move the items of a set between the carried bags and the
//! equipment slots.
//! All moves are planned first: without space for each removed item, nothing moves.

use super::retail_relocation::{ChangedSlots, equip_from_source, publish_changes};
use super::{EquipmentSet, finish_set};
use crate::c_api::container_inventory::equipped_cursor_payload;
use crate::c_api::item_location::ItemSlot;
use crate::c_api::item_spell::item_bound::keep_bound;
use crate::c_api::{global_val, item_upgrade_eligibility};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::collections::{BTreeMap, BTreeSet};
use std::ops::RangeInclusive;

/// The equipment slots; the bag slots are not a part of a set.
const SET_SLOTS: RangeInclusive<i32> = 1..=19;
const CARRIED_BAGS: RangeInclusive<i32> = 0..=4;

type BagSlot = (i32, i32);
/// Item ID, and the owned instance on the client that saves it.
type ItemCopy = (u32, Option<u64>);

/// Forever saves instances (R88h218). The other clients here save item IDs.
fn item_copy(item_id: u32, identity: Option<u64>) -> ItemCopy {
    let identity = identity.filter(|_| ACTIVE == ClientProfile::WowForever);
    (item_id, identity)
}

enum Move {
    Equip { source: ItemSlot, slot: i32 },
    Stow { slot: i32, destination: BagSlot },
}

struct BagsFull;

/// Global strings of the errors: bags full, saved item missing.
const ERROR_TEXTS: [&str; 2] = if cfg!(feature = "client-wrath") {
    [
        "EQUIPMENT_MANAGER_BAGS_FULL",
        "EQUIPMENT_MANAGER_MISSING_ITEM",
    ]
} else {
    [
        "ERR_EQUIPMENT_MANAGER_BAGS_FULL",
        "ERR_EQUIPMENT_MANAGER_MISSING_ITEM_S",
    ]
};

pub(super) fn equip_carried_set(state: &mut LuaState, set: &EquipmentSet) -> LuaResult<bool> {
    let plan = Plan::for_set(&*borrow_state(state)?, set);
    let Ok(plan) = plan else {
        publish_error(state, ERROR_TEXTS[0], &set.name)?;
        return Ok(false);
    };
    let changes = {
        let mut sim = borrow_state_mut(state)?;
        let changes = apply_moves(&mut sim, &plan.moves);
        finish_set(&mut sim, set.id);
        changes
    };
    publish_changes(state, changes)?;
    let unit = create_string(state, "player");
    dispatch_event_now(state, "UNIT_INVENTORY_CHANGED", &[unit])?;
    if plan.has_missing_item {
        publish_error(state, ERROR_TEXTS[1], &set.name)?;
    }
    Ok(true)
}

/// INFERRED: no Lua file reads the missing-item text, so the client sends it itself. The
/// 12340 event carries the text only; the later clients put the error number before it.
fn publish_error(state: &mut LuaState, text_global: &str, set_name: &str) -> LuaResult<()> {
    let format = global_val(state, text_global);
    let text = val_to_string(state, format).unwrap_or_default();
    let message = create_string(state, &text.replacen("%s", set_name, 1));
    if ACTIVE == ClientProfile::Wrath {
        return dispatch_event_now(state, "UI_ERROR_MESSAGE", &[message]);
    }
    let code = global_val(state, &format!("LE_GAME_{text_global}"));
    dispatch_event_now(state, "UI_ERROR_MESSAGE", &[code, message])
}

fn is_managed(set: &EquipmentSet, slot: i32) -> bool {
    SET_SLOTS.contains(&slot) && !set.ignored_slots.contains(&slot)
}

/// The items by location as they are after the planned moves.
struct Plan<'a> {
    set: &'a EquipmentSet,
    general_bags: BTreeSet<i32>,
    saved: BTreeMap<i32, ItemCopy>,
    worn: BTreeMap<i32, ItemCopy>,
    carried: BTreeMap<BagSlot, ItemCopy>,
    free: BTreeSet<BagSlot>,
    moves: Vec<Move>,
    has_missing_item: bool,
}

impl<'a> Plan<'a> {
    fn for_set(sim: &SimState, set: &'a EquipmentSet) -> Result<Self, BagsFull> {
        let mut plan = Self::current(sim, set);
        let saved = plan.saved.clone();
        // Bag items first: they leave the slots that worn items must move to.
        for (&slot, &item) in &saved {
            if plan.find_carried(item).is_some() {
                plan.equip(slot, item)?;
            }
        }
        for (&slot, &item) in &saved {
            plan.equip(slot, item)?;
        }
        let worn: Vec<i32> = plan.worn.keys().copied().collect();
        for slot in worn {
            if is_managed(set, slot) && !saved.contains_key(&slot) {
                plan.stow(slot)?;
            }
        }
        Ok(plan)
    }

    fn current(sim: &SimState, set: &'a EquipmentSet) -> Self {
        Self {
            set,
            saved: set
                .item_ids
                .iter()
                .filter(|(slot, _)| is_managed(set, **slot))
                .map(|(&slot, &item)| {
                    (
                        slot,
                        item_copy(item, set.item_identities.get(&slot).copied()),
                    )
                })
                .collect(),
            general_bags: CARRIED_BAGS
                .filter(|bag| sim.bag_info.get(bag).is_some_and(|info| info.family == 0))
                .collect(),
            worn: sim
                .player
                .equipped_items
                .iter()
                .map(|(&slot, item)| (slot, item_copy(item.item_id, item.owned_identity)))
                .collect(),
            carried: sim
                .bag_items
                .iter()
                .filter(|((bag, _), item)| CARRIED_BAGS.contains(bag) && item.stack_count == 1)
                .map(|(&location, item)| (location, item_copy(item.item_id, item.owned_identity)))
                .collect(),
            free: sim
                .inventory()
                .free_general_bag_slots()
                .filter(|(bag, _)| CARRIED_BAGS.contains(bag))
                .collect(),
            moves: Vec::new(),
            has_missing_item: false,
        }
    }

    fn find_carried(&self, item: ItemCopy) -> Option<BagSlot> {
        self.carried
            .iter()
            .find(|&(_, &carried)| carried == item)
            .map(|(&location, _)| location)
    }

    /// A worn copy that its own slot does not need.
    fn find_worn(&self, item: ItemCopy) -> Option<i32> {
        self.worn
            .iter()
            .find(|&(&slot, &worn)| {
                worn == item && is_managed(self.set, slot) && !self.saves(slot, item)
            })
            .map(|(&slot, _)| slot)
    }

    fn saves(&self, slot: i32, item: ItemCopy) -> bool {
        self.saved.get(&slot) == Some(&item)
    }

    fn equip(&mut self, slot: i32, item: ItemCopy) -> Result<(), BagsFull> {
        if self.worn.get(&slot) == Some(&item) {
            return Ok(());
        }
        if let Some(source) = self.find_carried(item) {
            return self.equip_from_bag(slot, item, source);
        }
        if let Some(source) = self.find_worn(item) {
            return self.equip_from_slot(slot, item, source);
        }
        self.has_missing_item = true;
        Ok(())
    }

    /// The old item goes to the bag slot that the new item leaves. A profession bag
    /// cannot take it.
    fn equip_from_bag(
        &mut self,
        slot: i32,
        item: ItemCopy,
        source: BagSlot,
    ) -> Result<(), BagsFull> {
        let general = self.general_bags.contains(&source.0);
        if !general {
            self.stow(slot)?;
        }
        self.carried.remove(&source);
        if let Some(old) = self.worn.insert(slot, item) {
            self.carried.insert(source, old);
        } else if general {
            self.free.insert(source);
        }
        self.moves.push(Move::Equip {
            source: ItemSlot::Bag(source.0, source.1),
            slot,
        });
        Ok(())
    }

    /// Two worn items change places only if the set saves both there.
    fn equip_from_slot(&mut self, slot: i32, item: ItemCopy, source: i32) -> Result<(), BagsFull> {
        let old = self.worn.get(&slot).copied();
        if old.is_some_and(|old| !self.saves(source, old)) {
            self.stow(slot)?;
        }
        self.worn.remove(&source);
        if let Some(old) = self.worn.insert(slot, item) {
            self.worn.insert(source, old);
        }
        self.moves.push(Move::Equip {
            source: ItemSlot::Equipment(source),
            slot,
        });
        Ok(())
    }

    /// Move the item of an equipment slot, if any, to the first free bag slot.
    fn stow(&mut self, slot: i32) -> Result<(), BagsFull> {
        let Some(&item) = self.worn.get(&slot) else {
            return Ok(());
        };
        let destination = self.free.pop_first().ok_or(BagsFull)?;
        self.worn.remove(&slot);
        self.carried.insert(destination, item);
        self.moves.push(Move::Stow { slot, destination });
        Ok(())
    }
}

fn apply_moves(sim: &mut SimState, moves: &[Move]) -> ChangedSlots {
    let mut changes = ChangedSlots::default();
    for planned in moves {
        match *planned {
            Move::Equip { source, slot } => equip_from_source(sim, source, slot, &mut changes),
            Move::Stow { slot, destination } => {
                stow_equipped_item(sim, slot, destination);
                changes.equipment.insert(slot);
                changes.bags.insert(destination.0);
            }
        }
    }
    changes
}

pub(in crate::c_api::item_spell) fn stow_equipped_item(
    sim: &mut SimState,
    slot: i32,
    destination: (i32, i32),
) {
    keep_bound(sim, slot);
    let item = sim
        .player
        .equipped_items
        .remove(&slot)
        .expect("a planned slot holds an item");
    let durability = sim.equipped_item_durability.remove(&slot);
    item_upgrade_eligibility::swap_locations(
        sim,
        ItemSlot::Equipment(slot),
        ItemSlot::Bag(destination.0, destination.1),
    );
    sim.inventory_mut()
        .insert_new_bag_item(destination, equipped_cursor_payload(item, durability));
}
