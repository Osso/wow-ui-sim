//! The book items of the chosen talents. See `docs/specs/spellbook-catalog-projections.md`.

use super::{SkillLineData, SpellBookEntry, has_no_book_row, player_knows_spell, retail};
use crate::c_api::spell_overrides::overridden_spell;
use crate::lua_api::globals::missing_surface::traits::{BookTalent, committed_book_talents};
use crate::lua_api::state::SimState;
use sim_data_profile::spell_table::SpellFlag;
use std::collections::{BTreeSet, HashMap};
use std::sync::{Mutex, OnceLock};

type Book = &'static [SkillLineData];

/// The place of the class group and of the active specialization in a class book.
const CLASS_LINE: usize = 1;
const SPEC_LINE: usize = 2;

/// The users of a book hold `&'static` lines, so a book is never freed. There is one for each set
/// of talents that was committed.
pub(super) fn with_talents(sim: &SimState, book: Book) -> Book {
    static BOOKS: OnceLock<Mutex<HashMap<(usize, BTreeSet<BookTalent>), Book>>> = OnceLock::new();
    let talents: BTreeSet<_> = committed_book_talents(sim)
        .filter(|talent| has_own_item(sim, book, talent.spell_id))
        .collect();
    if talents.is_empty() {
        return book;
    }
    let mut books = BOOKS.get_or_init(Mutex::default).lock().expect("books");
    let key = (book.as_ptr() as usize, talents);
    if let Some(known) = books.get(&key) {
        return known;
    }
    let built = build(book, &key.1);
    books.insert(key, built);
    built
}

/// A hidden spell has no item. An override of a known spell has none: the item of that spell shows
/// it (clean room answer 300).
fn has_own_item(sim: &SimState, book: Book, spell_id: u32) -> bool {
    let is_listed = || {
        let own_lines = book.iter().filter(|line| line.off_spec_id.is_none());
        let mut entries = own_lines.flat_map(|line| line.spells);
        entries.any(|entry| entry.spell_id == spell_id)
    };
    !retail::is_hidden_talent(spell_id)
        && !has_no_book_row(spell_id)
        && !is_listed()
        && overridden_spell(sim, spell_id).is_none_or(|base| !player_knows_spell(sim, base))
}

fn build(book: Book, talents: &BTreeSet<BookTalent>) -> Book {
    let lines = book.iter().enumerate().map(|(index, line)| {
        let added = talents.iter().filter(|talent| group(talent) == index);
        let spells: Vec<_> = line.spells.iter().copied().chain(added.map(item)).collect();
        SkillLineData {
            spells: spells.leak(),
            ..*line
        }
    });
    lines.collect::<Vec<_>>().leak()
}

fn group(talent: &BookTalent) -> usize {
    if talent.is_of_class {
        CLASS_LINE
    } else {
        SPEC_LINE
    }
}

fn item(talent: &BookTalent) -> SpellBookEntry {
    SpellBookEntry {
        spell_id: talent.spell_id,
        is_passive: crate::spell_lookup::has_flag(talent.spell_id, SpellFlag::Passive),
        available_level: 0,
        flyout_id: 0,
    }
}
