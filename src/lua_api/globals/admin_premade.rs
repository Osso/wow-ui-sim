//! Rilua A_Admin handlers — Premade listings.
//!
//! Extracted from rilua_admin_world.rs per the 750-line file cap and to keep
//! each sub-module focused on a single concern. The parent entry
//! point in admin.rs imports these as pub(super) and weaves
//! them into the A_Admin TableBuilder chain.

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(super) use sim_system::lua_api::globals::admin_premade::add_premade_listing;
pub(super) use sim_system::lua_api::globals::admin_premade::clear_premade_listings;

pub(super) fn update_premade_listing(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::stack_val;
    let result_id = u32::from_stack(state, 1)?;
    let field = String::from_stack(state, 2)?;
    let value = stack_val(state, 3);
    let mut st = borrow_state_mut(state)?;
    let Some(listing) = st
        .world
        .premade_listings
        .iter_mut()
        .find(|l| l.search_result_id == result_id)
    else {
        return Ok(0);
    };
    let changed = match (field.as_str(), value) {
        ("numMembers", Val::Num(n)) if listing.num_members() != n as i32 => {
            listing.set_num_members(n as i32);
            true
        }
        ("isDelisted", Val::Bool(b)) if listing.is_delisted != b => {
            listing.is_delisted = b;
            true
        }
        _ => false,
    };
    drop(st);
    if changed {
        crate::c_api::c_lfg_list_search::notify_listing_changed(state, result_id)?;
    }
    Ok(0)
}
