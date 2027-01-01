use crate::c_api::item_location::ItemSlot;
use crate::c_api::new_items;
use crate::c_api::owned_stock::refresh_changed_slots;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeSet;

#[derive(Default)]
pub struct ChangedSlots {
    pub bags: BTreeSet<i32>,
    pub equipment: BTreeSet<i32>,
}

impl From<ItemSlot> for ChangedSlots {
    fn from(slot: ItemSlot) -> Self {
        let mut changes = Self::default();
        match slot {
            ItemSlot::Bag(bag, _) => changes.bags.insert(bag),
            ItemSlot::Equipment(slot) => changes.equipment.insert(slot),
        };
        changes
    }
}

pub fn publish_changes(state: &mut LuaState, changes: ChangedSlots) -> LuaResult<()> {
    refresh_changed_slots(state)?;
    for slot in changes.equipment {
        // VERIFIED (clean room 172, Retail and Mists): the boolean says that the slot is empty.
        let is_empty = !crate::lua_api::methods::borrow_state(state)?
            .player
            .equipped_items
            .contains_key(&slot);
        dispatch_event_now(
            state,
            "PLAYER_EQUIPMENT_CHANGED",
            &[Val::Num(f64::from(slot)), Val::Bool(is_empty)],
        )?;
    }
    new_items::publish_bag_receipts(state, changes.bags)
}
