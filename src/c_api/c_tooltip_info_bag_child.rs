//! Bag-child item selection over the existing ItemChildEquipment snapshot.
//!
//! Retail/PTR/Forever TooltipInfoDocumentation.lua:154 declares the getter.
//! Selection composes modeled bag state with the generated child-equipment rows;
//! it does not claim native item-variant or exceptional-argument parity.

use crate::c_api::number_argument::read_enum_number;
use crate::c_api::tooltip_getter_args::slot_number;
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_item_context;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};

const USAGE: &str =
    "Usage: local data = C_TooltipInfo.GetBagItemChild(bagIndex, slotIndex, equipSlotIndex)";

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetBagItemChild", get_bag_item_child)
}

fn get_bag_item_child(state: &mut LuaState) -> LuaResult<u32> {
    let bag = read_enum_number(state, 1, USAGE)?;
    let slot = slot_number(state, 2, USAGE)?;
    let equip_slot = slot_number(state, 3, USAGE)?;
    let item = {
        let sim = borrow_state(state)?;
        sim.inventory()
            .get_bag_item(bag, slot)
            .and_then(|(parent, _)| sim.item_children.get(&parent))
            .and_then(|rows| {
                rows.iter()
                    .find(|row| i64::from(row.slot_index) == i64::from(equip_slot) - 1)
            })
            .map(|row| row.child_item_id)
            .and_then(|id| Some((id, sim.item_info(id)?)))
    };
    let Some((id, item)) = item else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    let tooltip = tooltip_for_item_context(state, id, Some(item));
    state.push(tooltip);
    Ok(1)
}
