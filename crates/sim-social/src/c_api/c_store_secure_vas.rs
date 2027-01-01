//! StoreSecure VAS lookups and operations, VERIFIED on Retail.

pub mod completion;
pub mod lookups;
pub mod purchase;
pub mod requests;
pub mod shop_queries;

use super::c_store_glue::Member;
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

pub(super) const INVALID_ARGUMENT: &str = "invalid argument";

/// Only the Classic clients have these (VERIFIED Mists, answer 148).
pub const CLASSIC_MEMBERS: &[Member] = &[
    (
        "GetCurrentRealmCategory",
        lookups::get_current_realm_category,
    ),
    (
        "GetCurrentRealmContentSet",
        lookups::get_current_realm_content_set,
    ),
];

pub fn pending_error(state: &mut LuaState, method: &str) -> LuaResult<()> {
    let message = borrow_state_mut(state)?.store_glue.pending_error.take();
    if let Some(message) = message {
        return Err(runtime_error(format!("{method}(): {message}")));
    }
    Ok(())
}
