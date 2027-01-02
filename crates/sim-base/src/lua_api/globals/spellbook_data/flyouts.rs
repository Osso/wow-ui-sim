//! The flyouts of the class tables, as items of the book of Retail and PTR.
//! See `docs/specs/spell-book-flyouts.md`.

use super::{SkillLineData, SpellBookEntry};
use crate::lua_api::state::SimState;
use crate::use_requirements::player_is_of_races;
use std::sync::OnceLock;

pub struct Flyout {
    pub id: u32,
    class_mask: u32,
    /// 0: all races.
    race_mask: u64,
    pub icon_id: u32,
    pub spells: Vec<u32>,
    pub name: &'static str,
    pub description: &'static str,
}

#[cfg(feature = "retail-12-1-5")]
const ROWS: &str = include_str!("../../../../../../data/spellbook/flyouts-retail.tsv");
/// The book of the other clients has no flyouts: their class tables name no flyout (Forever) or are
/// not read for them.
#[cfg(not(feature = "retail-12-1-5"))]
const ROWS: &str = "";

/// The rows in the order of their IDs.
pub fn all() -> &'static [Flyout] {
    static FLYOUTS: OnceLock<Vec<Flyout>> = OnceLock::new();
    FLYOUTS.get_or_init(|| {
        ROWS.lines()
            .filter(|line| !line.starts_with('#'))
            .map(|line| parse(line).unwrap_or_else(|| panic!("bad flyout row: {line}")))
            .collect()
    })
}

fn parse(line: &'static str) -> Option<Flyout> {
    let mut fields = line.split('\t');
    Some(Flyout {
        id: fields.next()?.parse().ok()?,
        class_mask: fields.next()?.parse().ok()?,
        race_mask: fields.next()?.parse().ok()?,
        icon_id: fields.next()?.parse().ok()?,
        spells: (fields.next()?.split(','))
            .map(|id| id.parse().ok())
            .collect::<Option<_>>()?,
        name: fields.next()?,
        description: fields.next()?,
    })
}

pub fn flyout(id: u32) -> Option<&'static Flyout> {
    let index = all().binary_search_by_key(&id, |flyout| flyout.id).ok()?;
    all().get(index)
}

/// The item is the spell, or a flyout with the spell.
pub fn shows(entry: &SpellBookEntry, spell_id: u32) -> bool {
    match flyout(entry.flyout_id) {
        Some(flyout) => flyout.spells.contains(&spell_id),
        None => entry.spell_id == spell_id,
    }
}

/// The slot of the first flyout with the spell.
pub fn slot_with(lines: &[SkillLineData], spell_id: u32) -> Option<i32> {
    let mut entries = lines.iter().flat_map(|line| line.spells);
    let index = entries.position(|entry| entry.is_flyout() && shows(entry, spell_id))?;
    Some(index as i32 + 1)
}

/// The icon of a flyout of the host, or of the table.
pub fn icon(sim: &SimState, id: u32) -> Option<u32> {
    match sim.spell_flyouts.get(&id) {
        Some(flyout) => flyout.texture_id,
        None => flyout(id).map(|flyout| flyout.icon_id),
    }
}

pub fn is_of_player(sim: &SimState, flyout: &Flyout) -> bool {
    let class_bit = 1 << (sim.player.class_index - 1).clamp(0, 31);
    flyout.class_mask & class_bit != 0
        && (flyout.race_mask == 0 || player_is_of_races(sim, flyout.race_mask))
}

/// Put the known members of each flyout of the class and race into one item, in the tab of the
/// members. INFERRED: a member that the player learns later keeps its own item, and a flyout without a
/// known member has none.
#[cfg(feature = "retail-12-1-5")]
pub(super) fn gather(sim: &SimState, spells: &mut Vec<SpellBookEntry>) {
    for flyout in all().iter().filter(|flyout| is_of_player(sim, flyout)) {
        let count = spells.len();
        spells.retain(|entry| entry.is_future() || !flyout.spells.contains(&entry.spell_id));
        if spells.len() < count {
            spells.push(SpellBookEntry {
                spell_id: 0,
                is_passive: false,
                available_level: 0,
                flyout_id: flyout.id,
            });
        }
    }
}
