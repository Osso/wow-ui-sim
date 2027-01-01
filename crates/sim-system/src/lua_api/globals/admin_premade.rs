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

// ── Premade listings ──────────────────────────────────────────────────────────

pub fn add_premade_listing(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::state_types::PremadeListing;
    let name = String::from_stack(state, 1)?;
    let comment = String::from_stack(state, 2)?;
    let activity_id = u32::from_stack(state, 3)?;
    let num = i32::from_stack(state, 4)?;
    let max = i32::from_stack(state, 5)?;
    let mut st = borrow_state_mut(state)?;
    let id = st.world.premade_listings.len() as u32 + 1;
    let mut listing = PremadeListing {
        search_result_id: id,
        name,
        comment,
        leader_name: "Player".to_string(),
        activity_id,
        max_members: max,
        party_guid: format!("Party-3-0000-1234-{:08X}", id),
        ..Default::default()
    };
    listing.set_num_members(num);
    st.world.premade_listings.push(listing);
    drop(st);
    state.push(Val::Num(id as f64));
    Ok(1)
}

pub fn clear_premade_listings(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.world.premade_listings.clear();
    Ok(0)
}
