//! `C_Heirloom` class/spec filters, item predicate and pending-upgrade action.
//!
//! `C_Heirloom` predates `Blizzard_APIDocumentationGenerated`: no pinned
//! profile declares the namespace, so the evidence is the pinned consumer.
//!
//! - `Blizzard_Collections/Classic/Blizzard_HeirloomCollection.lua` reads the
//!   numeric class/spec pair at lines 22, 277, 539, 694 and 699 and writes it
//!   at lines 26, 32, 545, 557 and 706. `UNSPECIFIED_CLASS_FILTER` and
//!   `UNSPECIFIED_SPEC_FILTER` are both `0`
//!   (`Blizzard_ClassMenu/Blizzard_ClassMenu.lua:1-2`).
//! - `Blizzard_Collections/Classic/Blizzard_HeirloomCollection.lua:74-78`
//!   reads `IsPendingHeirloomUpgrade()` and calls `UpgradeHeirloom(itemID)`.
//! - `Blizzard_UIPanels_Game/Mainline/MerchantFrame.lua:360` and
//!   `Blizzard_UIPanels_Game/Vanilla/MerchantFrame.lua:262` call
//!   `IsItemHeirloom(itemID)`.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;

pub(crate) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table,
        "GetClassAndSpecFilters",
        get_class_and_spec_filters,
    )?;
    table_set_rust_fn_static(
        state,
        table,
        "SetClassAndSpecFilters",
        set_class_and_spec_filters,
    )?;
    table_set_rust_fn_static(state, table, "IsItemHeirloom", is_item_heirloom)?;
    if filters::applies() {
        list::register(state, table)?;
    }
    upgrades::register(state, table)
}

fn get_class_and_spec_filters(state: &mut LuaState) -> LuaResult<u32> {
    let (class_filter, spec_filter) = {
        let sim = borrow_state(state)?;
        (sim.heirloom_class_filter, sim.heirloom_spec_filter)
    };
    state.push(Val::Num(class_filter as f64));
    state.push(Val::Num(spec_filter as f64));
    Ok(2)
}

fn set_class_and_spec_filters(state: &mut LuaState) -> LuaResult<u32> {
    let class_filter = i32::from_stack(state, 1)?;
    let spec_filter = i32::from_stack(state, 2)?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.heirloom_class_filter = class_filter;
        sim.heirloom_spec_filter = spec_filter;
    }
    Ok(0)
}

fn is_item_heirloom(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let is_heirloom = borrow_state(state)?
        .world
        .heirlooms
        .iter()
        .any(|heirloom| heirloom.item_id == item_id);
    state.push(Val::Bool(is_heirloom));
    Ok(1)
}

// Retail Collections Mainline/Blizzard_HeirloomCollection.lua:71–84.
pub(crate) fn create_heirloom(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let bag = receive_heirloom_copy(&mut *borrow_state_mut(state)?, item_id);
    if let Some(bag) = bag {
        super::new_items::publish_bag_receipt(state, bag)?;
    }
    Ok(0)
}

fn receive_heirloom_copy(sim: &mut SimState, item_id: u32) -> Option<i32> {
    let known = sim
        .world
        .heirlooms
        .iter()
        .any(|entry| entry.item_id == item_id);
    if !known || !sim.world.collected_heirlooms.contains(&item_id) {
        return None;
    }
    // INFERRED (R88h247): pick the first available general carried slot.
    sim.inventory_mut().receive_bag_item(BagItem {
        item_id,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
        owned_identity: None,
    })
}

pub(crate) mod filters;
mod list;
pub(crate) mod upgrades;
