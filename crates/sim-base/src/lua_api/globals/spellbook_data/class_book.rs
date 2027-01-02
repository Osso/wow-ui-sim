//! The Classic spellbook of the player: the tabs of `data/blizzard/spellbook/<client>.tsv` for the
//! class, filled from the known spells. Mists also has the spells above the player level.
//! See `docs/specs/spell-usability.md`.

#[cfg(feature = "client-wowforever")]
use super::flyouts;
use super::{BLACKSMITHING_LINE, MINING_LINE, SkillLineData, SpellBookEntry, passive, spell};
use crate::class_spellbook::{self, CatalogSpell, PlayerFilter, Tab};
use crate::lua_api::state::SimState;
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, OnceLock};

#[derive(Clone, PartialEq, Eq, Hash)]
struct Line {
    name: &'static str,
    icon_id: u32,
    spec_id: Option<i32>,
    off_spec_id: Option<i32>,
    spells: Vec<Item>,
    /// The ID of each flyout and the number of spells before it.
    flyouts: Vec<(usize, u32)>,
}

/// A spell ID and its `FUTURESPELL` level; 0 for a `SPELL`.
type Item = (u32, i32);

/// The book of the last query and what it was built from.
struct LastBook {
    player: BookPlayer,
    known_spells: HashSet<u32>,
    book: &'static [SkillLineData],
}

thread_local! {
    static LAST_BOOK: RefCell<Option<LastBook>> = const { RefCell::new(None) };
}

/// Class, specialization, race, level, and whether the book has future spells of the skill lines.
type BookPlayer = (i32, i32, usize, i32, bool);

/// What a book reads besides the known spells.
fn book_player(sim: &SimState) -> BookPlayer {
    let player = &sim.player;
    (
        player.class_index,
        player.active_spec_index,
        player.race_index,
        player.level,
        #[cfg(feature = "client-wowforever")]
        shows_future_spells(sim),
        #[cfg(not(feature = "client-wowforever"))]
        false,
    )
}

/// The book is built again only when the player or the known spells change.
pub(super) fn player_book(sim: &SimState) -> &'static [SkillLineData] {
    let player = book_player(sim);
    LAST_BOOK.with_borrow_mut(|last| {
        let same = last
            .as_ref()
            .filter(|last| last.player == player && last.known_spells == sim.known_spells);
        if let Some(same) = same {
            return same.book;
        }
        let book = intern(book_lines(sim));
        *last = Some(LastBook {
            player,
            known_spells: sim.known_spells.clone(),
            book,
        });
        book
    })
}

/// General, the class, the other specializations. The spells of an active Mists specialization
/// are in the tab of the class, which then has the name of the specialization (VERIFIED, clean room
/// answer 640). A client without specializations has General and the tabs of the class.
fn book_lines(sim: &SimState) -> Vec<Line> {
    let active = sim.player.active_spec_index;
    let mut lines = Vec::new();
    let mut off_spec_lines = Vec::new();
    for (tab, specialization, spells) in class_spellbook::book_tabs(sim.player.class_index) {
        if specialization == 0 {
            lines.push(known_line(sim, tab, spells));
        } else if specialization == active {
            let class_line = lines
                .pop()
                .expect("the class tab is before its specializations");
            lines.push(joined_line(class_line, known_line(sim, tab, spells)));
        } else {
            off_spec_lines.push(off_spec_line(sim, tab, specialization, spells));
        }
    }
    #[cfg(feature = "client-mists")]
    add_talent_spells(sim, &mut lines);
    add_unlisted_spells(sim, &mut lines);
    lines.append(&mut off_spec_lines);
    #[cfg(feature = "client-wowforever")]
    {
        drop_hidden_spells(&mut lines);
        put_in_forever_order(&mut lines, sim.player.level);
        add_flyouts(sim, &mut lines);
    }
    #[cfg(feature = "client-mists")]
    {
        for line in &mut lines {
            line.spells
                .retain(|&(id, _)| !class_spellbook::is_hidden(id));
        }
        put_in_mists_order(&mut lines, sim.player.level);
        // VERIFIED (answer 640): a specialization without spells has no tab.
        lines.retain(|line| line.spec_id.is_none() || !line.spells.is_empty());
    }
    lines
}

/// The tab of the specialization, with the spells of the class.
fn joined_line(class_line: Line, specialization: Line) -> Line {
    let spells = class_line.spells.into_iter().chain(specialization.spells);
    Line {
        spells: sorted_by_name(spells),
        ..specialization
    }
}

/// The spells of the learned talents are in the tab of the specialization, or without one in that of
/// the class: the last line so far. VERIFIED code (answer 637).
#[cfg(feature = "client-mists")]
fn add_talent_spells(sim: &SimState, lines: &mut [Line]) {
    if let Some(own_line) = lines.last_mut() {
        let talents = sim.mists_talents.granted().iter();
        let spells = own_line.spells.iter().copied();
        let spells = spells.chain(talents.map(|talent| (talent.spell_id, 0)));
        own_line.spells = sorted_by_name(spells);
    }
}

fn is_passive(id: u32) -> bool {
    #[cfg(feature = "client-mists")]
    if crate::c_api::mists_talents::is_passive_talent(id) {
        return true;
    }
    class_spellbook::spell(id).is_some_and(|known| known.passive)
}

/// A future spell has a row also with the attribute 7:0x10000 (VERIFIED, answer 701).
#[cfg(feature = "client-wowforever")]
fn drop_hidden_spells(lines: &mut [Line]) {
    for line in lines {
        line.spells
            .retain(|&(id, future_level)| !super::is_hidden_in_book(id, future_level != 0));
    }
}

/// The CVar stops the future spells of the skill lines, which are all that Forever has here. It is
/// on by default (VERIFIED, clean room answer 705).
#[cfg(feature = "client-wowforever")]
fn shows_future_spells(sim: &SimState) -> bool {
    !sim.cvars.get_bool("spellBookHideFutureSpells")
}

#[cfg(feature = "client-wowforever")]
fn put_in_forever_order(lines: &mut [Line], player_level: i32) {
    for line in lines {
        line.spells.sort_by_key(|item| {
            let level = class_spellbook::spell(item.0).map_or(0, |spell| spell.level);
            super::book_order(&entry(item), level, player_level)
        });
    }
}

/// A flyout sorts as an active spell with its name (VERIFIED, answer 712).
#[cfg(feature = "client-wowforever")]
fn add_flyouts(sim: &SimState, lines: &mut [Line]) {
    let player_level = sim.player.level;
    let order = |entry: &SpellBookEntry| {
        let level = class_spellbook::spell(entry.spell_id).map_or(0, |spell| spell.level);
        super::book_order(entry, level, player_level)
    };
    let mut earlier = std::collections::HashSet::new();
    for line in lines.iter_mut().filter(|line| line.off_spec_id.is_none()) {
        let known = line.spells.iter().filter(|(_, level)| *level == 0);
        let known: Vec<u32> = known.map(|&(id, _)| id).collect();
        let mut activated = flyouts::activated(sim, &known, &mut earlier);
        activated.sort_by_key(|flyout| flyout.name);
        let place = |flyout: &flyouts::Flyout| {
            let key = order(&flyouts::item(flyout));
            let before = line
                .spells
                .iter()
                .take_while(|&spell| order(&entry(spell)) < key);
            (before.count(), flyout.id)
        };
        let places = activated.into_iter().map(place).collect();
        line.flyouts = places;
    }
}

/// Moves, in the name order that the tab has, future spells last, then spells above the player
/// level by level, then passive spells. VERIFIED (answer 274); INFERRED for a spell of an off
/// specialization. Not modeled: the player flag that turns the level key off.
#[cfg(feature = "client-mists")]
fn put_in_mists_order(lines: &mut [Line], player_level: i32) {
    for line in lines {
        line.spells.sort_by_key(|&(id, future_level)| {
            let level = class_spellbook::spell(id).map_or(0, |spell| spell.level);
            let later_level = if level > player_level { level } else { 0 };
            (future_level != 0, later_level, is_passive(id))
        });
    }
}

fn line(tab: &Tab, spells: impl Iterator<Item = Item>) -> Line {
    Line {
        name: tab.name,
        icon_id: tab.icon_id(),
        spec_id: tab.spec_id,
        off_spec_id: None,
        spells: sorted_by_name(spells),
        flyouts: Vec::new(),
    }
}

fn known_line(
    sim: &SimState,
    tab: &Tab,
    spells: impl Iterator<Item = &'static CatalogSpell>,
) -> Line {
    let player = class_spellbook::player_filter(sim);
    line(
        tab,
        spells.filter_map(|spell| held_item(sim, &player, spell)),
    )
}

/// A known spell is `SPELL`. On Mists, a spell above the player level that is not
/// known is `FUTURESPELL`, and on Forever each one that is not known. Era and Anniversary: UNKNOWN,
/// so they have none.
fn held_item(sim: &SimState, player: &PlayerFilter, spell: &CatalogSpell) -> Option<Item> {
    if sim.known_spells.contains(&spell.id) {
        return Some((spell.id, 0));
    }
    #[cfg(feature = "client-mists")]
    return spell.later_level(player).map(|level| (spell.id, level));
    #[cfg(feature = "client-wowforever")]
    return spell
        .future_level(player)
        .filter(|_| shows_future_spells(sim) && !class_spellbook::knows_later_rank(sim, spell.id))
        .map(|level| (spell.id, level));
    #[cfg(not(any(feature = "client-mists", feature = "client-wowforever")))]
    {
        let _ = player;
        None
    }
}

/// The spells that the player has after a change to the specialization of the tab,
/// and those above his level. All are `SPELL`. Only Mists has such a tab.
fn off_spec_line(
    sim: &SimState,
    tab: &Tab,
    specialization: i32,
    spells: impl Iterator<Item = &'static CatalogSpell>,
) -> Line {
    let player = class_spellbook::player_with_specialization(sim, specialization);
    let kit = class_spellbook::kit_of(&player);
    let listed = spells.filter(|spell| kit.contains(&spell.id) || is_later(spell, &player));
    Line {
        off_spec_id: tab.spec_id,
        ..line(tab, listed.map(|spell| (spell.id, 0)))
    }
}

fn is_later(spell: &CatalogSpell, player: &PlayerFilter) -> bool {
    #[cfg(feature = "client-mists")]
    return spell.later_level(player).is_some();
    #[cfg(not(feature = "client-mists"))]
    {
        let _ = (spell, player);
        false
    }
}

/// Each book ends with these lines.
pub const PROFESSION_LINES: [SkillLineData; 2] = [BLACKSMITHING_LINE, MINING_LINE];

/// General, the first line, also has each known spell with an item that no other line has.
fn add_unlisted_spells(sim: &SimState, lines: &mut [Line]) {
    let listed: HashSet<u32> = lines
        .iter()
        .flat_map(|line| line.spells.iter().map(|&(id, _)| id))
        .chain(
            PROFESSION_LINES
                .iter()
                .flat_map(|line| line.spells)
                .map(|entry| entry.spell_id),
        )
        .collect();
    let Some(general) = lines.first_mut() else {
        return;
    };
    let unlisted = sim
        .known_spells
        .iter()
        .filter(|&&id| !listed.contains(&id) && !super::has_no_book_item(sim, id));
    let spells = general.spells.iter().copied();
    general.spells = sorted_by_name(spells.chain(unlisted.map(|&id| (id, 0))));
}

/// Of two rows of a spell, the one with the lower level stays.
fn sorted_by_name(spells: impl Iterator<Item = Item>) -> Vec<Item> {
    let mut spells: Vec<Item> = spells.collect();
    spells.sort_by_key(|&(id, level)| (class_spellbook::book_order(id), level));
    spells.dedup_by_key(|&mut (id, _)| id);
    spells
}

fn entry(&(spell_id, available_level): &Item) -> SpellBookEntry {
    let entry = if is_passive(spell_id) {
        passive(spell_id)
    } else {
        spell(spell_id)
    };
    SpellBookEntry {
        available_level,
        flyout_id: 0,
        ..entry
    }
}

fn skill_line(line: &Line) -> SkillLineData {
    let mut spells: Vec<_> = line.spells.iter().map(entry).collect();
    for &(index, flyout_id) in line.flyouts.iter().rev() {
        let item = SpellBookEntry {
            flyout_id,
            ..spell(0)
        };
        spells.insert(index, item);
    }
    SkillLineData {
        name: line.name,
        icon_id: line.icon_id,
        spec_id: line.spec_id,
        off_spec_id: line.off_spec_id,
        spells: spells.leak(),
    }
}

/// The catalogue users hold `&'static` lines, so a book is never freed. The key is
/// the known-spell lines, and an equal book is found before anything is leaked.
/// Level, race and each learned spell can add a book: class and specialization do
/// not limit the number. About 2-3 KB each (INFERRED from the struct sizes, not
/// measured).
fn intern(lines: Vec<Line>) -> &'static [SkillLineData] {
    type Books = HashMap<Vec<Line>, &'static [SkillLineData]>;
    static BOOKS: OnceLock<Mutex<Books>> = OnceLock::new();
    let mut books = BOOKS.get_or_init(Mutex::default).lock().expect("books");
    if let Some(book) = books.get(&lines) {
        return *book;
    }
    let mut built: Vec<_> = lines.iter().map(skill_line).collect();
    built.extend(PROFESSION_LINES);
    let book: &'static [SkillLineData] = built.leak();
    books.insert(lines, book);
    book
}
