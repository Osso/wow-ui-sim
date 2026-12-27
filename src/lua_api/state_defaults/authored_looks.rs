//! Authored wardrobe rows of the clients without real armor looks. The look ID is the row number.

use super::TransmogAppearance;

pub(super) fn appearances() -> impl Iterator<Item = TransmogAppearance> {
    DEFAULT_TRANSMOG_APPEARANCES
        .iter()
        .enumerate()
        .map(transmog_appearance_from_seed)
}

struct TransmogAppearanceSeed {
    category_id: i32,
    item_id: i32,
    is_collected: bool,
    source_type: i32,
}

// Source types: JournalEncounter=1, Quest=2, Vendor=3, WorldDrop=4.
const DEFAULT_TRANSMOG_APPEARANCES: [TransmogAppearanceSeed; 63] = [
    t(1, 31110, true, 1),
    t(1, 34333, true, 1),
    t(1, 44006, true, 2),
    t(1, 77154, true, 1),
    t(1, 99999, false, 4),
    t(2, 30055, true, 1),
    t(2, 34392, true, 1),
    t(2, 50853, true, 1),
    t(2, 77166, true, 1),
    t(2, 99998, false, 3),
    t(3, 27878, true, 1),
    t(3, 34241, true, 1),
    t(3, 65108, true, 2),
    t(3, 77098, true, 4),
    t(3, 99997, false, 4),
    t(4, 30129, true, 1),
    t(4, 34215, true, 1),
    t(4, 50078, true, 1),
    t(4, 77171, true, 1),
    t(4, 99996, false, 3),
    t(5, 16059, true, 3),
    t(5, 4330, true, 3),
    t(6, 5976, true, 3),
    t(7, 30067, true, 1),
    t(7, 34431, true, 1),
    t(7, 50611, true, 1),
    t(7, 77162, true, 4),
    t(7, 99995, false, 4),
    t(8, 30113, true, 1),
    t(8, 34342, true, 1),
    t(8, 50610, true, 1),
    t(8, 77160, true, 1),
    t(8, 99994, false, 2),
    t(9, 30034, true, 1),
    t(9, 34485, true, 1),
    t(9, 50069, true, 1),
    t(9, 77164, true, 4),
    t(9, 99993, false, 3),
    t(10, 30126, true, 1),
    t(10, 34180, true, 1),
    t(10, 50063, true, 1),
    t(10, 77155, true, 1),
    t(10, 99992, false, 2),
    t(11, 30032, true, 1),
    t(11, 34567, true, 1),
    t(11, 50607, true, 1),
    t(11, 77159, true, 4),
    t(11, 99991, false, 4),
    t(14, 28573, true, 1),
    t(14, 34247, true, 1),
    t(14, 50070, true, 1),
    t(14, 77188, true, 1),
    t(14, 99990, false, 1),
    t(23, 30723, true, 1),
    t(23, 34182, true, 1),
    t(23, 50731, true, 4),
    t(23, 77196, true, 1),
    t(23, 99989, false, 4),
    t(18, 28606, true, 1),
    t(18, 34185, true, 1),
    t(18, 50729, true, 1),
    t(18, 77167, true, 4),
    t(18, 99988, false, 3),
];

const fn t(
    category_id: i32,
    item_id: i32,
    is_collected: bool,
    source_type: i32,
) -> TransmogAppearanceSeed {
    TransmogAppearanceSeed {
        category_id,
        item_id,
        is_collected,
        source_type,
    }
}

fn transmog_appearance_from_seed(
    (index, seed): (usize, &TransmogAppearanceSeed),
) -> TransmogAppearance {
    let appearance_id = index as i32 + 1;

    TransmogAppearance {
        source_id: appearance_id,
        visual_id: appearance_id,
        category_id: seed.category_id,
        item_id: seed.item_id,
        is_collected: seed.is_collected,
        source_type: seed.source_type,
        item_mod_id: 0,
        inventory_type: None,
    }
}
