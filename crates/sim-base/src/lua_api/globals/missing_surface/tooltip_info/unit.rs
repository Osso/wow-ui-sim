use crate::lua_api::globals::unit_api::{active_group_member_index, canonical_unit};
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::PartyMember;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;

pub fn active_party_member<'a>(sim: &'a SimState, unit: &str) -> Option<&'a PartyMember> {
    let idx = active_group_member_index(sim, unit)?;
    sim.party_members.get(idx)
}

pub fn unit_guid(state: &LuaState, unit: &str) -> Option<String> {
    let sim = borrow_state(state).ok()?;
    match canonical_unit(&sim, unit) {
        "player" => Some(sim.player.guid.clone()),
        "pet" => existing_guid_for_unit(&sim, "pet"),
        "target" => sim
            .current_target
            .as_ref()
            .map(|target| target.guid.clone()),
        "focus" => sim.current_focus.as_ref().map(|target| target.guid.clone()),
        other => active_party_member(&sim, other).map(|member| member.guid.clone()),
    }
}
