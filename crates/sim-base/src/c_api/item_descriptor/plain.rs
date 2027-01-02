//! The level of an item without bonus lists, on Retail and PTR. See `docs/specs/item-levels.md`.

use super::ItemDescriptor;
use super::bonus::Accumulator;
use super::scaling;
use super::tables;

/// The level for a player of the highest level. An item keeps the level of its row when the
/// tables have no value for its curve (`tables::ABSENT_CURVES`).
pub(crate) fn plain_level(item_id: u32, row_level: u16) -> u16 {
    let level = scaling::resolve_level(
        &Accumulator::empty(),
        &ItemDescriptor::catalog(item_id),
        &tables::item_scaling(item_id),
        row_level,
        scaling::HIGHEST_PLAYER_LEVEL,
    );
    level.map_or(row_level, |level| level as u16)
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

    /// Without a bonus list only the curve of the era counts. The first 16 levels are also those
    /// of Wowhead (2027-01-01); the last three have a default list, which a plain item ignores.
    #[test]
    fn an_item_without_bonus_lists_has_the_level_of_the_era_curve() {
        let levels = [
            (193540, 72),
            (22268, 13),
            (82815, 15),
            (126096, 16),
            (134372, 17),
            (152765, 17),
            (163931, 19),
            (183539, 26),
            (185153, 37),
            (175916, 44),
            (192391, 37),
            (201680, 72),
            (217079, 70),
            (193791, 53),
            (232746, 86),
            (225683, 53),
            (134603, 14),
            (63169, 13),
            (237948, 23),
        ];
        let shown = levels.map(|(id, _)| (id, get_item(id).expect("a Retail item").item_level));
        assert_eq!(shown, levels);
    }

    /// The levels that Wowhead shows for the item with the lists of the walk (2027-01-01): a raid
    /// item at the four difficulties, a dungeon item, and an old item that follows the player.
    #[test]
    fn the_bonus_trees_give_the_public_level_of_each_difficulty() {
        let levels = [
            (270171, 4, 282),
            (270171, 3, 295),
            (270171, 5, 308),
            (270171, 6, 321),
            (273796, 1, 259),
            (273796, 2, 276),
            (273796, 16, 292),
            (273796, 23, 292),
            (2169, 1, 83),
            (2169, 2, 10),
        ];
        let sim = SimState::default();
        let shown = levels.map(|(item_id, context, _)| {
            let descriptor = ItemDescriptor::of_source(item_id, context);
            let item = descriptor.resolve(&sim, 90).expect("known lists");
            (item_id, context, item.expect("a Retail item").item_level)
        });
        assert_eq!(shown, levels);
    }

    /// The levels of a dungeon item for a keystone of +2, +5 and +10 (Wowhead, 2027-01-01, for the lists
    /// of the walk).
    #[test]
    fn the_keystone_level_selects_the_public_level() {
        let mut sim = SimState::default();
        let levels = [2, 5, 10].map(|key_level| {
            sim.encounter_journal.preview_key_level = key_level;
            let item = ItemDescriptor::of_source(273796, 16).resolve(&sim, 90);
            item.expect("known lists")
                .expect("a Retail item")
                .item_level
        });
        assert_eq!(levels, [292, 295, 305]);
    }

    /// INFERRED: the server rolls Speed, Leech, Avoidance and Indestructible for a dropped item.
    #[test]
    fn a_preview_has_no_random_stats() {
        let sim = SimState::default();
        let item = ItemDescriptor::of_source(270171, 5).resolve(&sim, 90);
        let item = item.expect("known lists").expect("a Retail item");
        let random = 61..=64;
        let stats = item.stat_modifier_bonus_stat;
        assert!(!stats.iter().any(|stat| random.contains(&i32::from(*stat))));
    }
}
