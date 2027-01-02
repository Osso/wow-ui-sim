//! The levels of `C_Item.GetDetailedItemLevelInfo`. VERIFIED on Retail (clean-room answer 679).

use super::{ParsedItemLink, bonus, scaling, tables};
use crate::client_profile::ACTIVE;
use crate::items::{ItemInfo, row_level};
use crate::lua_api::SimState;

const SCALING_LEVEL: u8 = 9;

pub struct DetailedLevel {
    pub actual: u16,
    /// The level of the `ItemSparse` row, before the curve of the era.
    pub sparse: u16,
}

/// `None` for an unknown item. The level of the player does not count, and neither does the
/// default bonus tree: only the level and the bonus lists of the link.
pub fn detailed_level(
    sim: &SimState,
    link: &ParsedItemLink,
) -> Result<Option<DetailedLevel>, String> {
    let item_id = link.descriptor.item_id;
    let Some(item) = sim.item_info(item_id) else {
        return Ok(None);
    };
    let host_row = sim.item_overrides.get(item_id).is_some();
    let sparse = match row_level(item_id) {
        Some(level) if !host_row => level,
        _ => item.item_level,
    };
    let has_final_level = host_row && !link.descriptor.has_bonus_lists();
    let actual = if ACTIVE.uses_retail_model() && !has_final_level {
        calculated_level(link, item, sparse, sim.encounter_journal.preview_key_level)?
    } else {
        item.item_level
    };
    Ok(Some(DetailedLevel { actual, sparse }))
}

fn calculated_level(
    link: &ParsedItemLink,
    item: &ItemInfo,
    sparse: u16,
    key_level: i32,
) -> Result<u16, String> {
    let descriptor = &link.descriptor;
    let scaling = tables::item_scaling(descriptor.item_id);
    let link_level = link.link_level as i32;
    if scaling.player_level_curve != 0 {
        return scaling::player_curve_level(scaling.player_level_curve, link_level);
    }
    let level = match descriptor.modifier(SCALING_LEVEL) as i32 {
        0 => link_level,
        level => level,
    };
    let accumulator = bonus::linked_accumulator(descriptor, item, sparse, key_level)?;
    let level = scaling::resolve_level(&accumulator, descriptor, &scaling, sparse, level)?;
    Ok(level as u16)
}
