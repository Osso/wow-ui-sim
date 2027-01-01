//! Explicit host inputs for club member events; no fabricated live server.
use super::club_members::{fire_member_event, sync_guild};
use super::club_model::Member;
use crate::lua_api::WowLuaEnv;
use rilua::LuaApiMut;
use sim_social::c_api::club_inputs::classify_changes;
use sim_social::c_api::club_inputs::remove_member_snapshot;
use sim_social::c_api::club_inputs::store_member_snapshot;
use sim_social::c_api::club_inputs::validate_member;

/// Apply a server/fixture member snapshot before synchronous listeners run.
/// INFERRED: identical snapshots are silent; changed presence/role publish their
/// specific events, other changed fields publish MEMBER_UPDATED. Invitations
/// disappear on membership arrival, never merely because they were sent.
pub fn receive_member(env: &WowLuaEnv, club_id: &str, mut member: Member) -> crate::Result<()> {
    validate_member(&member)?;
    let mut lua = env.lua.borrow_mut();
    sync_guild(lua.state_mut())?;
    let previous = store_member_snapshot(&mut env.state().borrow_mut(), club_id, &mut member)?;
    for (event, detail) in classify_changes(previous.as_ref(), &member) {
        fire_member_event(lua.state_mut(), event, club_id, &member.id, detail);
    }
    Ok(())
}

/// Apply a member departure. Unknown IDs are idempotent, unknown clubs are errors.
pub fn receive_member_removal(
    env: &WowLuaEnv,
    club_id: &str,
    member_id: &str,
) -> crate::Result<()> {
    let mut lua = env.lua.borrow_mut();
    sync_guild(lua.state_mut())?;
    let removed = remove_member_snapshot(&mut env.state().borrow_mut(), club_id, member_id)?;
    if removed.is_some() {
        fire_member_event(
            lua.state_mut(),
            "CLUB_MEMBER_REMOVED",
            club_id,
            member_id,
            None,
        );
    }
    Ok(())
}
