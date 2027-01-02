//! The followers of the player: `C_Garrison` queries and requests, and the host input for them.
//! Contract: docs/specs/garrison-state.md.

pub(in crate::c_api) mod abilities;
pub mod admin;
mod categories;
pub(in crate::c_api) mod identity;
pub(in crate::c_api) mod info;
mod links;
pub mod model;
pub(in crate::c_api) mod reads;
pub mod recruiter;
pub(in crate::c_api) mod requests;
pub(in crate::c_api) mod spell_effects;

use super::helpers::register_methods;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn};

const TABLES_AND_LINKS: &[(&str, RustFn)] = &[
    ("GetFollowerInfo", info::get_follower_info),
    ("GetFollowerLink", links::follower_link),
    ("GetFollowerLinkByID", links::follower_link_by_id),
    ("GetFollowerAbilityLink", links::ability_link),
];

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    for calls in [
        TABLES_AND_LINKS,
        abilities::CALLS,
        categories::CALLS,
        reads::CALLS,
        recruiter::CALLS,
        requests::CALLS,
    ] {
        register_methods(state, "C_Garrison", calls)?;
    }
    Ok(())
}
