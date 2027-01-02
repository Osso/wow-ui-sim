//! Player spellbook catalogues and skill-line slot projection.
//!
//! Organizes spells into skill lines matching WoW's spellbook structure:
//! - General (racial/class-neutral spells)
//! - Class (baseline spells of the class)
//! - The active spec
//! - The two other specs (off-spec)

use crate::c_api::action_macros::{is_mount_spell, known_mount_spells};
use crate::client_profile::ACTIVE;
use sim_data_profile::spell_table::SpellFlag;

/// A single spell entry in the spellbook.
#[derive(Debug, Clone, Copy)]
pub struct SpellBookEntry {
    pub spell_id: u32,
    pub is_passive: bool,
    /// The level of a `FUTURESPELL`; 0 for a `SPELL`. The books of Era and Wrath have no future
    /// spells.
    pub available_level: i32,
    /// The flyout that this item is, or 0 for a spell. A flyout has `spell_id` 0.
    pub flyout_id: u32,
}

impl SpellBookEntry {
    pub fn is_flyout(&self) -> bool {
        self.flyout_id != 0
    }

    pub fn is_future(&self) -> bool {
        self.available_level > 0
    }
}

/// A skill line (tab/group) in the spellbook.
#[derive(Debug, Clone)]
pub struct SkillLineData {
    pub name: &'static str,
    pub icon_id: u32,
    pub spec_id: Option<i32>,
    pub off_spec_id: Option<i32>,
    pub spells: &'static [SpellBookEntry],
}

const fn spell(spell_id: u32) -> SpellBookEntry {
    SpellBookEntry {
        spell_id,
        is_passive: false,
        available_level: 0,
        flyout_id: 0,
    }
}

const fn passive(spell_id: u32) -> SpellBookEntry {
    SpellBookEntry {
        spell_id,
        is_passive: true,
        available_level: 0,
        flyout_id: 0,
    }
}

// Pinned SkillLineAbility 12.1.5.70688: 2018 belongs to 164; all four mining
// spells belong to 186. INFERRED: the two leading active abilities are the
// profession-book actions, not the learned recipe or passive skill.
static BLACKSMITHING_SPELLS: &[SpellBookEntry] = &[spell(2018)];
#[cfg(feature = "retail-12-1-5")]
static MINING_SPELLS: &[SpellBookEntry] = &[spell(2575), spell(2656), passive(2576), spell(2657)];
/// Smelting (2656) opens the window. VERIFIED: 2575 has SpellEffect 33 (open lock) and a cast time.
/// INFERRED: the first spell is the profession button.
#[cfg(not(feature = "retail-12-1-5"))]
static MINING_SPELLS: &[SpellBookEntry] = &[spell(2656), spell(2575), passive(2576), spell(2657)];

pub mod flyouts;
#[cfg(feature = "retail-12-1-5")]
mod race_book;
#[cfg(feature = "retail-12-1-5")]
use race_book::BookRows;
#[cfg(feature = "retail-12-1-5")]
pub mod retail;
#[cfg(feature = "retail-12-1-5")]
mod talent_items;

#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub mod class_book;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) use class_book::PROFESSION_LINES;

#[cfg(feature = "retail-12-1-5")]
const NEUTRAL_GENERAL_LINE: SkillLineData = SkillLineData {
    name: "General",
    icon_id: 136243,
    spec_id: None,
    off_spec_id: None,
    // Auto Attack and Hearthstone.
    spells: &[spell(6603), spell(8690)],
};
const BLACKSMITHING_LINE: SkillLineData = SkillLineData {
    name: "Blacksmithing",
    icon_id: 136241,
    spec_id: None,
    off_spec_id: None,
    spells: BLACKSMITHING_SPELLS,
};
const MINING_LINE: SkillLineData = SkillLineData {
    name: "Mining",
    icon_id: 136248,
    spec_id: None,
    off_spec_id: None,
    spells: MINING_SPELLS,
};

pub type SpellbookSlot = (i32, &'static SpellBookEntry, &'static SkillLineData);

pub fn player_catalogue(sim: &crate::lua_api::state::SimState) -> &'static [SkillLineData] {
    #[cfg(feature = "retail-12-1-5")]
    let with_talents = talent_items::with_talents(sim, retail_catalogue(sim));
    #[cfg(feature = "retail-12-1-5")]
    let book = race_book::of_player(sim, with_talents, BookRows::Shown);
    #[cfg(not(feature = "retail-12-1-5"))]
    let book = class_book::player_book(sim);
    book
}

/// The book without the items of the chosen talents.
#[cfg(feature = "retail-12-1-5")]
fn retail_catalogue(sim: &crate::lua_api::state::SimState) -> &'static [SkillLineData] {
    let player = &sim.player;
    retail::class_catalogue(player.class_index, player.active_spec_index).unwrap_or(&[
        NEUTRAL_GENERAL_LINE,
        BLACKSMITHING_LINE,
        MINING_LINE,
    ])
}

/// Active spells of the class tab that the player knows, then those of the specialization tab, in
/// the order of the catalogue. The chosen talents follow in both.
#[cfg(feature = "retail-12-1-5")]
pub(crate) fn starter_class_actions(
    sim: &crate::lua_api::state::SimState,
) -> impl Iterator<Item = u32> + '_ {
    let lines = talent_items::with_talents(sim, retail_catalogue(sim));
    let class_line = lines.get(1).filter(|line| line.spec_id.is_none());
    let spec_line = lines
        .get(2)
        .filter(|line| line.spec_id.is_some() && line.off_spec_id.is_none());
    let own_lines = class_line.into_iter().chain(spec_line);
    let shown = player_catalogue(sim);
    let is_shown = move |spell_id: u32| {
        let mut entries = shown.iter().flat_map(|line| line.spells);
        entries.any(|entry| flyouts::shows(entry, spell_id))
    };
    own_lines
        .flat_map(|line| line.spells)
        .filter(|entry| !entry.is_passive)
        .map(|entry| entry.spell_id)
        .filter(move |&spell_id| is_shown(spell_id))
        .filter(move |&spell_id| player_knows_spell(sim, spell_id))
}

pub fn catalogue_for_lua(state: &rilua::vm::state::LuaState) -> &'static [SkillLineData] {
    let sim =
        crate::lua_api::methods::borrow_state(state).expect("spellbook requires simulator state");
    player_catalogue(&sim)
}

pub fn slot_at(lines: &'static [SkillLineData], slot: i32) -> Option<SpellbookSlot> {
    let mut remaining = usize::try_from(slot.checked_sub(1)?).ok()?;
    for (index, line) in lines.iter().enumerate() {
        if let Some(entry) = line.spells.get(remaining) {
            return Some((index as i32 + 1, entry, line));
        }
        remaining -= line.spells.len();
    }
    None
}

/// The spell in a slot. A flyout gives none: the queries that want a spell have no result for it
/// (clean room answers 272 and 328).
pub fn player_slot(state: &rilua::vm::state::LuaState, slot: i32) -> Option<SpellbookSlot> {
    player_item(state, slot).filter(|(_, entry, _)| !entry.is_flyout())
}

/// The spell or the flyout in a slot.
pub fn player_item(state: &rilua::vm::state::LuaState, slot: i32) -> Option<SpellbookSlot> {
    slot_at(catalogue_for_lua(state), slot)
}

pub fn line_at(lines: &'static [SkillLineData], index: i32) -> Option<&'static SkillLineData> {
    lines.get(usize::try_from(index.checked_sub(1)?).ok()?)
}

pub fn line_offset(lines: &[SkillLineData], index: i32) -> i32 {
    let preceding = index.saturating_sub(1).max(0) as usize;
    lines
        .iter()
        .take(preceding)
        .map(|line| line.spells.len() as i32)
        .sum()
}

/// The known set of the client: the learned spells and the spells that the model supplies without
/// `known_spells`. The name list and the book list follow from it (clean room answers 300 and
/// 303). A spell can come more than once.
pub(crate) fn known_player_spells(
    sim: &crate::lua_api::state::SimState,
) -> impl Iterator<Item = u32> {
    known_book_spells(sim)
        .chain(sim.known_spells.iter().copied())
        .chain(sim.imported_bar_spells.iter().copied())
        .chain(known_mount_spells(sim))
        .chain(talent_spells(sim))
}

pub fn player_knows_spell(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    sim.known_spells.contains(&spell_id) || known_player_spells(sim).any(|known| known == spell_id)
}

/// The name list: the known spells that a text can name. A recipe and a spell that the client
/// hides from names are not in it. A mount is. Wrath reads the slots of its own spellbook.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn known_name_spells(
    sim: &crate::lua_api::state::SimState,
) -> impl Iterator<Item = u32> {
    known_player_spells(sim).filter(|&spell_id| !is_recipe(spell_id) && is_found_by_name(spell_id))
}

/// INFERRED: a recipe is a spell with the trade spell attribute.
fn is_recipe(spell_id: u32) -> bool {
    ACTIVE.separates_known_and_book_spells()
        && crate::spell_lookup::has_flag(spell_id, SpellFlag::TradeSpell)
}

#[cfg(not(feature = "client-wrath"))]
fn is_found_by_name(spell_id: u32) -> bool {
    #[cfg(feature = "client-mists")]
    return !crate::class_spellbook::is_hidden(spell_id);
    // VERIFIED on Retail and Forever (clean room answer 701). The tables of Era and
    // Wrath do not have the attribute.
    #[cfg(not(feature = "client-mists"))]
    !crate::spell_lookup::has_flag(spell_id, SpellFlag::NotFoundByName)
}

/// The client knows the spell and gives it no row (VERIFIED on Retail and Forever, clean room
/// answer 701). Mists has the list of
/// `class_spellbook`; the tables of Era and Wrath do not have the attributes.
pub fn has_no_book_row(spell_id: u32) -> bool {
    crate::spell_lookup::has_flag(spell_id, SpellFlag::NotFoundByName)
        || crate::spell_lookup::has_flag(spell_id, SpellFlag::NoBookRow)
}

/// [`has_no_book_row`]; a spell that is not learned yet tests only the first attribute (VERIFIED on
/// Retail and Forever, clean room answer 701).
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_hidden_in_book(spell_id: u32, is_future: bool) -> bool {
    if is_future {
        crate::spell_lookup::has_flag(spell_id, SpellFlag::NotFoundByName)
    } else {
        has_no_book_row(spell_id)
    }
}

/// A recipe, a mount or a hidden spell is known and has no item in the book. Known gap: the `Mount` record flag
/// 0x100, which gives an item, is not in the mount data.
pub fn has_no_book_item(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    ACTIVE.separates_known_and_book_spells()
        && (is_recipe(spell_id) || is_mount_spell(sim, spell_id) || has_no_book_row(spell_id))
}

/// The known spells of the book lines that `known_spells` does not hold: the catalogue of Retail
/// and PTR, and the professions of the other clients.
fn known_book_spells(sim: &crate::lua_api::state::SimState) -> impl Iterator<Item = u32> {
    #[cfg(feature = "retail-12-1-5")]
    let lines = race_book::of_player(sim, retail_catalogue(sim), BookRows::All);
    #[cfg(not(feature = "retail-12-1-5"))]
    let lines: &'static [SkillLineData] = &class_book::PROFESSION_LINES;
    let own_lines = lines.iter().filter(|line| line.off_spec_id.is_none());
    own_lines
        .flat_map(|line| line.spells)
        .map(|entry| entry.spell_id)
        .filter(move |&spell_id| {
            !is_of_abandoned_profession(sim, spell_id) && level_is_reached(sim, spell_id)
        })
}

/// The spells that open the windows of the professions of the character. The legacy book has them
/// in General. VERIFIED (Era `SpellMisc`): Mining (2575, 2576) has the attribute 0x80, which hides
/// it from the book; Blacksmithing and Smelting do not have it. INFERRED: Wrath, where no spell of
/// them has it, also lists only the window spells.
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) fn profession_window_spells(
    sim: &crate::lua_api::state::SimState,
) -> impl Iterator<Item = u32> {
    known_book_spells(sim).filter(|&spell| profession_skill_line_for_spell(spell).is_some())
}

pub fn is_of_abandoned_profession(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    let skill_line = match spell_id {
        2018 => 164,
        2575 | 2576 | 2656 | 2657 => 186,
        _ => return false,
    };
    sim.crafting.unlearned_profession_ids.contains(&skill_line)
}

#[cfg(feature = "retail-12-1-5")]
fn level_is_reached(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    spell_level(sim, spell_id).is_none_or(|level| level <= sim.player.level)
}

/// The order in a tab: known spells, then future ones; a spell above the player level by level;
/// active before passive; name; number of the rank on Forever; subtext. VERIFIED (clean room answer
/// 705). Not modeled: the attribute that turns the passive key off, and the player flag that turns
/// the level key off.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn book_order(
    entry: &SpellBookEntry,
    level: i32,
    player_level: i32,
) -> (bool, i32, bool, &'static str, i32, &'static str) {
    let flyout = flyouts::flyout(entry.flyout_id).map(|flyout| (flyout.name, ""));
    let spell = || spell_metadata(entry.spell_id).map(|(name, subtext, _)| (name, subtext));
    let (name, subtext) = flyout.or_else(spell).unwrap_or_default();
    #[cfg(feature = "client-wowforever")]
    let rank = crate::class_spellbook::parse_rank(subtext);
    #[cfg(not(feature = "client-wowforever"))]
    let rank = 0;
    let later_level = if level > player_level { level } else { 0 };
    let passive = entry.is_passive;
    (entry.is_future(), later_level, passive, name, rank, subtext)
}

/// The learn level of the spell: the one that the host gives, or the one of the table.
#[cfg(feature = "retail-12-1-5")]
fn spell_level(sim: &crate::lua_api::state::SimState, spell_id: u32) -> Option<i32> {
    let supplied = sim.spell_learn_levels.get(&spell_id).copied();
    i32::try_from(supplied.or_else(|| learned_level(spell_id))?).ok()
}

#[cfg(not(feature = "retail-12-1-5"))]
fn level_is_reached(_sim: &crate::lua_api::state::SimState, _spell_id: u32) -> bool {
    true
}

/// Retail, PTR and Forever have the class talents of the `C_Traits` model.
pub fn talent_spells(sim: &crate::lua_api::state::SimState) -> impl Iterator<Item = u32> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    return super::missing_surface::traits::committed_talent_spells(sim);
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    {
        let _ = sim;
        std::iter::empty()
    }
}

pub fn find_catalogue_slot(lines: &[SkillLineData], spell_id: u32) -> Option<(i32, i32)> {
    lines
        .iter()
        .flat_map(|line| line.spells)
        .position(|entry| entry.spell_id == spell_id)
        .map(|index| (index as i32 + 1, 0))
}

/// The one-based skill line of the player's book that holds the spell as his.
#[cfg(any(feature = "client-mists", feature = "client-wowforever"))]
pub(crate) fn held_skill_line(
    sim: &crate::lua_api::state::SimState,
    spell_id: u32,
) -> Option<usize> {
    let holds = |line: &SkillLineData| {
        let mut entries = line.spells.iter();
        line.off_spec_id.is_none()
            && entries.any(|entry| entry.spell_id == spell_id && !entry.is_future())
    };
    let index = player_catalogue(sim).iter().position(holds)?;
    Some(index + 1)
}

/// The name and the subtext of `Name(subtext)`. The name keeps a space before the parenthesis.
pub fn split_spell_subtext(text: &str) -> Option<(&str, &str)> {
    let (name, rest) = text.rsplit_once('(')?;
    Some((name, rest.split(')').next().unwrap_or(rest)))
}

/// Name, subtext and icon of a spell of the client. Icon 0 is none.
pub fn spell_metadata(spell_id: u32) -> Option<(&'static str, &'static str, u32)> {
    let name = crate::spell_lookup::get_spell_name(spell_id)?;
    let subtext = crate::spells::get_spell(spell_id).map_or("", |spell| spell.subtext);
    let icon = crate::spell_lookup::get_spell_icon(spell_id).unwrap_or(0);
    Some((name, subtext, icon))
}

#[cfg(feature = "retail-12-1-5")]
pub fn learned_level(spell_id: u32) -> Option<u32> {
    retail::learned_level(spell_id)
}

pub fn profession_skill_line_for_spell(spell_id: u32) -> Option<i32> {
    match spell_id {
        2018 => Some(164),
        // Vanilla and TBC profession rank spells.
        #[cfg(any(
            feature = "client-wrath",
            feature = "client-mists",
            feature = "client-era",
            feature = "client-anniversary"
        ))]
        3100 | 3538 | 9785 => Some(164),
        #[cfg(any(
            feature = "client-wrath",
            feature = "client-mists",
            feature = "client-era",
            feature = "client-anniversary"
        ))]
        7411..=7413 | 13920 => Some(333),
        #[cfg(feature = "retail-12-1-5")]
        2575 => Some(186),
        2656 => Some(186),
        _ => None,
    }
}
