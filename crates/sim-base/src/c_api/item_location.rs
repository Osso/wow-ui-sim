//! Shared ItemLocation parsing and host evidence for R88s inventory bounds.

use std::collections::HashSet;

use crate::lua_api::methods::table_get;
use crate::lua_api::state::{CursorItemOrigin, SimState};
use rilua::Val;
use rilua::vm::state::LuaState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ItemSlot {
    Bag(i32, i32),
    Equipment(i32),
}

impl ItemSlot {
    pub fn item_id(self, sim: &SimState) -> Option<u32> {
        match self {
            Self::Bag(bag, slot) => sim.bag_items.get(&(bag, slot)).map(|item| item.item_id),
            Self::Equipment(slot) => sim
                .player
                .equipped_items
                .get(&slot)
                .map(|item| item.item_id)
                .or_else(|| {
                    sim.bag_info
                        .values()
                        .find(|bag| bag.inventory_slot == Some(slot))
                        .and_then(|bag| bag.item_id)
                }),
        }
    }

    pub fn cursor_origin(self) -> CursorItemOrigin {
        match self {
            Self::Bag(bag, slot) => CursorItemOrigin::Bag { bag, slot },
            Self::Equipment(slot) => CursorItemOrigin::Equipped { slot },
        }
    }
}

/// Explicit inputs; no simulator producer supplies native inventory state.
#[derive(Debug, Clone, Default)]
pub struct R88sInventoryInputs {
    /// Host-supplied native player-inventory entry count. `None` is UNKNOWN.
    pub inventory_count: Option<i32>,
    /// Host-supplied native inventory-mode state. `None` is UNKNOWN.
    pub inventory_mode_active: Option<bool>,
    /// Host observations for special equipment slots when mode is active.
    /// Missing slots are UNKNOWN and reject.
    pub available_special_equipment_slots: HashSet<i32>,
}

/// Keep the integral-number parser for APIs outside the R88s shared path.
pub fn read_numeric_item_slot(state: &mut LuaState, location: Val) -> Option<ItemSlot> {
    if !matches!(location, Val::Table(_)) {
        return None;
    }

    let equipment = table_get(state, location, "equipmentSlotIndex");
    let bag = table_get(state, location, "bagID");
    let slot = table_get(state, location, "slotIndex");
    match (equipment, bag, slot) {
        (Val::Num(equipment), Val::Nil, Val::Nil) => {
            read_integral(equipment).map(ItemSlot::Equipment)
        }
        (Val::Nil, Val::Num(bag), Val::Num(slot)) => {
            Some(ItemSlot::Bag(read_integral(bag)?, read_integral(slot)?))
        }
        _ => None,
    }
}

fn read_integral(number: f64) -> Option<i32> {
    let in_range = number >= f64::from(i32::MIN) && number <= f64::from(i32::MAX);
    (in_range && number.fract() == 0.0).then_some(number as i32)
}
