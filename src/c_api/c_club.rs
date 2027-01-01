//! Guild club streams/messages and opaque community membership.
pub use super::club_inputs::{receive_member, receive_member_removal};
#[cfg(community_api)]
use sim_social::c_api::c_club::MessageId;
#[cfg(community_api)]
use sim_social::c_api::c_club::build_message_id_table;
use sim_social::c_api::c_club::c_club_focus_members;
use sim_social::c_api::c_club::c_club_get_guild_club_id;
#[cfg(community_api)]
use sim_social::c_api::c_club::dynamic_message_id;
#[cfg(community_api)]
use sim_social::c_api::c_club::is_guild_stream_arg;
#[cfg(community_api)]
use sim_social::c_api::c_club::message_id_from_stack;
#[cfg(community_api)]
use sim_social::c_api::c_club::push_messages;
pub(crate) use sim_social::c_api::c_club::register_admin;
use sim_social::c_api::c_club::register_club_message_methods;
use sim_social::c_api::c_club::register_club_privilege_methods;
use sim_social::c_api::c_club::register_club_profile_methods;
use sim_social::c_api::c_club::register_club_stream_focus_methods;
#[cfg(community_api)]
use sim_social::c_api::c_club::resolved_guild_messages;
#[cfg(community_api)]
mod message_actions;

use super::helpers::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

pub(crate) fn register_club_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Club")?;
    super::club_members::register(state)?;
    register_club_status_methods(state, table_ref)?;
    register_club_stream_focus_methods(state, table_ref)?;
    register_club_profile_methods(state, table_ref)
}

fn register_club_status_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_club_privilege_methods(state, table_ref)?;
    super::club_unread::register(state, table_ref)?;
    register_club_message_methods(state, table_ref)?;
    register_club_readiness_methods(state, table_ref)?;
    Ok(())
}

fn register_club_readiness_methods(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, table_ref, "GetGuildClubId", c_club_get_guild_club_id)?;
    table_set_rust_fn_static(state, table_ref, "FocusMembers", c_club_focus_members)?;
    #[cfg(community_api)]
    message_actions::register(state, table_ref)?;
    Ok(())
}
