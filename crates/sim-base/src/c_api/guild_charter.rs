use crate::lua_api::globals::real::interaction_dialogs::petition::Petition;
#[cfg(feature = "client-wrath")]
use crate::lua_api::globals::real::wrath_arena_teams::charter;
use crate::lua_api::state::SimState;

/// The window renamed the petition, so the guild or the team will have the new name.
pub fn rename_charter(sim: &mut SimState, petition: &Petition) {
    #[cfg(feature = "client-wrath")]
    charter::rename_charter(sim, petition);
    if petition.petition_type == "guild"
        && let Some(name) = sim.world.guild_charter_name.as_mut()
    {
        name.clone_from(&petition.title);
    }
}
