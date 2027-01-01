pub use sim_base::lua_api::globals::spellbook_data::SkillLineData;
pub use sim_base::lua_api::globals::spellbook_data::SpellBookEntry;
pub use sim_base::lua_api::globals::spellbook_data::get_skill_line;
pub use sim_base::lua_api::globals::spellbook_data::num_skill_lines;
#[cfg(test)]
pub(crate) use sim_base::lua_api::globals::spellbook_data::player_catalogue;
pub(crate) use sim_base::lua_api::globals::spellbook_data::player_slot;
pub use sim_base::lua_api::globals::spellbook_data::profession_skill_line_for_spell;
#[cfg(test)]
pub(crate) use sim_base::lua_api::globals::spellbook_data::slot_at;
pub use sim_combat::lua_api::globals::spellbook_data::get_spell_at_slot;
pub(crate) use sim_combat::lua_api::globals::spellbook_data::held_book_slot;
