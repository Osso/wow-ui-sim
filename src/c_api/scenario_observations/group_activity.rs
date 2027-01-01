use super::register_methods;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_social::c_api::scenario_observations::group_activity::abandon_vote_cooldown;
use sim_social::c_api::scenario_observations::group_activity::delve_complete;
use sim_social::c_api::scenario_observations::group_activity::delve_in_progress;
use sim_social::c_api::scenario_observations::group_activity::invitations_allowed;
pub(super) use sim_social::c_api::scenario_observations::group_activity::supply;
use sim_social::c_api::scenario_observations::group_activity::teleport_out_of_delve;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_PartyInfo",
        &[
            // PartyInfoDocumentation.lua:35
            ("CanInvite", invitations_allowed),
            // PartyInfoDocumentation.lua:402
            ("IsDelveComplete", delve_complete),
        ],
    )?;
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        register_methods(
            state,
            "C_PartyInfo",
            &[
                ("IsDelveInProgress", delve_in_progress),
                ("DelveTeleportOut", teleport_out_of_delve),
                ("GetInstanceAbandonVoteCooldownTime", abandon_vote_cooldown),
            ],
        )?;
        crate::lua_api::globals::real::closest_unit_position::register(state)?;
        crate::lua_api::globals::real::closest_unit_position::register_game_object(state)?;
    }
    Ok(())
}
