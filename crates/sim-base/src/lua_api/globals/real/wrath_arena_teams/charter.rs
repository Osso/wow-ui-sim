//! The window of an arena charter that the player carries (`PetitionFrame.lua`).
use super::model::Charter;
use super::model::slot_of_size;
use crate::lua_api::SimState;
use crate::lua_api::globals::real::interaction_dialogs::petition::Petition;

/// The charter of an own arena petition.
pub fn charter_of<'a>(sim: &'a mut SimState, petition: &Petition) -> Option<&'a mut Charter> {
    if petition.petition_type != "arena" || !petition.is_originator {
        return None;
    }
    let slot = slot_of_size(petition.min_signatures + 1)?;
    sim.wrath_legacy.arena_teams.charters[slot].as_mut()
}

/// The window renamed the petition, so the team will have the new name.
pub(crate) fn rename_charter(sim: &mut SimState, petition: &Petition) {
    if let Some(charter) = charter_of(sim, petition) {
        charter.team_name = petition.title.clone();
    }
}
