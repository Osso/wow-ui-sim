use crate::class_spellbook;
use crate::lua_api::globals::spellbook_data::{self, PROFESSION_LINES, SkillLineData};
use crate::lua_api::state::SimState;

pub struct BookTab {
    pub name: &'static str,
    pub icon: u32,
    pub spells: Vec<u32>,
}

/// General, then one tab for each skill line of the class with a known spell, as on Wrath
/// (INFERRED). The lines are those of `C_SpellBook`, except that General also has the known
/// profession spells and those that open a profession window: this book has no profession tab
/// (INFERRED).
pub fn book_tabs(sim: &SimState) -> Vec<BookTab> {
    let lines = spellbook_data::player_catalogue(sim);
    let (class_lines, professions) = lines.split_at(lines.len() - PROFESSION_LINES.len());
    let mut tabs = class_lines.iter().map(|line| book_tab(sim, line));
    let Some(mut general) = tabs.next() else {
        return Vec::new();
    };
    let known = professions.iter().flat_map(|line| known_spells(sim, line));
    general.spells.extend(known);
    let window_spells = spellbook_data::profession_window_spells(sim);
    general.spells.extend(window_spells);
    general
        .spells
        .sort_by_key(|&id| class_spellbook::book_order(id));
    general.spells.dedup();
    let filled = tabs.filter(|tab| !tab.spells.is_empty());
    std::iter::once(general).chain(filled).collect()
}

fn book_tab(sim: &SimState, line: &SkillLineData) -> BookTab {
    BookTab {
        name: line.name,
        icon: line.icon_id,
        spells: known_spells(sim, line).collect(),
    }
}

fn known_spells(sim: &SimState, line: &SkillLineData) -> impl Iterator<Item = u32> {
    let spells = line.spells.iter().map(|entry| entry.spell_id);
    spells.filter(|id| sim.known_spells.contains(id))
}

/// The one-based tab of the book that holds the spell.
pub(crate) fn tab_of_known_spell(sim: &SimState, spell_id: u32) -> Option<usize> {
    let tabs = book_tabs(sim);
    let index = tabs.iter().position(|tab| tab.spells.contains(&spell_id))?;
    Some(index + 1)
}
