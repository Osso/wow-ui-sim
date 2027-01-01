//! Player spellbook catalogues and skill-line slot projection.
//!
//! Organizes spells into skill lines matching WoW's spellbook structure:
//! - General (racial/class-neutral spells)
//! - Class (Paladin baseline spells)
//! - The active spec (Protection for the default player)
//! - The two other specs (off-spec)

use crate::c_api::action_macros::{is_mount_spell, known_mount_spells};
use crate::client_profile::ACTIVE;
use sim_data_profile::spell_table::SpellFlag;

/// A single spell entry in the spellbook.
#[derive(Debug, Clone, Copy)]
pub struct SpellBookEntry {
    pub spell_id: u32,
    pub is_passive: bool,
    /// The level of a `FUTURESPELL`; 0 for a `SPELL`. Only the Mists book has future spells.
    pub available_level: i32,
}

impl SpellBookEntry {
    pub(crate) fn is_future(&self) -> bool {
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
    }
}

const fn passive(spell_id: u32) -> SpellBookEntry {
    SpellBookEntry {
        spell_id,
        is_passive: true,
        available_level: 0,
    }
}

/// General spells available to all classes.
static GENERAL_SPELLS: &[SpellBookEntry] = &[
    spell(6603), // Auto Attack
    spell(8690), // Hearthstone
    spell(7328), // Redemption
];

/// Paladin class baseline spells (shared across all specs).
static CLASS_SPELLS: &[SpellBookEntry] = &[
    spell(35395),    // Crusader Strike
    spell(19750),    // Flash of Light
    spell(85673),    // Word of Glory
    spell(853),      // Hammer of Justice
    spell(275779),   // Judgment
    spell(465),      // Devotion Aura
    spell(1022),     // Blessing of Protection
    spell(1044),     // Blessing of Freedom
    spell(642),      // Divine Shield
    spell(633),      // Lay on Hands
    spell(190784),   // Divine Steed
    spell(96231),    // Rebuke
    spell(10326),    // Turn Evil
    spell(213644),   // Cleanse Toxins
    spell(6940),     // Blessing of Sacrifice
    spell(31884),    // Avenging Wrath
    spell(375576),   // Divine Toll
    spell(115750),   // Blinding Light
    spell(32223),    // Crusader Aura
    spell(317920),   // Concentration Aura
    spell(183435),   // Retribution Aura
    spell(5502),     // Sense Undead
    spell(121183),   // Contemplation
    passive(137026), // Plate Specialization
    passive(385125), // Of Dusk and Dawn
];

/// Protection specialization spells.
static PROTECTION_SPELLS: &[SpellBookEntry] = &[
    spell(31935),    // Avenger's Shield
    spell(53595),    // Hammer of the Righteous
    spell(26573),    // Consecration
    spell(53600),    // Shield of the Righteous
    spell(31850),    // Ardent Defender
    spell(86659),    // Guardian of Ancient Kings
    spell(62124),    // Hand of Reckoning
    spell(498),      // Divine Protection
    spell(327193),   // Moment of Glory
    spell(378974),   // Bastion of Light
    spell(387174),   // Eye of Tyr
    spell(204019),   // Blessed Hammer
    passive(85043),  // Grand Crusader
    passive(152261), // Holy Shield
    passive(76671),  // Mastery: Divine Bulwark
    passive(280373), // Redoubt
];

/// Holy specialization spells.
static HOLY_SPELLS: &[SpellBookEntry] = &[
    spell(20473),    // Holy Shock
    spell(82326),    // Holy Light
    spell(85222),    // Light of Dawn
    spell(4987),     // Cleanse
    spell(53563),    // Beacon of Light
    spell(105809),   // Holy Avenger
    spell(200652),   // Tyr's Deliverance
    passive(53576),  // Infusion of Light
    passive(183997), // Mastery: Lightbringer
];

/// Retribution specialization spells.
static RETRIBUTION_SPELLS: &[SpellBookEntry] = &[
    spell(184575),   // Blade of Justice
    spell(85256),    // Templar's Verdict
    spell(255937),   // Wake of Ashes
    spell(184662),   // Shield of Vengeance
    spell(343527),   // Execution Sentence
    spell(343721),   // Final Reckoning
    spell(383185),   // Exorcism
    passive(267344), // Art of War
    passive(231832), // Blade of Wrath
    passive(269569), // Zeal
];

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

#[cfg(feature = "retail-12-1-5")]
mod retail;

#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
mod class_book;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) use class_book::PROFESSION_LINES;

#[cfg(feature = "retail-12-1-5")]
const NEUTRAL_GENERAL_LINE: SkillLineData = SkillLineData {
    spells: &[spell(6603), spell(8690)],
    ..PALADIN_GENERAL_LINE
};
const PALADIN_GENERAL_LINE: SkillLineData = SkillLineData {
    name: "General",
    icon_id: 136243,
    spec_id: None,
    off_spec_id: None,
    spells: GENERAL_SPELLS,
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

const PALADIN_CLASS_LINE: SkillLineData = SkillLineData {
    name: "Paladin",
    icon_id: 135920,
    spec_id: None,
    off_spec_id: None,
    spells: CLASS_SPELLS,
};
const PROTECTION_LINE: SkillLineData = SkillLineData {
    name: "Protection",
    icon_id: 236264,
    spec_id: Some(66),
    off_spec_id: None,
    spells: PROTECTION_SPELLS,
};
const HOLY_LINE: SkillLineData = SkillLineData {
    name: "Holy",
    icon_id: 135920,
    spec_id: Some(65),
    off_spec_id: None,
    spells: HOLY_SPELLS,
};
const RETRIBUTION_LINE: SkillLineData = SkillLineData {
    name: "Retribution",
    icon_id: 135873,
    spec_id: Some(70),
    off_spec_id: None,
    spells: RETRIBUTION_SPELLS,
};

/// The skill lines of a Paladin, in WoW skill line index order.
/// Index 1 = General, 2 = Class, 3 = MainSpec, 4 and 5 = OffSpecs.
const fn paladin_book(active: SkillLineData, off_specs: [&SkillLineData; 2]) -> [SkillLineData; 7] {
    [
        PALADIN_GENERAL_LINE,
        PALADIN_CLASS_LINE,
        active,
        off_spec(off_specs[0]),
        off_spec(off_specs[1]),
        BLACKSMITHING_LINE,
        MINING_LINE,
    ]
}

const fn off_spec(line: &SkillLineData) -> SkillLineData {
    SkillLineData {
        off_spec_id: line.spec_id,
        ..*line
    }
}

static PROTECTION_BOOK: [SkillLineData; 7] =
    paladin_book(PROTECTION_LINE, [&HOLY_LINE, &RETRIBUTION_LINE]);
#[cfg(feature = "retail-12-1-5")]
static HOLY_BOOK: [SkillLineData; 7] =
    paladin_book(HOLY_LINE, [&PROTECTION_LINE, &RETRIBUTION_LINE]);
#[cfg(feature = "retail-12-1-5")]
static RETRIBUTION_BOOK: [SkillLineData; 7] =
    paladin_book(RETRIBUTION_LINE, [&HOLY_LINE, &PROTECTION_LINE]);
/// The book of the default player, a Protection Paladin.
static SKILL_LINES: &[SkillLineData] = &PROTECTION_BOOK;

pub(crate) type SpellbookSlot = (i32, &'static SpellBookEntry, &'static SkillLineData);

pub(crate) fn player_catalogue(sim: &crate::lua_api::state::SimState) -> &'static [SkillLineData] {
    #[cfg(feature = "retail-12-1-5")]
    let book = retail_book(sim);
    #[cfg(not(feature = "retail-12-1-5"))]
    let book = class_book::player_book(sim);
    book
}

/// The lines of the class without those of its specializations.
#[cfg(feature = "retail-12-1-5")]
pub(crate) fn class_lines(
    sim: &crate::lua_api::state::SimState,
    class: &str,
) -> impl Iterator<Item = &'static SkillLineData> {
    let lines = player_catalogue(sim).iter();
    lines.filter(move |line| line.name == class)
}

/// The tabs of the class are between General and the professions.
#[cfg(feature = "client-wowforever")]
pub(crate) fn class_lines(
    sim: &crate::lua_api::state::SimState,
    _class: &str,
) -> impl Iterator<Item = &'static SkillLineData> {
    let book = player_catalogue(sim);
    book[1..book.len() - class_book::PROFESSION_LINES.len()].iter()
}

#[cfg(feature = "retail-12-1-5")]
fn retail_book(sim: &crate::lua_api::state::SimState) -> &'static [SkillLineData] {
    let player = &sim.player;
    match (player.class_index, player.active_spec_index) {
        (2, 1) => &HOLY_BOOK,
        (2, 3) => &RETRIBUTION_BOOK,
        (2, _) => SKILL_LINES,
        (class, spec) => retail::class_catalogue(class, spec).unwrap_or(&[
            NEUTRAL_GENERAL_LINE,
            BLACKSMITHING_LINE,
            MINING_LINE,
        ]),
    }
}

/// Active spells of the class tab that the player knows.
#[cfg(feature = "retail-12-1-5")]
pub(crate) fn starter_class_actions(
    sim: &crate::lua_api::state::SimState,
) -> impl Iterator<Item = u32> + '_ {
    let lines = retail::class_catalogue(sim.player.class_index, sim.player.active_spec_index);
    let class_line = lines.and_then(|lines| lines.get(1));
    class_line
        .into_iter()
        .flat_map(|line| line.spells)
        .filter(|entry| !entry.is_passive)
        .map(|entry| entry.spell_id)
        .filter(move |&spell_id| player_knows_spell(sim, spell_id))
}

pub(crate) fn catalogue_for_lua(state: &rilua::vm::state::LuaState) -> &'static [SkillLineData] {
    let sim =
        crate::lua_api::methods::borrow_state(state).expect("spellbook requires simulator state");
    player_catalogue(&sim)
}

pub(crate) fn slot_at(lines: &'static [SkillLineData], slot: i32) -> Option<SpellbookSlot> {
    let mut remaining = usize::try_from(slot.checked_sub(1)?).ok()?;
    for (index, line) in lines.iter().enumerate() {
        if let Some(entry) = line.spells.get(remaining) {
            return Some((index as i32 + 1, entry, line));
        }
        remaining -= line.spells.len();
    }
    None
}

pub(crate) fn player_slot(state: &rilua::vm::state::LuaState, slot: i32) -> Option<SpellbookSlot> {
    slot_at(catalogue_for_lua(state), slot)
}

pub(crate) fn line_at(
    lines: &'static [SkillLineData],
    index: i32,
) -> Option<&'static SkillLineData> {
    lines.get(usize::try_from(index.checked_sub(1)?).ok()?)
}

pub(crate) fn line_offset(lines: &[SkillLineData], index: i32) -> i32 {
    let preceding = index.saturating_sub(1).max(0) as usize;
    lines
        .iter()
        .take(preceding)
        .map(|line| line.spells.len() as i32)
        .sum()
}

/// Whether the book has the spell as `FUTURESPELL`.
pub(crate) fn is_future_spell(lines: &[SkillLineData], spell_id: u32) -> bool {
    let mut entries = lines.iter().flat_map(|line| line.spells);
    entries.any(|entry| entry.spell_id == spell_id && entry.is_future())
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

pub(crate) fn player_knows_spell(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    sim.known_spells.contains(&spell_id) || known_player_spells(sim).any(|known| known == spell_id)
}

/// The name list: the known spells that a text can name. A recipe is not in it, and on Mists no
/// hidden spell. A mount is. Wrath reads the slots of its own spellbook.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn known_name_spells(
    sim: &crate::lua_api::state::SimState,
) -> impl Iterator<Item = u32> {
    known_player_spells(sim).filter(|&spell_id| !is_recipe(spell_id) && !is_hidden(spell_id))
}

/// INFERRED: a recipe is a spell with the trade spell attribute.
fn is_recipe(spell_id: u32) -> bool {
    ACTIVE.separates_known_and_book_spells()
        && crate::spell_lookup::has_flag(spell_id, SpellFlag::TradeSpell)
}

#[cfg(not(feature = "client-wrath"))]
fn is_hidden(spell_id: u32) -> bool {
    #[cfg(feature = "client-mists")]
    return crate::class_spellbook::is_hidden(spell_id);
    #[cfg(not(feature = "client-mists"))]
    {
        let _ = spell_id;
        false
    }
}

/// A recipe or a mount is known and has no item in the book. Known gap: the `Mount` record flag
/// 0x100, which gives an item, is not in the mount data.
fn has_no_book_item(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    ACTIVE.separates_known_and_book_spells()
        && (is_recipe(spell_id) || is_mount_spell(sim, spell_id))
}

/// The known spells of the book lines that `known_spells` does not hold: the catalogue of Retail
/// and PTR, and the professions of the other clients.
fn known_book_spells(sim: &crate::lua_api::state::SimState) -> impl Iterator<Item = u32> {
    #[cfg(feature = "retail-12-1-5")]
    let lines = player_catalogue(sim);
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

fn is_of_abandoned_profession(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    let skill_line = match spell_id {
        2018 => 164,
        2575 | 2576 | 2656 | 2657 => 186,
        _ => return false,
    };
    sim.crafting.unlearned_profession_ids.contains(&skill_line)
}

/// The Retail paladin has the spells of his catalogue at each level.
#[cfg(feature = "retail-12-1-5")]
fn level_is_reached(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    if sim.player.class_index == 2 {
        return true;
    }
    let supplied = sim.spell_learn_levels.get(&spell_id).copied();
    let level = supplied.or_else(|| learned_level(spell_id));
    level.is_none_or(|level| i64::from(level) <= i64::from(sim.player.level))
}

#[cfg(not(feature = "retail-12-1-5"))]
fn level_is_reached(_sim: &crate::lua_api::state::SimState, _spell_id: u32) -> bool {
    true
}

/// Retail, PTR and Forever have the class talents of the `C_Traits` model.
fn talent_spells(sim: &crate::lua_api::state::SimState) -> impl Iterator<Item = u32> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    return super::missing_surface::traits::committed_talent_spells(sim);
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    {
        let _ = sim;
        std::iter::empty()
    }
}

pub(crate) fn find_catalogue_slot(lines: &[SkillLineData], spell_id: u32) -> Option<(i32, i32)> {
    lines
        .iter()
        .flat_map(|line| line.spells)
        .position(|entry| entry.spell_id == spell_id)
        .map(|index| (index as i32 + 1, 0))
}

/// The spells that the player's book lists as his: no `FUTURESPELL`, no off-spec line and no
/// abandoned profession, whose line stays in the catalogue.
fn held_book_spells(sim: &crate::lua_api::state::SimState) -> impl Iterator<Item = u32> {
    let lines = player_catalogue(sim).iter();
    lines
        .filter(|line| line.off_spec_id.is_none())
        .flat_map(|line| line.spells)
        .filter(|entry| !entry.is_future())
        .map(|entry| entry.spell_id)
        .filter(move |&spell_id| !is_of_abandoned_profession(sim, spell_id))
}

/// The book list: whether the player's book has the spell as a normal item. An override of a known
/// spell has no item (clean room answer 300).
pub(crate) fn book_has_spell(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    let is_held = held_book_spells(sim).any(|held| held == spell_id);
    if !ACTIVE.separates_known_and_book_spells() {
        return is_held;
    }
    let base = crate::c_api::spell_overrides::overridden_spell(sim, spell_id);
    if !player_knows_spell(sim, spell_id) || base.is_some_and(|base| player_knows_spell(sim, base))
    {
        return false;
    }
    is_held || has_unlisted_item(sim, spell_id)
}

/// Retail and PTR have a fixed catalogue: a learned spell or a talent spell that no line lists
/// counts as an item (INFERRED: the native book gives it one; the catalogue marks no hidden
/// spell). A spell of an imported bar does not. The books of the other clients list each learned
/// spell.
fn has_unlisted_item(sim: &crate::lua_api::state::SimState, spell_id: u32) -> bool {
    let is_learned = || {
        sim.known_spells.contains(&spell_id) || talent_spells(sim).any(|spell| spell == spell_id)
    };
    !crate::client_profile::LEARNS_FROM_CLASS_DATA
        && !has_no_book_item(sim, spell_id)
        && find_catalogue_slot(player_catalogue(sim), spell_id).is_none()
        && is_learned()
}

/// The slot of the spell in the player's book, if the book shows it as his: see
/// [`held_book_spells`].
pub(crate) fn held_book_slot(sim: &crate::lua_api::state::SimState, spell_id: u32) -> Option<i32> {
    let lines = player_catalogue(sim).iter();
    let index = lines
        .flat_map(|line| line.spells.iter().map(move |entry| (line, entry)))
        .position(|(line, entry)| {
            entry.spell_id == spell_id && line.off_spec_id.is_none() && !entry.is_future()
        })?;
    book_has_spell(sim, spell_id).then_some(index as i32 + 1)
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
pub(crate) fn split_spell_subtext(text: &str) -> Option<(&str, &str)> {
    let (name, rest) = text.rsplit_once('(')?;
    Some((name, rest.split(')').next().unwrap_or(rest)))
}

/// Name, subtext and icon of a spell of the client. Icon 0 is none.
pub(crate) fn spell_metadata(spell_id: u32) -> Option<(&'static str, &'static str, u32)> {
    let name = crate::spell_lookup::get_spell_name(spell_id)?;
    let subtext = crate::spells::get_spell(spell_id).map_or("", |spell| spell.subtext);
    let icon = crate::spell_lookup::get_spell_icon(spell_id).unwrap_or(0);
    Some((name, subtext, icon))
}

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn learned_level(spell_id: u32) -> Option<u32> {
    retail::learned_level(spell_id)
}

/// Number of skill lines.
pub fn num_skill_lines() -> i32 {
    SKILL_LINES.len() as i32
}

/// Get skill line data by 1-based index.
pub fn get_skill_line(index: i32) -> Option<&'static SkillLineData> {
    line_at(SKILL_LINES, index)
}

/// Convert a global spellbook slot index (1-based) to a spell entry.
/// Slots are contiguous across all skill lines.
pub fn get_spell_at_slot(
    slot: i32,
) -> Option<(i32, &'static SpellBookEntry, &'static SkillLineData)> {
    slot_at(SKILL_LINES, slot)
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

#[cfg(test)]
mod text_tests;
