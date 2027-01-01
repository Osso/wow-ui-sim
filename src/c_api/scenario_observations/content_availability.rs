use super::register_methods;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_loading::c_api::scenario_observations::content_availability::can_use_pvp;
use sim_loading::c_api::scenario_observations::content_availability::register_campaigninfo;
use sim_loading::c_api::scenario_observations::content_availability::register_clubfinder;
use sim_loading::c_api::scenario_observations::content_availability::register_covenantsanctumui;
use sim_loading::c_api::scenario_observations::content_availability::register_craftingorders;
use sim_loading::c_api::scenario_observations::content_availability::register_delvesui;
use sim_loading::c_api::scenario_observations::content_availability::register_immersiveinteraction;
use sim_loading::c_api::scenario_observations::content_availability::register_invasioninfo;
use sim_loading::c_api::scenario_observations::content_availability::register_raidlocks;
pub(super) use sim_loading::c_api::scenario_observations::content_availability::supply;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_clubfinder(state)?;
    register_covenantsanctumui(state)?;
    register_invasioninfo(state)?;
    register_immersiveinteraction(state)?;
    register_raidlocks(state)?;
    register_campaigninfo(state)?;
    register_craftingorders(state)?;
    register_delvesui(state)?;
    register_methods(state, "C_LFGInfo", &[("CanPlayerUsePVP", can_use_pvp)])?;
    super::covenant_renown::register(state)
}
