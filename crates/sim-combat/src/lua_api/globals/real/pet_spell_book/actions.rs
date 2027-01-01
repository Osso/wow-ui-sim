//! The packed 32-bit pet action: the tag is in bits 24-29, a spell or command ID in the low 24 bits.
//! Clean-room answer 162, points 2, 3 and 5.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::PetActionSlot;
pub(crate) use sim_base::lua_api::globals::real::pet_spell_book::actions::BOOK_COMMANDS;
pub(crate) use sim_base::lua_api::globals::real::pet_spell_book::actions::ability_action;

const ID_MASK: u32 = 0x00FF_FFFF;
/// VERIFIED on Mists and Retail: the pet bar queries ignore the upper two bits.
const TAG_AND_ID_MASK: u32 = 0x3FFF_FFFF;

/// INFERRED on PTR. UNKNOWN on Wrath, Era, Anniversary and Forever, which compare the low 24 bits.
const COMPARES_TAG: bool = ACTIVE.uses_retail_model() || matches!(ACTIVE, ClientProfile::Mists);

/// Is `stored` the pet action that a caller asks for?
pub(crate) fn is_same_action(stored: u32, asked: u32) -> bool {
    let mask = if COMPARES_TAG {
        TAG_AND_ID_MASK
    } else {
        ID_MASK
    };
    stored & mask == asked & mask
}

pub(crate) fn holds_action(slot: &PetActionSlot, asked: u32) -> bool {
    slot_action(slot).is_some_and(|stored| is_same_action(stored, asked))
}

/// The stored action of a pet bar slot. `None`: the simulator has no value for it.
fn slot_action(slot: &PetActionSlot) -> Option<u32> {
    if !slot.has_action {
        // VERIFIED on Mists and Retail: a stored zero can match.
        return COMPARES_TAG.then_some(0);
    }
    if slot.packed_action != 0 {
        return Some(slot.packed_action);
    }
    if let Some(spell_id) = slot.spell_id {
        return Some(ability_action(spell_id));
    }
    let name = slot.name.as_deref().filter(|_| COMPARES_TAG)?;
    let command = BOOK_COMMANDS.iter().find(|command| command.name == name)?;
    Some(command.action)
}
