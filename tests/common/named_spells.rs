//! Spell names of a test for the `spellIdentifier` arguments of `C_Spell`.

use wow_ui_sim::lua_api::{WowLuaEnv, state::PetSpell};

/// Puts the spell in the pet book. A name finds only a known spell, and the player or the pet
/// of the test does not know a spell that has no record. The name replaces an older row.
pub fn name_spell(env: &WowLuaEnv, spell_id: u32, name: &str) {
    let mut sim = env.state().borrow_mut();
    sim.pet.spells.retain(|spell| spell.name != name);
    sim.pet.spells.push(PetSpell {
        spell_id,
        name: name.into(),
        ..PetSpell::default()
    });
}
