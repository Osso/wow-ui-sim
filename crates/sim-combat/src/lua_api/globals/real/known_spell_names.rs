use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use sim_base::lua_api::globals::real::known_spell_names::Row;
use sim_base::lua_api::globals::real::known_spell_names::find_by_text;

/// [`known_spell_for_text`] for the pet book, which shows the names of its own rows.
pub(crate) fn pet_spell_for_text(state: &LuaState, text: &str) -> Option<u32> {
    let sim = borrow_state(state).ok()?;
    let spells = sim.pet.spells.iter();
    let rows: Vec<Row> = spells
        .map(|spell| (spell.spell_id, &*spell.name, &*spell.subtext))
        .collect();
    find_by_text(&rows, text)
}
