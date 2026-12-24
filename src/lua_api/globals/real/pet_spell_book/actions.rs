//! The packed 32-bit pet action: the tag is in bits 24-29, a spell or command ID in the low 24 bits.
//! Clean-room answer 162, points 2, 3 and 5.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::state::PetActionSlot;

const ID_MASK: u32 = 0x00FF_FFFF;
/// VERIFIED on Mists and Retail: the pet bar queries ignore the upper two bits.
const TAG_AND_ID_MASK: u32 = 0x3FFF_FFFF;

/// INFERRED: the tag of an ordinary ability. The pet book accepts the tags 1 and 8-17.
const ABILITY_TAG: u32 = 1;

/// INFERRED on PTR. UNKNOWN on Wrath, Era, Anniversary and Forever, which compare the low 24 bits.
const COMPARES_TAG: bool = ACTIVE.uses_retail_model() || matches!(ACTIVE, ClientProfile::Mists);

/// A command or a mode of the pet book.
pub(crate) struct PetCommand {
    /// Global string with the name; also the name token of the pet bar slot.
    pub name: &'static str,
    pub action: u32,
}

const fn command(name: &'static str, action: u32) -> PetCommand {
    PetCommand { name, action }
}

/// VERIFIED on Mists: these entries and this order follow the abilities in the pet book.
pub(crate) const BOOK_COMMANDS: [PetCommand; 7] = [
    command("PET_ACTION_ATTACK", 0x0700_0002),
    command("PET_ACTION_FOLLOW", 0x0700_0001),
    command("PET_ACTION_MOVE_TO", 0x0700_0004),
    command("PET_ACTION_WAIT", 0x0700_0000),
    command("PET_MODE_ASSIST", 0x0600_0003),
    command("PET_MODE_DEFENSIVE", 0x0600_0001),
    command("PET_MODE_PASSIVE", 0x0600_0000),
];

pub(crate) const fn ability_action(spell_id: u32) -> u32 {
    ABILITY_TAG << 24 | spell_id
}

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
