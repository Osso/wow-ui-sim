use crate::client_profile::ACTIVE;
pub use sim_base::lua_api::globals::spellbook_data::SkillLineData;
pub use sim_base::lua_api::globals::spellbook_data::SpellBookEntry;
pub(crate) use sim_base::lua_api::globals::spellbook_data::catalogue_for_lua;
pub(crate) use sim_base::lua_api::globals::spellbook_data::find_catalogue_slot;
pub(crate) use sim_base::lua_api::globals::spellbook_data::flyouts;
use sim_base::lua_api::globals::spellbook_data::has_no_book_item;
use sim_base::lua_api::globals::spellbook_data::is_of_abandoned_profession;
#[cfg(feature = "retail-12-1-5")]
pub(crate) use sim_base::lua_api::globals::spellbook_data::learned_level;
pub(crate) use sim_base::lua_api::globals::spellbook_data::line_at;
pub(crate) use sim_base::lua_api::globals::spellbook_data::line_offset;
pub(crate) use sim_base::lua_api::globals::spellbook_data::player_catalogue;
pub(crate) use sim_base::lua_api::globals::spellbook_data::player_item;
pub(crate) use sim_base::lua_api::globals::spellbook_data::player_knows_spell;
pub(crate) use sim_base::lua_api::globals::spellbook_data::player_slot;
pub use sim_base::lua_api::globals::spellbook_data::profession_skill_line_for_spell;
pub(crate) use sim_base::lua_api::globals::spellbook_data::slot_at;
pub(crate) use sim_base::lua_api::globals::spellbook_data::spell_metadata;
pub(crate) use sim_base::lua_api::globals::spellbook_data::split_spell_subtext;
use sim_base::lua_api::globals::spellbook_data::talent_spells;

#[cfg(feature = "retail-12-1-5")]
pub mod retail;

#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod class_book;

/// The lines of the class without those of its specializations.
#[cfg(feature = "retail-12-1-5")]
pub(crate) fn class_lines(
    sim: &crate::lua_api::state::SimState,
    class: &str,
) -> impl Iterator<Item = &'static SkillLineData> {
    let lines = player_catalogue(sim).iter();
    lines.filter(move |line| line.name == class)
}

/// The tabs of the class are between General and the professions.
#[cfg(feature = "client-wowforever")]
pub(crate) fn class_lines(
    sim: &crate::lua_api::state::SimState,
    _class: &str,
) -> impl Iterator<Item = &'static SkillLineData> {
    let book = player_catalogue(sim);
    book[1..book.len() - class_book::PROFESSION_LINES.len()].iter()
}

/// Whether the book has the spell as `FUTURESPELL`.
pub(crate) fn is_future_spell(lines: &[SkillLineData], spell_id: u32) -> bool {
    let mut entries = lines.iter().flat_map(|line| line.spells);
    entries.any(|entry| entry.spell_id == spell_id && entry.is_future())
}

/// The spells that the player's book lists as his: no `FUTURESPELL`, no off-spec line and no
/// abandoned profession, whose line stays in the catalogue.
fn held_book_spells(sim: &crate::lua_api::state::SimState) -> impl Iterator<Item = u32> {
    let lines = player_catalogue(sim).iter();
    lines
        .filter(|line| line.off_spec_id.is_none())
        .flat_map(|line| line.spells)
        .filter(|entry| !entry.is_future() && !entry.is_flyout())
        .map(|entry| entry.spell_id)
        .filter(move |&spell_id| !is_of_abandoned_profession(sim, spell_id))
}

/// The book list: whether the player's book has the spell as a normal item. An override of a known
/// spell has no item (clean room answer 300).
pub(crate) fn book_has_spell(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    let is_held = held_book_spells(sim).any(|held| held == spell_id);
    if !ACTIVE.separates_known_and_book_spells() {
        return is_held;
    }
    let base = crate::c_api::spell_overrides::overridden_spell(sim, spell_id);
    if !player_knows_spell(sim, spell_id) || base.is_some_and(|base| player_knows_spell(sim, base))
    {
        return false;
    }
    is_held || has_hidden_item(sim, spell_id) || has_unlisted_item(sim, spell_id)
}

/// A known spell of a flyout has an item that the book of Retail hides, and the book list ignores that
/// (VERIFIED, clean room answer 712).
fn has_hidden_item(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    flyouts::is_member(spell_id) && !has_no_book_item(sim, spell_id)
}

/// Retail and PTR have a fixed catalogue: a learned spell or a talent spell that no line lists
/// counts as an item (INFERRED: the native book gives it one). A spell of an imported bar does not. The books of the other clients list each learned
/// spell.
fn has_unlisted_item(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    let is_learned = || {
        sim.known_spells.contains(&spell_id) || talent_spells(sim).any(|spell| spell == spell_id)
    };
    !crate::client_profile::LEARNS_FROM_CLASS_DATA
        && !has_no_book_item(sim, spell_id)
        && !book_shows_spell(sim, spell_id)
        && is_learned()
}

/// Whether the book has the spell in any item, also in a flyout.
pub(crate) fn book_shows_spell(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    let lines = player_catalogue(sim);
    find_catalogue_slot(lines, spell_id).is_some() || flyouts::slot_with(lines, spell_id).is_some()
}

/// The slot of the spell in the player's book, if the book shows it as his: see
/// [`held_book_spells`].
pub fn held_book_slot(sim: &crate::lua_api::state::SimState, spell_id: u32) -> Option<i32> {
    let lines = player_catalogue(sim).iter();
    let index = lines
        .flat_map(|line| line.spells.iter().map(move |entry| (line, entry)))
        .position(|(line, entry)| {
            entry.spell_id == spell_id && line.off_spec_id.is_none() && !entry.is_future()
        })?;
    book_has_spell(sim, spell_id).then_some(index as i32 + 1)
}

#[cfg(test)]
mod text_tests;
