//! Wrath's spellbook: known-spell membership, in the tabs of the spell catalog.

use std::collections::BTreeMap;
use std::ffi::{CStr, CString};
use std::sync::OnceLock;

use super::wrath_spell_slots::{SpellSlot, has_supplied_book};
pub(crate) use crate::class_spellbook as catalog;
use crate::class_spellbook::parse_rank;
use crate::lua_api::globals::real::texture_result::file_path;
use crate::lua_api::globals::spellbook_data::profession_window_spells;
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use crate::spells;
use rilua::Val;
use rilua::vm::state::LuaState;

pub fn numeric_argument(state: &LuaState, argument: i32) -> Option<f64> {
    match stack_val(state, argument) {
        Val::Num(number) => Some(number),
        Val::Str(reference) => {
            let string = state.gc.string_arena.get(reference)?;
            parse_numeric_string(string.data())
        }
        _ => None,
    }
}

fn parse_numeric_string(bytes: &[u8]) -> Option<f64> {
    let string = CString::new(bytes).ok()?;
    let mut end = std::ptr::null_mut();
    // CString supplies the terminator; strtod returns an end pointer inside it.
    let number = unsafe { libc::strtod(string.as_ptr(), &mut end) };
    if end == string.as_ptr().cast_mut() {
        return None;
    }
    // strtod's end pointer remains valid while the owning CString is alive.
    let remaining = unsafe { CStr::from_ptr(end) }.to_bytes();
    remaining
        .iter()
        .all(u8::is_ascii_whitespace)
        .then_some(number)
}

pub struct BookTab {
    pub name: &'static str,
    pub icon: &'static str,
    pub offset: usize,
    pub count: usize,
    /// Slots of the highest ranks, in the full book.
    pub compact: Vec<usize>,
}

/// General is always present. A class tab without a known spell is not.
pub fn book_tabs(sim: &SimState) -> Vec<BookTab> {
    let class_id = sim.player.class_index;
    let full = ordered_known_spells(sim);
    let is_supplied = has_supplied_book(sim);
    let mut tabs = Vec::new();
    let mut offset = 0;
    for (position, tab) in catalog::tabs(class_id) {
        let in_tab = |&&id: &&u32| is_supplied || catalog::tab_of(id, class_id) == position;
        let count = full[offset..].iter().take_while(in_tab).count();
        if position != 0 && count == 0 {
            continue;
        }
        let compact = compact_slots(&full[offset..offset + count]);
        tabs.push(BookTab {
            name: tab.name,
            icon: tab.icon,
            offset,
            count,
            compact: compact.into_iter().map(|slot| slot + offset).collect(),
        });
        offset += count;
    }
    tabs
}

/// The one-based tab of the book of known spells that holds the spell.
pub(crate) fn tab_of_known_spell(sim: &SimState, spell_id: u32) -> Option<usize> {
    let full = ordered_known_spells(sim);
    let index = full.iter().position(|&id| id == spell_id)?;
    let tabs = book_tabs(sim);
    let position = tabs
        .iter()
        .position(|tab| (tab.offset..tab.offset + tab.count).contains(&index))?;
    Some(position + 1)
}

/// The slot records of the full book, from slot 1.
pub(super) fn known_slots(sim: &SimState) -> impl Iterator<Item = (u32, SpellSlot)> {
    let full = ordered_known_spells(sim);
    (1..).zip(full.into_iter().map(slot_record))
}

pub fn slot_record(spell_id: u32) -> SpellSlot {
    let spell = spells::get_spell(spell_id);
    SpellSlot {
        spell_id,
        name: spell.map_or("", |spell| spell.name).to_string(),
        rank: spell.map_or("", |spell| spell.subtext).to_string(),
        icon: spell.map_or_else(String::new, |spell| icon_path(spell.icon_file_data_id)),
        eligible_trade_skill_line: None,
        shapeshift_form: None,
    }
}

/// The icon of a spell query, empty when its path is unknown.
pub fn icon_path(file_id: u32) -> String {
    file_path(file_id).unwrap_or_default()
}

/// Icons that the macro and equipment-set pickers offer: the question mark, then the icons
/// of the spell catalog. INFERRED: the client has a longer list in another order.
pub fn macro_icons() -> &'static [String] {
    static ICONS: OnceLock<Vec<String>> = OnceLock::new();
    ICONS.get_or_init(|| {
        let icons: BTreeMap<_, _> = catalog::icon_ids()
            .filter_map(file_path)
            .map(|icon| (icon.to_lowercase(), icon))
            .collect();
        let question_mark = "Interface\\Icons\\INV_Misc_QuestionMark".to_string();
        let icons = icons.into_values();
        std::iter::once(question_mark).chain(icons).collect()
    })
}

/// The known spells and, unless the book is supplied, the spells of the profession windows.
pub fn ordered_known_spells(sim: &SimState) -> Vec<u32> {
    let class_id = sim.player.class_index;
    let mut full: Vec<_> = sim.known_spells.iter().copied().collect();
    if !has_supplied_book(sim) {
        full.extend(profession_window_spells(sim));
    }
    full.sort_unstable_by_key(|&id| (catalog::tab_of(id, class_id), catalog::book_order(id)));
    full.dedup();
    full
}

fn compact_slots(full: &[u32]) -> Vec<usize> {
    let mut compact = Vec::new();
    for (slot, &id) in full.iter().enumerate() {
        let continues_rank_run = compact
            .last()
            .is_some_and(|&previous| same_ranked_name(full[previous], id));
        if continues_rank_run {
            *compact.last_mut().expect("existing rank run") = slot;
        } else {
            compact.push(slot);
        }
    }
    compact
}

fn same_ranked_name(first: u32, second: u32) -> bool {
    spells::get_spell(first)
        .zip(spells::get_spell(second))
        .is_some_and(|(first, second)| {
            first.name == second.name
                && parse_rank(first.subtext) != 0
                && parse_rank(second.subtext) != 0
        })
}

#[cfg(test)]
mod tests {
    use super::{compact_slots, ordered_known_spells, parse_rank};
    use crate::lua_api::state::SimState;

    #[test]
    fn ordered_and_compact_views_choose_rank_not_spell_id() {
        let mut state = SimState::default();
        state.known_spells = [29206, 29205, 29202, 6603].into();
        let full = ordered_known_spells(&state);
        assert_eq!(full, [6603, 2018, 29206, 29205, 29202, 2656]);
        let compact: Vec<_> = compact_slots(&full)
            .into_iter()
            .map(|slot| full[slot])
            .collect();
        assert_eq!(compact, [6603, 2018, 29202, 2656]);
    }

    #[test]
    fn rank_parser_matches_authenticated_ascii_runs() {
        for (subtext, expected) in [
            ("Rank 2/4", 2),
            ("Rank 0/4", 4),
            ("abc00def02/4", 2),
            ("Rank 24", 24),
            ("2 Rank 4", 2),
            ("Rank -2", 2),
            ("+2", 2),
            ("2-4", 2),
            ("0002", 2),
            ("000", 0),
            ("no digits", 0),
            ("", 0),
            ("２", 0),
        ] {
            assert_eq!(parse_rank(subtext), expected, "{subtext:?}");
        }
    }
}
