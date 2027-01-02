//! What only the tooltip shows of the bonus lists of an item. VERIFIED (clean-room answer 708).

use super::{ParsedItemLink, bonus, scaling, tables};
use crate::client_profile::ACTIVE;
use crate::items::ItemInfo;
use crate::lua_api::SimState;

const HIGHEST_LEVEL: i32 = 1300;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct TooltipTraits {
    pub pvp_item_level: Option<i32>,
    /// The item is disenchanted without a rank.
    pub frees_disenchant: bool,
    /// The stats of the item are not chosen yet.
    pub has_random_stats: bool,
}

/// `item` has the level that the tooltip shows. The bonus data is of Retail and PTR.
pub fn tooltip_traits(
    sim: &SimState,
    link: &ParsedItemLink,
    item: &ItemInfo,
) -> Result<TooltipTraits, String> {
    if !ACTIVE.uses_retail_model() {
        return Ok(TooltipTraits::default());
    }
    let key_level = sim.encounter_journal.preview_key_level;
    let descriptor = &link.descriptor;
    let accumulator = bonus::linked_accumulator(descriptor, item, item.item_level, key_level)?;
    Ok(TooltipTraits {
        pvp_item_level: pvp_item_level(&accumulator, descriptor.item_id, item)?,
        frees_disenchant: accumulator.frees_disenchant,
        has_random_stats: accumulator.has_random_stats,
    })
}

/// A level without a value in the present era becomes the item level.
fn pvp_item_level(
    accumulator: &bonus::Accumulator,
    item_id: u32,
    item: &ItemInfo,
) -> Result<Option<i32>, String> {
    let stored = accumulator.pvp_level();
    if stored == 0 {
        return Ok(None);
    }
    let level = scaling::convert_eras(accumulator, &tables::item_scaling(item_id), stored)?;
    let is_level = (1..=HIGHEST_LEVEL).contains(&level);
    Ok(Some(if is_level {
        level
    } else {
        i32::from(item.item_level)
    }))
}
