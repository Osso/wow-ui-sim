//! WM94 §2: `GetItemKey` composes the shared catalog item with the item-key
//! displayed-level override and required-level control.
//!
//! Retail/PTR/Forever `TooltipInfoDocumentation.lua:484` declare the getter.
//!
//! Modelled from WM94:
//! - a nonzero item level adds top-level `overrideItemLevel` and drives the
//!   producer's displayed level, whose working value is bounded to 1..=1300;
//! - a nonzero required level emits the simple requirement line
//!   (`ITEM_MIN_LEVEL`, numeric line type 5, integer `level`), combined with the
//!   item requirement by taking the greater value.
//!
//! UNKNOWN and therefore not published: the
//! `AUCTION_HOUSE_BUCKET_VARIATION_EQUIPMENT_TOOLTIP` eligibility branch, and any
//! item-name suffix record (no suffix table is modelled, so a supplied suffix
//! leaves the base name in place). The item requirement term is EMULATED from
//! the catalog `RequiredLevel`; the native separate requirement calculation is
//! not established.

use crate::c_api::tooltip_getter_args::{optional_signed, record_id, signed};
use crate::lua_api::globals::missing_surface::tooltip_info::tooltip_for_item_context;
use crate::lua_api::methods::{borrow_state, table_set};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use sim_items::c_api::c_tooltip_info_item_key::USAGE;
use sim_items::c_api::c_tooltip_info_item_key::item_with_working_level;
use sim_items::c_api::c_tooltip_info_item_key::publish_requirement;

pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetItemKey", get_item_key)
}

fn get_item_key(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = record_id(state, 1, USAGE)?;
    let level = signed(state, 2, USAGE)?.max(0).unsigned_abs();
    // The supplied suffix overrides the title formatter's suffix selection, but
    // no suffix record set is modelled (see the module note).
    let _suffix = signed(state, 3, USAGE)?;
    let required_level = optional_signed(state, 4, USAGE)?
        .unwrap_or(0)
        .max(0)
        .unsigned_abs();
    let Some(catalog_item) = borrow_state(state)?.item_info(item_id) else {
        return crate::c_api::tooltip_data::unknown_getter_failure();
    };
    let item = item_with_working_level(catalog_item, level);
    let tooltip = tooltip_for_item_context(state, item_id, Some(&item));
    if level != 0 {
        table_set(
            state,
            tooltip,
            "overrideItemLevel",
            Val::Num(f64::from(level)),
        );
    }
    publish_requirement(state, tooltip, catalog_item, required_level)?;
    state.push(tooltip);
    Ok(1)
}
