//! The Retail book of a player has no hidden spells and no spells of other races: no Bloodlust for an Alliance shaman, and
//! only the city teleports of his race for a mage. See `docs/specs/spellbook-catalog-projections.md`.

use super::{SkillLineData, SpellBookEntry, has_no_book_row, retail};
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

/// The users of a book hold `&'static` lines, so a book is never freed. The key limits their number.
pub(super) fn of_player(sim: &SimState, catalogue: Book, rows: BookRows) -> Book {
    static BOOKS: OnceLock<Mutex<HashMap<(Player, BookRows), Book>>> = OnceLock::new();
    let player = &sim.player;
    let key = (
        player.class_index,
        player.active_spec_index,
        player.race_index,
        player.faction(),
    );
    let mut books = BOOKS.get_or_init(Mutex::default).lock().expect("books");
    books
        .entry((key, rows))
        .or_insert_with(|| build(sim, catalogue, rows))
}

fn build(sim: &SimState, catalogue: Book, rows: BookRows) -> Book {
    let has_spell = |entry: &&SpellBookEntry| {
        (rows == BookRows::All || !has_no_book_row(entry.spell_id))
            && retail::race_mask(entry.spell_id).is_none_or(|mask| player_is_of_races(sim, mask))
    };
    if catalogue
        .iter()
        .flat_map(|line| line.spells)
        .all(|entry| has_spell(&entry))
    {
        return catalogue;
    }
    let lines = catalogue.iter().map(|line| {
        let spells: Vec<_> = line.spells.iter().filter(has_spell).copied().collect();
        SkillLineData {
            spells: spells.leak(),
            ..*line
        }
    });
    lines.collect::<Vec<_>>().leak()
}
