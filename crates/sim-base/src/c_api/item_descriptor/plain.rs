//! The level of an item without bonus lists, on Retail and PTR. See `docs/specs/item-levels.md`.
//! INFERRED from public item levels: such an item takes one scaling list of its default bonus tree.

use super::ItemDescriptor;
use super::bonus;
use super::scaling;
use super::tables::{self, BonusRow};
use std::collections::HashMap;
use std::sync::LazyLock;

/// Written by `tools/gen_plain_item_scaling.py`: each item ID is the distance to the one before it.
const SCALING: &str = include_str!("../../../../../data/item-descriptor/plain-scaling.tsv");

/// The bonus type (49 or 51) and the scaling config of each item that has a default scaling list.
static SCALING_BY_ITEM: LazyLock<HashMap<u32, (u8, i32)>> =
    LazyLock::new(|| SCALING.lines().skip(1).flat_map(items_of_line).collect());

fn items_of_line(line: &str) -> Vec<(u32, (u8, i32))> {
    let mut fields = line.split('\t');
    let mut field = || fields.next().expect("three columns");
    let kind = field().parse().expect("a bonus type");
    let config = field().parse().expect("a scaling config");
    field()
        .split(' ')
        .map(|distance| distance.parse::<u32>().expect("a distance"))
        .scan(0, |item, distance| {
            *item += distance;
            Some((*item, (kind, config)))
        })
        .collect()
}

pub(super) fn scaling_row(item_id: u32) -> Option<BonusRow> {
    let (kind, config) = *SCALING_BY_ITEM.get(&item_id)?;
    Some(BonusRow {
        list_id: 0,
        order_index: 0,
        kind,
        values: [config, 0, 0, 0],
    })
}

/// The level for a player of the highest level. An item keeps the level of its row when the
/// tables have no value for its curve (`tables::ABSENT_CURVES`).
pub(crate) fn plain_level(item_id: u32, row_level: u16) -> u16 {
    level(item_id, row_level).unwrap_or(row_level)
}

fn level(item_id: u32, row_level: u16) -> Result<u16, String> {
    let accumulator = bonus::plain_accumulator(item_id)?;
    let level = scaling::resolve_level(
        &accumulator,
        &ItemDescriptor::catalog(item_id),
        &tables::item_scaling(item_id),
        row_level,
        scaling::HIGHEST_PLAYER_LEVEL,
    )?;
    Ok(level as u16)
}

#[cfg(all(test, any(feature = "client-retail", feature = "client-ptr")))]
mod tests {
    use crate::c_api::item_descriptor::{ItemBonusContext, ItemDescriptor};
    use crate::items::get_item;
    use crate::lua_api::SimState;

    /// The levels that Wowhead shows for the item with the bonus list (2027-01-01).
    #[test]
    fn a_bonus_list_gives_the_public_level_of_its_version() {
        let levels = [
            // Raid versions.
            (71588, 9054, 45),
            (71588, 9055, 46),
            (87130, 9060, 44),
            (87130, 9063, 45),
            // The version of a heroic dungeon, and the one that follows the player.
            (37715, 4196, 34),
            (37715, 6710, 83),
            (14457, 6654, 74),
            (134603, 1723, 201),
            // The plain, rare and epic versions.
            (63169, 13617, 80),
            (63169, 13618, 83),
            (63169, 13619, 86),
        ];
        let sim = SimState::default();
        let shown = levels.map(|(item_id, list, _)| {
            let descriptor = ItemDescriptor {
                bonus_context: Some(ItemBonusContext {
                    creation_context: 0,
                    bonus_list_ids: vec![list],
                }),
                ..ItemDescriptor::catalog(item_id)
            };
            let item = descriptor.resolve(&sim, 90).expect("a known list");
            (item_id, list, item.expect("a Retail item").item_level)
        });
        assert_eq!(shown, levels);
    }

    /// The levels that Wowhead shows (2027-01-01).
    #[test]
    fn items_without_bonus_lists_have_the_public_level() {
        let levels = [
            // The curve of the era only.
            (22268, 13),
            (134372, 17),
            (185153, 37),
            (175916, 44),
            (201680, 72),
            (232746, 86),
            // The default list only names another list.
            (193540, 72),
            (36504, 14),
            // A scaling list with a fixed level.
            (237948, 180),
            (244598, 201),
            (35149, 44),
            (126349, 53),
            // A scaling list that follows the player.
            (14457, 74),
            // The plain version of three.
            (63169, 80),
            (9538, 80),
        ];
        let shown = levels.map(|(id, _)| (id, get_item(id).expect("a Retail item").item_level));
        assert_eq!(shown, levels);
    }
}
