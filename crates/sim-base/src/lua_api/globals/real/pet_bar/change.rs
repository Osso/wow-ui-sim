use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::create_string;
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::PetActionSlot;
use crate::lua_api::state::PetState;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The unit "pet" leaves and the pet events follow. Nothing without a pet.
pub fn dismiss_pet(state: &mut LuaState) -> LuaResult<()> {
    let is_new_book = {
        let mut sim = borrow_state_mut(state)?;
        if !sim.pet.is_present() {
            return Ok(());
        }
        replace_pet(&mut sim, PetState::default())
    };
    publish_pet_change(state, is_new_book)
}

/// Empties the pet bar. The companion pet is a different unit and stays. The result: are the
/// abilities in the pet spellbook different now?
pub fn replace_pet(sim: &mut SimState, pet: PetState) -> bool {
    let is_new_book = sim.pet.spells != pet.spells;
    sim.usability_watch.mark_dirty();
    sim.pet_actions.fill(PetActionSlot::default());
    *sim.pet = PetState {
        summoned_battle_pet_guid: sim.pet.summoned_battle_pet_guid.take(),
        ..pet
    };
    is_new_book
}

/// VERIFIED on Mists (clean-room answer 161): `PET_UI_CLOSE` only for a new hunter pet, then
/// `UNIT_PET` and `PET_BAR_UPDATE`. `PET_UI_UPDATE` comes from a separate update of a present pet,
/// after `PET_BAR_UPDATE`. INFERRED: the same on the other clients, and one bar update for both.
/// UNKNOWN: the position of `SPELLS_CHANGED`, which the spellbook needs to drop the old rows.
pub fn publish_pet_change(state: &mut LuaState, is_new_book: bool) -> LuaResult<()> {
    let (is_present, is_hunter_pet) = {
        let sim = borrow_state(state)?;
        (sim.pet.is_present(), sim.has_hunter_pet())
    };
    if is_hunter_pet {
        fire_named_event_state(state, "PET_UI_CLOSE", &[]);
    }
    let owner = create_string(state, "player");
    fire_named_event_state(state, "UNIT_PET", &[owner]);
    fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    if is_present {
        fire_named_event_state(state, "PET_UI_UPDATE", &[]);
    }
    if is_new_book {
        fire_named_event_state(state, "SPELLS_CHANGED", &[]);
    }
    Ok(())
}
