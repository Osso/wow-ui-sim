//! Retail wardrobe showcase: exact source rows, authored collection membership.
use super::*;
use crate::c_api::c_transmog_sets::{
    TransmogSetInfo, TransmogSetItemInfo, TransmogSetPrimaryAppearanceInfo,
};
use crate::lua_api::state_types::TransmogAppearance;

// (source ID, visual ID, item ID, inventory type, modifier, source type, subclass, icon, primary).
type Source = (i32, i32, i32, i32, i32, i32, i32, i64, bool);

struct SetSeed {
    id: i32,
    name: &'static str,
    base: Option<i32>,
    label: &'static str,
    expansion: i32,
    patch: i32,
    order: i32,
    collected: bool,
    sources: &'static [Source],
}

impl SimState {
    pub(super) fn seed_scenario_wardrobe(&mut self) {
        for seed in SETS {
            let mut entry = TransmogSetInfo {
                set_id: seed.id,
                name: seed.name.into(),
                base_set_id: seed.base,
                description: Some(seed.label.into()),
                label: Some(seed.label.into()),
                expansion_id: seed.expansion,
                patch_id: seed.patch,
                ui_order: seed.order,
                class_mask: 2,
                collected: seed.collected,
                valid_for_character: self.player.class_index == 2,
                ..Default::default()
            };
            for source in seed.sources {
                self.seed_wardrobe_source(&mut entry, *source);
            }
            self.transmog_sets.entries.push(entry);
        }
    }

    fn seed_wardrobe_source(&mut self, entry: &mut TransmogSetInfo, source: Source) {
        let (id, _, item, inv, _, _, _, _, primary) = source;
        let (_, slot, inventory_type) = armor_slot(inv);
        let collected = entry.collected || (entry.set_id == 5446 && inv == 1);
        if primary {
            entry
                .primary_appearances
                .push(TransmogSetPrimaryAppearanceInfo {
                    appearance_id: id,
                    collected,
                });
        }
        entry.appearances.push(TransmogSetItemInfo {
            item_id: item,
            item_modified_appearance_id: id,
            inventory_slot: slot,
            inventory_type: inventory_type.into(),
        });
        let transmog_slot = crate::c_api::c_transmog_sets::transmog_slot_for_inventory_type(inv)
            .expect("armor inventory type");
        self.transmog_sets
            .slot_sources
            .entry((entry.set_id, transmog_slot))
            .or_default()
            .push(i64::from(id));
        self.seed_appearance_record(source, collected);
    }

    fn seed_appearance_record(&mut self, source: Source, collected: bool) {
        let (id, visual, item, inv, modifier, source_type, _, _, _) = source;
        let (category, _, _) = armor_slot(inv);
        self.world.transmog_appearances.push(TransmogAppearance {
            source_id: id,
            visual_id: visual,
            category_id: category,
            item_id: item,
            is_collected: collected,
            source_type,
            item_mod_id: modifier,
            inventory_type: Some(inv),
        });
        self.transmog_appearance_sources
            .insert(i64::from(id), appearance_source_info(source, collected));
        if collected {
            self.world.collected_transmogs.insert(id);
        }
    }
}

fn appearance_source_info(source: Source, collected: bool) -> AppearanceSourceInfo {
    let (_, visual, item, inv, _, source_type, subclass, icon, _) = source;
    AppearanceSourceInfo {
        category: armor_slot(inv).0,
        item_appearance_id: i64::from(visual),
        can_have_illusion: false,
        icon,
        is_collected: collected,
        item_link: format!("item:{item}"),
        transmoglink: String::new(),
        source_type: Some(source_type),
        item_subclass: subclass,
        ignore_model_attachment_checks_for_illusion: false,
    }
}

// Inventory type -> collection category, equipment slot and item equip-location token.
fn armor_slot(inv: i32) -> (i32, i32, &'static str) {
    match inv {
        1 => (1, 1, "INVTYPE_HEAD"),
        3 => (2, 3, "INVTYPE_SHOULDER"),
        5 => (4, 5, "INVTYPE_CHEST"),
        6 => (9, 6, "INVTYPE_WAIST"),
        7 => (10, 7, "INVTYPE_LEGS"),
        8 => (11, 8, "INVTYPE_FEET"),
        9 => (7, 9, "INVTYPE_WRIST"),
        10 => (8, 10, "INVTYPE_HAND"),
        16 => (3, 15, "INVTYPE_CLOAK"),
        _ => unreachable!("selected armor records have known inventory types"),
    }
}

// Exact DB2 inputs: data/db2/retail-12.1.5.70688/wardrobe-set-seed-provenance.json.
const SETS: &[SetSeed] = &[
    SetSeed {
        id: 3745,
        name: "Entombed Seraph's Radiance",
        base: Some(3747),
        label: "Heroic",
        expansion: 10,
        patch: 110000,
        order: 110002,
        collected: false,
        sources: &[
            (222658, 92060, 211993, 1, 1, 1, 4, 5567638, true),
            (194813, 92060, 212427, 1, 1, 1, 4, 5567638, false),
            (222644, 92061, 211991, 3, 1, 1, 4, 5567640, true),
            (222679, 92062, 211996, 5, 1, 1, 4, 5567635, true),
            (222637, 92063, 211990, 6, 1, 1, 4, 5567630, true),
            (222651, 92064, 211992, 7, 1, 1, 4, 5567639, true),
            (194793, 92064, 212422, 7, 1, 1, 4, 5567639, false),
            (222672, 92065, 211995, 8, 1, 1, 4, 5567632, true),
            (194877, 92065, 212443, 8, 1, 1, 4, 5567632, false),
            (222630, 92066, 211989, 9, 1, 1, 4, 5567633, true),
            (221142, 92066, 225587, 9, 1, 1, 4, 5567633, false),
            (222665, 92067, 211994, 10, 1, 1, 4, 5567636, true),
            (222623, 92068, 211988, 16, 1, 1, 1, 5567634, true),
        ],
    },
    SetSeed {
        id: 3747,
        name: "Entombed Seraph's Radiance",
        base: None,
        label: "Normal",
        expansion: 10,
        patch: 110000,
        order: 110001,
        collected: true,
        sources: &[
            (194503, 92027, 211993, 1, 0, 1, 4, 5567638, true),
            (194811, 92027, 212427, 1, 0, 1, 4, 5567638, false),
            (194501, 92028, 211991, 3, 0, 1, 4, 5567640, true),
            (194506, 92029, 211996, 5, 0, 1, 4, 5567635, true),
            (194500, 92030, 211990, 6, 0, 1, 4, 5567630, true),
            (222781, 92030, 225746, 6, 0, 1, 4, 5567630, false),
            (194502, 92031, 211992, 7, 0, 1, 4, 5567639, true),
            (194791, 92031, 212422, 7, 0, 1, 4, 5567639, false),
            (194505, 92032, 211995, 8, 0, 1, 4, 5567632, true),
            (194875, 92032, 212443, 8, 0, 1, 4, 5567632, false),
            (194499, 92033, 211989, 9, 0, 1, 4, 5567633, true),
            (221140, 92033, 225587, 9, 0, 1, 4, 5567633, false),
            (194504, 92034, 211994, 10, 0, 1, 4, 5567636, true),
            (194498, 92035, 211988, 16, 0, 1, 1, 5567634, true),
        ],
    },
    SetSeed {
        id: 5445,
        name: "Luminant Verdict's Vestments",
        base: Some(5446),
        label: "Raid Finder",
        expansion: 11,
        patch: 120000,
        order: 7000,
        collected: false,
        sources: &[
            (296551, 127392, 249961, 1, 4, 1, 4, 7319583, true),
            (296089, 127393, 249313, 3, 4, 1, 4, 7319576, false),
            (296527, 127393, 249959, 3, 4, 1, 4, 7319576, true),
            (296073, 127394, 249309, 5, 4, 1, 4, 7319581, false),
            (296587, 127394, 249964, 5, 4, 1, 4, 7319581, true),
            (296515, 127395, 249958, 6, 4, 1, 4, 7319577, true),
            (296081, 127396, 249311, 7, 4, 1, 4, 7319584, false),
            (296539, 127396, 249960, 7, 4, 1, 4, 7319584, true),
            (296165, 127397, 249332, 8, 4, 1, 4, 7319578, false),
            (296575, 127397, 249963, 8, 4, 1, 4, 7319578, true),
            (296503, 127398, 249957, 9, 4, 1, 4, 7319579, true),
            (296065, 127399, 249307, 10, 4, 1, 4, 7319582, false),
            (296563, 127399, 249962, 10, 4, 1, 4, 7319582, true),
            (296491, 127400, 249956, 16, 4, 1, 1, 7319580, true),
            (304551, 127395, 268289, 6, 4, 1, 4, 7319577, false),
            (296181, 127400, 249370, 16, 4, 1, 1, 7319580, false),
        ],
    },
    SetSeed {
        id: 5446,
        name: "Luminant Verdict's Vestments",
        base: None,
        label: "Normal",
        expansion: 11,
        patch: 120000,
        order: 7001,
        collected: false,
        sources: &[
            (296546, 127381, 249961, 1, 0, 1, 4, 7319583, true),
            (296088, 127382, 249313, 3, 0, 1, 4, 7319576, false),
            (296522, 127382, 249959, 3, 0, 1, 4, 7319576, true),
            (296072, 127383, 249309, 5, 0, 1, 4, 7319581, false),
            (296582, 127383, 249964, 5, 0, 1, 4, 7319581, true),
            (296510, 127384, 249958, 6, 0, 1, 4, 7319577, true),
            (296080, 127385, 249311, 7, 0, 1, 4, 7319584, false),
            (296534, 127385, 249960, 7, 0, 1, 4, 7319584, true),
            (296164, 127386, 249332, 8, 0, 1, 4, 7319578, false),
            (296570, 127386, 249963, 8, 0, 1, 4, 7319578, true),
            (296498, 127387, 249957, 9, 0, 1, 4, 7319579, true),
            (296064, 127388, 249307, 10, 0, 1, 4, 7319582, false),
            (296558, 127388, 249962, 10, 0, 1, 4, 7319582, true),
            (296486, 127389, 249956, 16, 0, 1, 1, 7319580, true),
            (304550, 127384, 268289, 6, 0, 1, 4, 7319577, false),
            (296180, 127389, 249370, 16, 0, 1, 1, 7319580, false),
        ],
    },
];
