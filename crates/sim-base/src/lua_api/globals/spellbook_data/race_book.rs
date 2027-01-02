//! The Retail book of a player has no hidden spells and no spells of other races: no Bloodlust for an Alliance shaman, and
//! only the city teleports of his race for a mage. See `docs/specs/spellbook-catalog-projections.md`.

use super::{
    SkillLineData, SpellBookEntry, is_hidden_in_book, level_above_player, retail, talent_spells,
};
use crate::lua_api::state::SimState;
use crate::use_requirements::player_is_of_races;
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

type Book = &'static [SkillLineData];

/// Class, specialization, race and side.
type Player = (i32, i32, usize, &'static str);

/// The spells of the book that the player sees, or also the known ones without a row.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub(super) enum BookRows {
    Shown,
    All,
}

/// The spells that the player learns later, each with its level.
type Future = Vec<(u32, i32)>;

/// The users of a book hold `&'static` lines, so a book is never freed. The key limits their number.
pub(super) fn of_player(sim: &SimState, catalogue: Book, rows: BookRows) -> Book {
    static BOOKS: OnceLock<Mutex<HashMap<(Player, BookRows, Future), Book>>> = OnceLock::new();
    let player = &sim.player;
    let key = (
        player.class_index,
        player.active_spec_index,
        player.race_index,
        player.faction(),
    );
    let future = match rows {
        BookRows::Shown => future_spells(sim, catalogue),
        BookRows::All => Vec::new(),
    };
    let mut books = BOOKS.get_or_init(Mutex::default).lock().expect("books");
    *books
        .entry((key, rows, future))
        .or_insert_with_key(|(_, rows, future)| build(sim, catalogue, *rows, future))
}

/// A spell of an off specialization is no future spell: the client stores it as a normal one
/// (VERIFIED on Mists, clean room answer 193; INFERRED here).
fn future_spells(sim: &SimState, catalogue: Book) -> Future {
    let own_lines = catalogue.iter().filter(|line| line.off_spec_id.is_none());
    own_lines
        .flat_map(|line| line.spells)
        .filter_map(|entry| {
            let id = entry.spell_id;
            let level = level_above_player(sim, id)?;
            let is_learned =
                sim.known_spells.contains(&id) || talent_spells(sim).any(|spell| spell == id);
            (!is_learned).then_some((id, level))
        })
        .collect()
}

fn build(sim: &SimState, catalogue: Book, rows: BookRows, future: &Future) -> Book {
    let level_of = |line: &SkillLineData, id| {
        let later = future.iter().find(|&&(later, _)| later == id);
        later
            .filter(|_| line.off_spec_id.is_none())
            .map_or(0, |&(_, level)| level)
    };
    let lines = catalogue.iter().map(|line| {
        let entries = line.spells.iter().map(|entry| SpellBookEntry {
            available_level: level_of(line, entry.spell_id),
            ..*entry
        });
        let has_row = |entry: &SpellBookEntry| {
            (rows == BookRows::All || !is_hidden_in_book(entry.spell_id, entry.is_future()))
                && retail::race_mask(entry.spell_id)
                    .is_none_or(|mask| player_is_of_races(sim, mask))
        };
        let mut spells: Vec<_> = entries.filter(has_row).collect();
        spells.sort_by_key(future_order);
        SkillLineData {
            spells: spells.leak(),
            ..*line
        }
    });
    lines.collect::<Vec<_>>().leak()
}

/// The known spells keep the order of the catalogue. Then come the future ones by level, active
/// before passive, name (VERIFIED on Mists, clean room answer 274; INFERRED here).
fn future_order(entry: &SpellBookEntry) -> (i32, bool, &'static str) {
    if !entry.is_future() {
        return (0, false, "");
    }
    let name = crate::spell_lookup::get_spell_name(entry.spell_id).unwrap_or_default();
    (entry.available_level, entry.is_passive, name)
}
