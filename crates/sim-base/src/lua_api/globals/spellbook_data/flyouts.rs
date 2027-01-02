//! The flyouts of the class tables, as items of the book of Retail, PTR and Forever.
//! See `docs/specs/spell-book-flyouts.md`.

use super::{SkillLineData, SpellBookEntry};
use crate::lua_api::state::SimState;
use crate::use_requirements::player_is_of_races;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use std::collections::HashSet;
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
const ROWS: &str = include_str!("../../../../../../data/blizzard/spellbook/flyouts-retail.tsv");
#[cfg(feature = "client-wowforever")]
const ROWS: &str = include_str!("../../../../../../data/blizzard/spellbook/flyouts-wowforever.tsv");
/// Not read for the other clients.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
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

/// The flyouts that `known` spells of one tab activate, without those that an earlier tab has
/// (VERIFIED on Retail and Forever, clean room answer 712): the player knows a member, and the class
/// and the race fit.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn activated(
    sim: &SimState,
    known: &[u32],
    earlier: &mut HashSet<u32>,
) -> Vec<&'static Flyout> {
    let has_member = |flyout: &&Flyout| flyout.spells.iter().any(|id| known.contains(id));
    let of_player = all().iter().filter(|flyout| is_of_player(sim, flyout));
    of_player
        .filter(has_member)
        .filter(|flyout| earlier.insert(flyout.id))
        .collect()
}

/// VERIFIED (answer 712): Retail hides the row of each known spell that any flyout has; Forever shows
/// it. INFERRED: PTR shows it, because its stock book has the filter and the setting of Forever. The
/// hidden rows are not in the book of the simulator.
#[cfg(feature = "retail-12-1-5")]
pub(super) fn hides_row(entry: &SpellBookEntry) -> bool {
    crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail
        && !entry.is_future()
        && is_member(entry.spell_id)
}

pub fn is_member(spell_id: u32) -> bool {
    all().iter().any(|flyout| flyout.spells.contains(&spell_id))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn item(flyout: &Flyout) -> SpellBookEntry {
    SpellBookEntry {
        spell_id: 0,
        is_passive: false,
        available_level: 0,
        flyout_id: flyout.id,
    }
}
