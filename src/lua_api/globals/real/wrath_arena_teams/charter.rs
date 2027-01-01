//! The window of an arena charter that the player carries (`PetitionFrame.lua`).
use super::model::{Charter, TEAM_SIZES, slot_of_size};
use super::registrar::offer_of_item;
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::SimState;
use crate::lua_api::globals::real::interaction_dialogs::petition::{Petition, show_petition};
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn charter_petition(sim: &mut SimState, place: ItemSlot) -> Option<Petition> {
    let slot = offer_of_item(place.item_id(sim)?)?;
    let charter = sim.wrath_legacy.arena_teams.charters[slot].as_ref()?;
    let (title, signatures) = (charter.team_name.clone(), signer_names(charter));
    // `PetitionFrame_Update` adds the buyer to this number for the size in the title.
    let needed = TEAM_SIZES[slot] - 1;
    let petition = Petition::own_charter(sim, place, "arena", title, needed);
    Some(Petition {
        signatures,
        ..petition
    })
}

fn signer_names(charter: &Charter) -> Vec<String> {
    charter.signers.iter().map(|it| it.name.clone()).collect()
}

/// The charter of an own arena petition.
fn charter_of<'a>(sim: &'a mut SimState, petition: &Petition) -> Option<&'a mut Charter> {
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

/// An open window shows a new signature at once (INFERRED).
pub(super) fn refresh_open_charter(state: &mut LuaState) -> LuaResult<()> {
    let open = {
        let mut sim = borrow_state_mut(state)?;
        let petition = sim.interaction_dialogs.petition.clone();
        petition.and_then(|petition| {
            let signatures = signer_names(charter_of(&mut sim, &petition)?);
            Some(Petition {
                signatures,
                ..petition
            })
        })
    };
    match open {
        Some(petition) => show_petition(state, petition),
        None => Ok(()),
    }
}
