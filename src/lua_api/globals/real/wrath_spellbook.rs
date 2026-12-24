//! Wrath's spellbook: known-spell membership, in the tabs of the spell catalog.

use std::collections::BTreeSet;
use std::ffi::{CStr, CString};
use std::sync::OnceLock;

use super::wrath_spell_slots::{SpellSlot, has_supplied_book};
pub(crate) use crate::class_spellbook as catalog;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use crate::spells;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaError, LuaResult, RuntimeError, Val};

pub(super) fn register_actions(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetKnownSlotFromHighestRankSlot", get_known_slot)?;
    LuaApiMut::register_function(lua, "UpdateSpells", update_spells)?;
    Ok(())
}

fn get_known_slot(state: &mut LuaState) -> LuaResult<u32> {
    // No fractional rounding is modeled: only authenticated integer slots map.
    let compact_index = numeric_argument(state, 1)
        .filter(|number| number.fract() == 0.0)
        .map(|number| number as usize)
        .and_then(|slot| slot.checked_sub(1));
    let known_slot = {
        let sim = borrow_state(state)?;
        let compact = book_tabs(&sim).into_iter().flat_map(|tab| tab.compact);
        // HashSet membership has unique IDs, so this is the first full match.
        compact_index
            .and_then(|index| compact.into_iter().nth(index))
            .map_or(0, |full_index| full_index + 1)
    };
    state.push(Val::Num(known_slot as f64));
    Ok(1)
}

fn update_spells(state: &mut LuaState) -> LuaResult<u32> {
    // Views are derived, but native notification is unconditional and synchronous.
    crate::lua_api::script_helpers::fire_named_event_state(state, "SPELLS_CHANGED", &[]);
    Ok(0)
}

pub(super) fn get_num_spell_tabs(state: &mut LuaState) -> LuaResult<u32> {
    let count = book_tabs(&*borrow_state(state)?).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub(super) fn get_spell_tab_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = numeric_argument(state, 1).ok_or_else(tab_usage_error)? as i32;
    let tabs = book_tabs(&*borrow_state(state)?);
    let position = usize::try_from(index)
        .ok()
        .and_then(|index| index.checked_sub(1))
        .filter(|&position| position < tabs.len());
    let Some(position) = position else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        for _ in 0..4 {
            state.push(Val::Num(0.0));
        }
        return Ok(6);
    };
    let compact_offset = tabs[..position].iter().map(|tab| tab.compact.len()).sum();
    push_tab_info(state, &tabs[position], compact_offset);
    Ok(6)
}

fn push_tab_info(state: &mut LuaState, tab: &BookTab, compact_offset: usize) {
    let name = create_string(state, tab.name);
    let icon = create_string(state, &format!("Interface\\Icons\\{}", tab.icon));
    state.push(name);
    state.push(icon);
    for count in [tab.offset, tab.count, compact_offset, tab.compact.len()] {
        state.push(Val::Num(count as f64));
    }
}

fn tab_usage_error() -> LuaError {
    LuaError::Runtime(RuntimeError {
        message: "Usage: GetSpellTabInfo(index)".into(),
        level: 1,
        traceback: vec![],
    })
}

pub(crate) fn numeric_argument(state: &LuaState, argument: i32) -> Option<f64> {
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

struct BookTab {
    name: &'static str,
    icon: &'static str,
    offset: usize,
    count: usize,
    /// Slots of the highest ranks, in the full book.
    compact: Vec<usize>,
}

/// General is always present. A class tab without a known spell is not.
fn book_tabs(sim: &SimState) -> Vec<BookTab> {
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

/// The record of a one-based slot of the player's book.
pub(super) fn known_slot(sim: &SimState, slot: u32) -> Option<SpellSlot> {
    let index = usize::try_from(slot).ok()?.checked_sub(1)?;
    let id = *ordered_known_spells(sim).get(index)?;
    Some(slot_record(id))
}

/// The slot records of the full book, from slot 1.
pub(super) fn known_slots(sim: &SimState) -> impl Iterator<Item = (u32, SpellSlot)> {
    let full = ordered_known_spells(sim);
    (1..).zip(full.into_iter().map(slot_record))
}

fn slot_record(spell_id: u32) -> SpellSlot {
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

/// Wrath spell queries give the icon as a path without extension.
pub(super) fn icon_path(file_id: u32) -> String {
    let path = crate::limited_listfile::lookup_filename(file_id).unwrap_or_default();
    let name = path.rsplit('/').next().unwrap_or_default();
    match name.strip_suffix(".blp") {
        Some(name) => format!("Interface\\Icons\\{name}"),
        None => String::new(),
    }
}

/// Icons that the macro and equipment-set pickers offer: the question mark, then the icons
/// of the spell catalog. INFERRED: the client has a longer list in another order.
pub(super) fn macro_icons() -> &'static [String] {
    static ICONS: OnceLock<Vec<String>> = OnceLock::new();
    ICONS.get_or_init(|| {
        let icons: BTreeSet<_> = catalog::icon_ids().map(icon_path).collect();
        let question_mark = "Interface\\Icons\\INV_Misc_QuestionMark".to_string();
        let icons = icons.into_iter().filter(|icon| !icon.is_empty());
        std::iter::once(question_mark).chain(icons).collect()
    })
}

fn ordered_known_spells(sim: &SimState) -> Vec<u32> {
    let class_id = sim.player.class_index;
    let mut full: Vec<_> = sim.known_spells.iter().copied().collect();
    // ID only breaks otherwise equal keys for deterministic HashSet projection.
    full.sort_unstable_by_key(|&id| (catalog::tab_of(id, class_id), spell_sort_key(id), id));
    full
}

fn spell_sort_key(id: u32) -> (&'static str, i32, &'static str) {
    let Some(spell) = spells::get_spell(id) else {
        // INFERRED: missing metadata is an independent rank-zero boundary.
        return ("", 0, "");
    };
    (spell.name, parse_rank(spell.subtext), spell.subtext)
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

fn parse_rank(subtext: &str) -> i32 {
    let mut rank = 0;
    // Committed spell metadata has ranks <= 4; native overflow is unmodeled.
    for byte in subtext.bytes() {
        if byte.is_ascii_digit() {
            rank = rank * 10 + i32::from(byte - b'0');
        } else if rank != 0 {
            break;
        }
    }
    rank
}

#[cfg(test)]
mod tests {
    use super::{compact_slots, ordered_known_spells, parse_rank};
    use crate::lua_api::state::SimState;

    #[test]
    fn ordered_and_compact_views_choose_rank_not_spell_id() {
        let mut state = SimState::default();
        state.known_spells = [1248891, 1248890, 1248888, 6603].into();
        let full = ordered_known_spells(&state);
        assert_eq!(full, [6603, 1248891, 1248890, 1248888]);
        let compact: Vec<_> = compact_slots(&full)
            .into_iter()
            .map(|slot| full[slot])
            .collect();
        assert_eq!(compact, [6603, 1248888]);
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
