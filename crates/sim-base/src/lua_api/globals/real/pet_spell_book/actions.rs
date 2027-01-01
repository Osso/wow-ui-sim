/// INFERRED: the tag of an ordinary ability. The pet book accepts the tags 1 and 8-17.
const ABILITY_TAG: u32 = 1;

/// A command or a mode of the pet book.
pub struct PetCommand {
    /// Global string with the name; also the name token of the pet bar slot.
    pub name: &'static str,
    pub action: u32,
}

const fn command(name: &'static str, action: u32) -> PetCommand {
    PetCommand { name, action }
}

/// VERIFIED on Mists: these entries and this order follow the abilities in the pet book.
pub const BOOK_COMMANDS: [PetCommand; 7] = [
    command("PET_ACTION_ATTACK", 0x0700_0002),
    command("PET_ACTION_FOLLOW", 0x0700_0001),
    command("PET_ACTION_MOVE_TO", 0x0700_0004),
    command("PET_ACTION_WAIT", 0x0700_0000),
    command("PET_MODE_ASSIST", 0x0600_0003),
    command("PET_MODE_DEFENSIVE", 0x0600_0001),
    command("PET_MODE_PASSIVE", 0x0600_0000),
];

pub const fn ability_action(spell_id: u32) -> u32 {
    ABILITY_TAG << 24 | spell_id
}
