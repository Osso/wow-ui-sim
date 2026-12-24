//! The Mists spellbook of the player: the tabs of `data/spellbook/mists.tsv` for the class,
//! filled from the known spells. See `docs/specs/spell-usability.md`.

use super::{BLACKSMITHING_LINE, MINING_LINE, SkillLineData, SpellBookEntry, passive, spell};
use crate::class_spellbook::{self, Tab};
use crate::lua_api::state::SimState;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, PartialEq, Eq, Hash)]
struct Line {
    name: &'static str,
    icon_id: u32,
    spec_id: Option<i32>,
    off_spec_id: Option<i32>,
    spells: Vec<u32>,
}

/// General, the class, the active specialization, the other specializations, the
/// professions.
pub(super) fn player_book(sim: &SimState) -> &'static [SkillLineData] {
    let active = sim.player.active_spec_index;
    let mut lines = Vec::new();
    let mut off_spec_lines = Vec::new();
    for (tab, specialization, spells) in class_spellbook::mists_tabs(sim.player.class_index) {
        if specialization == 0 || specialization == active {
            lines.push(known_line(sim, tab, spells));
        } else {
            off_spec_lines.push(off_spec_line(sim, tab, specialization, spells));
        }
    }
    add_unlisted_spells(sim, &mut lines);
    lines.append(&mut off_spec_lines);
    intern(lines)
}

fn line(tab: &Tab, spells: impl Iterator<Item = u32>) -> Line {
    Line {
        name: tab.name,
        icon_id: tab.icon.parse().expect("spellbook table: icon file ID"),
        spec_id: tab.spec_id,
        off_spec_id: None,
        spells: sorted_by_name(spells),
    }
}

fn known_line(sim: &SimState, tab: &Tab, spells: impl Iterator<Item = u32>) -> Line {
    line(tab, spells.filter(|id| sim.known_spells.contains(id)))
}

/// The spells that the player has after a change to the specialization of the tab.
fn off_spec_line(
    sim: &SimState,
    tab: &Tab,
    specialization: i32,
    spells: impl Iterator<Item = u32>,
) -> Line {
    let kit = class_spellbook::kit_of_specialization(sim, specialization);
    Line {
        off_spec_id: tab.spec_id,
        ..line(tab, spells.filter(|id| kit.contains(id)))
    }
}

/// General, the first line, also has each known spell that no other line has.
fn add_unlisted_spells(sim: &SimState, lines: &mut [Line]) {
    let professions = [BLACKSMITHING_LINE, MINING_LINE];
    let listed: HashSet<u32> = lines
        .iter()
        .flat_map(|line| line.spells.iter().copied())
        .chain(
            professions
                .iter()
                .flat_map(|line| line.spells)
                .map(|entry| entry.spell_id),
        )
        .collect();
    let Some(general) = lines.first_mut() else {
        return;
    };
    let unlisted = sim.known_spells.iter().filter(|id| !listed.contains(*id));
    let spells = general.spells.iter().chain(unlisted).copied();
    general.spells = sorted_by_name(spells);
}

fn sorted_by_name(spells: impl Iterator<Item = u32>) -> Vec<u32> {
    let mut spells: Vec<u32> = spells.collect();
    spells.sort_by_key(|&id| (crate::spells::get_spell(id).map_or("", |s| s.name), id));
    spells.dedup();
    spells
}

fn entry(spell_id: u32) -> SpellBookEntry {
    if class_spellbook::spell(spell_id).is_some_and(|known| known.passive) {
        passive(spell_id)
    } else {
        spell(spell_id)
    }
}

fn skill_line(line: &Line) -> SkillLineData {
    let spells: Vec<_> = line.spells.iter().map(|&id| entry(id)).collect();
    SkillLineData {
        name: line.name,
        icon_id: line.icon_id,
        spec_id: line.spec_id,
        off_spec_id: line.off_spec_id,
        spells: spells.leak(),
    }
}

/// The catalogue users hold `&'static` lines. Each different book stays in memory
/// once; a session has as many books as the player has changes of spells.
fn intern(lines: Vec<Line>) -> &'static [SkillLineData] {
    type Books = HashMap<Vec<Line>, &'static [SkillLineData]>;
    static BOOKS: OnceLock<Mutex<Books>> = OnceLock::new();
    let mut books = BOOKS.get_or_init(Mutex::default).lock().expect("books");
    if let Some(book) = books.get(&lines) {
        return *book;
    }
    let mut built: Vec<_> = lines.iter().map(skill_line).collect();
    built.extend([BLACKSMITHING_LINE, MINING_LINE]);
    let book: &'static [SkillLineData] = built.leak();
    books.insert(lines, book);
    book
}
