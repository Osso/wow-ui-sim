use super::super::real::unit_secret_predicates::finish_possession_restricted;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
#[cfg(feature = "retail-12-1-5")]
pub(super) use sim_social::lua_api::globals::group_queries::relationships::retail_unit_in_any_group;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_social::lua_api::globals::group_queries::relationships::set_group_membership;
pub(crate) use sim_social::lua_api::globals::group_queries::relationships::set_unit_in_other_party;
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_get_available_roles;
#[cfg(feature = "client-wowforever")]
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_in_any_group;
#[cfg(classic_client_api)]
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_in_phase;
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_is_group_assistant;
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_is_group_leader;
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_is_owner_or_controller_of_unit;
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_is_pvp;
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_is_pvp_free_for_all;
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_is_raid_officer;
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_phase_reason;
pub(super) use sim_social::lua_api::globals::group_queries::relationships::unit_realm_relationship;

/// `UnitIsPossessed(unit)` / `UnitIsCharmed(unit)` — possession and charm are
/// not modeled in current SimState; only their secrecy is.
pub(super) fn unit_is_possessed(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    state.push(Val::Bool(false));
    finish_possession_restricted(state, &unit, 1)
}

pub(super) use super::super::real::party_ai::unit_in_party_is_ai;
