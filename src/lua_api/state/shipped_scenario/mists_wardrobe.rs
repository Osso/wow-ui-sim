//! Mists wardrobe showcase: exact 5.5.4 source rows, authored collection membership.
//! Rows: data/db2/mists-5.5.4.70268/wardrobe-provenance.json.
use super::*;
use crate::c_api::c_transmog_sets::{
    TransmogSetInfo, TransmogSetItemInfo, TransmogSetPrimaryAppearanceInfo,
    transmog_slot_for_inventory_type,
};
use crate::lua_api::game_data::RACE_DATA;
use crate::lua_api::state_types::TransmogAppearance;
use sim_data_profile::wardrobe_mists::{SETS, SOURCES, WardrobeSet, WardrobeSource};

// TransmogSet.Flags. INFERRED from the paired faction sets and Gladiator sets.
const HIDDEN_UNTIL_COLLECTED: i32 = 0x2;
const ALLIANCE_ONLY: i32 = 0x4;
const HORDE_ONLY: i32 = 0x8;
const PVP: i32 = 0x10;
/// Authored: the scenario owns the sets of the first two expansions.
const LAST_OWNED_EXPANSION: i32 = 2;

impl SimState {
    pub(super) fn seed_scenario_mists_wardrobe(&mut self) {
        let sets = self.mists_faction_sets();
        let collected = authored_collection(&sets);
        self.world.transmog_appearances.clear();
        for source in SOURCES {
            self.seed_mists_source(source, collected.contains(&source.id));
        }
        for set in sets {
            self.seed_mists_set(set, &collected);
        }
    }

    fn mists_faction_sets(&self) -> Vec<&'static WardrobeSet> {
        let (_, _, faction) = RACE_DATA[self.player.race_index];
        let other_faction = if faction == "Horde" {
            ALLIANCE_ONLY
        } else {
            HORDE_ONLY
        };
        SETS.iter()
            .filter(|set| set.flags & other_faction == 0)
            .collect()
    }

    fn seed_mists_source(&mut self, source: &WardrobeSource, collected: bool) {
        let id = i64::from(source.id);
        self.transmog_appearance_sources
            .insert(id, source_info(source, collected));
        self.transmog_collectable_sources
            .insert(id, source.source_type != 0);
        self.collection_observation
            .supply_unconditional_source(id, collected);
        if collected {
            self.world.collected_transmogs.insert(source.id);
        }
        self.world.transmog_appearances.push(TransmogAppearance {
            source_id: source.id,
            visual_id: source.visual,
            category_id: source.category,
            item_id: source.item,
            is_collected: collected,
            source_type: source.source_type,
            item_mod_id: source.modifier,
            inventory_type: Some(source.inventory_type),
        });
    }

    fn seed_mists_set(&mut self, set: &WardrobeSet, collected: &HashSet<i32>) {
        let mut entry = self.mists_set_info(set);
        for &(id, primary) in set.sources {
            let source = wardrobe_source(id);
            if primary {
                entry
                    .primary_appearances
                    .push(TransmogSetPrimaryAppearanceInfo {
                        appearance_id: id,
                        collected: collected.contains(&id),
                    });
            }
            entry.appearances.push(set_item(source));
            if let Some(slot) = transmog_slot_for_inventory_type(source.inventory_type) {
                self.transmog_sets
                    .slot_sources
                    .entry((set.id, slot))
                    .or_default()
                    .push(i64::from(id));
            }
        }
        self.transmog_sets.entries.push(entry);
    }

    fn mists_set_info(&self, set: &WardrobeSet) -> TransmogSetInfo {
        let class_bit = 1 << (self.player.class_index - 1);
        let faction = match set.flags & (ALLIANCE_ONLY | HORDE_ONLY) {
            ALLIANCE_ONLY => Some("Alliance".to_string()),
            HORDE_ONLY => Some("Horde".to_string()),
            _ => None,
        };
        let text = |value: &str| (!value.is_empty()).then(|| value.to_string());
        TransmogSetInfo {
            set_id: set.id,
            name: set.name.into(),
            base_set_id: (set.base != 0).then_some(set.base),
            description: text(set.description),
            label: text(set.label),
            expansion_id: set.expansion,
            patch_id: set.patch,
            ui_order: set.order,
            class_mask: set.class_mask,
            hidden_until_collected: set.flags & HIDDEN_UNTIL_COLLECTED != 0,
            required_faction: faction,
            collected: is_owned(set),
            valid_for_character: set.class_mask == 0 || set.class_mask & class_bit != 0,
            is_pvp: set.flags & PVP != 0,
            ..Default::default()
        }
    }
}

fn is_owned(set: &WardrobeSet) -> bool {
    set.expansion <= LAST_OWNED_EXPANSION
}

/// Every source of an owned set, and every second source outside the sets.
fn authored_collection(sets: &[&WardrobeSet]) -> HashSet<i32> {
    let in_sets: HashSet<i32> = SETS
        .iter()
        .flat_map(|set| set.sources.iter().map(|&(id, _)| id))
        .collect();
    let owned = sets
        .iter()
        .filter(|set| is_owned(set))
        .flat_map(|set| set.sources.iter().map(|&(id, _)| id));
    let loose = SOURCES
        .iter()
        .map(|source| source.id)
        .filter(|id| !in_sets.contains(id))
        .step_by(2);
    owned.chain(loose).collect()
}

fn wardrobe_source(id: i32) -> &'static WardrobeSource {
    let index = SOURCES
        .binary_search_by_key(&id, |source| source.id)
        .expect("the generator writes every set source");
    &SOURCES[index]
}

fn set_item(source: &WardrobeSource) -> TransmogSetItemInfo {
    TransmogSetItemInfo {
        item_id: source.item,
        item_modified_appearance_id: source.id,
        inventory_slot: equipment_slot(source.inventory_type),
        inventory_type: crate::c_api::item_spell::equip_location_token(source.inventory_type)
            .into(),
    }
}

/// Equipment slot of an armor or weapon inventory type.
fn equipment_slot(inventory_type: i32) -> i32 {
    match inventory_type {
        20 => 5,
        16 => 15,
        14 | 22 | 23 => 17,
        13 | 15 | 17 | 21 | 25 | 26 => 16,
        armor => armor,
    }
}

fn source_info(source: &WardrobeSource, collected: bool) -> AppearanceSourceInfo {
    AppearanceSourceInfo {
        category: source.category,
        item_appearance_id: i64::from(source.visual),
        can_have_illusion: matches!(source.inventory_type, 13 | 17 | 21 | 22),
        icon: source.icon,
        is_collected: collected,
        item_link: format!("item:{}", source.item),
        transmoglink: String::new(),
        source_type: (source.source_type != 0).then_some(source.source_type),
        item_subclass: source.subclass,
        ignore_model_attachment_checks_for_illusion: false,
    }
}
