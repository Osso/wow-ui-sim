//! The Retail book of a player has no hidden spells and no spells of other races: no Bloodlust for an Alliance shaman, and
//! only the city teleports of his race for a mage. See `docs/specs/spellbook-catalog-projections.md`.

use super::{
    SkillLineData, SpellBookEntry, book_order, flyouts, is_hidden_in_book, player_knows_spell,
    profession_skill_line_for_spell, retail, spell_level, talent_spells,
};
use crate::c_api::specialization_overrides::active_overrides;
use crate::lua_api::state::SimState;
use crate::use_requirements::player_is_of_races;
use std::collections::{HashMap, HashSet};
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

/// A spell above the player level, and whether its row is a future one. No spell of this book supersedes
/// another one of it, so the test for a known later rank (answer 705) has no case.
type Later = Vec<LaterSpell>;

/// The spells that the row of their base shows.
type Replacing = Vec<u32>;

/// The address of the catalogue, the player, the rows, the later and the replacing spells.
type BookKey = (usize, Player, BookRows, Later, Replacing);

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct LaterSpell {
    id: u32,
    level: i32,
    of_other_spec: bool,
    is_future: bool,
}

/// The users of a book hold `&'static` lines, so a book is never freed. The key limits their number.
/// It has the address of the catalogue, which is different for each set of chosen talents.
pub(super) fn of_player(sim: &SimState, catalogue: Book, rows: BookRows) -> Book {
    static BOOKS: OnceLock<Mutex<HashMap<BookKey, Book>>> = OnceLock::new();
    let player = &sim.player;
    let player = (
        player.class_index,
        player.active_spec_index,
        player.race_index,
        player.faction(),
    );
    let (later, replacing) = match rows {
        BookRows::Shown => (later_spells(sim, catalogue), replacing_spells(sim)),
        BookRows::All => Default::default(),
    };
    let mut books = BOOKS.get_or_init(Mutex::default).lock().expect("books");
    *books
        .entry((catalogue.as_ptr() as usize, player, rows, later, replacing))
        .or_insert_with_key(|(_, _, rows, later, replacing)| {
            build(sim, catalogue, *rows, later, replacing)
        })
}

/// A spell of the active specialization that replaces a known spell has no own item, also when both
/// are known (VERIFIED, answer 701).
fn replacing_spells(sim: &SimState) -> Replacing {
    active_overrides(sim)
        .filter(|found| {
            [found.base, found.replacement]
                .into_iter()
                .all(|id| player_knows_spell(sim, id))
        })
        .map(|found| found.replacement)
        .collect()
}

/// The client also lists an unlearned class spell at or below the player level (VERIFIED, answer
/// 705). Here the player knows each of these, so the case does not occur.
/// A spell of an off specialization is no future spell: the client stores it as a normal one
/// (VERIFIED on Mists, clean room answer 193; INFERRED here).
fn later_spells(sim: &SimState, catalogue: Book) -> Later {
    let is_learned =
        |id| sim.known_spells.contains(&id) || talent_spells(sim).any(|spell| spell == id);
    let in_line = |line: &'static SkillLineData| {
        let of_other_spec = line.off_spec_id.is_some();
        line.spells.iter().filter_map(move |entry| {
            let id = entry.spell_id;
            let level = spell_level(sim, id).filter(|&level| level > sim.player.level)?;
            Some(LaterSpell {
                id,
                level,
                of_other_spec,
                is_future: !of_other_spec && !is_learned(id),
            })
        })
    };
    catalogue.iter().flat_map(in_line).collect()
}

fn build(
    sim: &SimState,
    catalogue: Book,
    rows: BookRows,
    later: &Later,
    replacing: &Replacing,
) -> Book {
    let mut earlier_flyouts = HashSet::new();
    let lines = catalogue.iter().map(|line| {
        let later_spell = |id| {
            let of_other_spec = line.off_spec_id.is_some();
            later
                .iter()
                .find(|spell| spell.id == id && spell.of_other_spec == of_other_spec)
        };
        let entries = line.spells.iter().map(|entry| SpellBookEntry {
            available_level: later_spell(entry.spell_id)
                .filter(|spell| spell.is_future)
                .map_or(0, |spell| spell.level),
            ..*entry
        });
        let is_in_row_of_base = |id| line.off_spec_id.is_none() && replacing.contains(&id);
        let has_row = |entry: &SpellBookEntry| {
            !is_in_row_of_base(entry.spell_id)
                && (rows == BookRows::All || !is_hidden_in_book(entry.spell_id, entry.is_future()))
                && retail::race_mask(entry.spell_id)
                    .is_none_or(|mask| player_is_of_races(sim, mask))
        };
        let mut spells: Vec<_> = entries.filter(has_row).collect();
        if rows == BookRows::Shown && line.off_spec_id.is_none() {
            let known: Vec<_> = spells
                .iter()
                .filter(|entry| !entry.is_future())
                .map(|entry| entry.spell_id)
                .collect();
            spells.retain(|entry| !flyouts::hides_row(entry));
            let activated = flyouts::activated(sim, &known, &mut earlier_flyouts);
            spells.extend(activated.into_iter().map(flyouts::item));
        }
        if !is_profession(line) {
            spells.sort_by_key(|entry| {
                let level = later_spell(entry.spell_id).map_or(0, |spell| spell.level);
                book_order(entry, level, sim.player.level)
            });
        }
        SkillLineData {
            spells: spells.leak(),
            ..*line
        }
    });
    lines.collect::<Vec<_>>().leak()
}

/// The opener of a profession comes first (VERIFIED, answer 705), so its tab keeps its order.
fn is_profession(line: &SkillLineData) -> bool {
    line.spells
        .iter()
        .any(|entry| profession_skill_line_for_spell(entry.spell_id).is_some())
}
