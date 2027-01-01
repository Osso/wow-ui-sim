use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Default)]
pub struct TransmogSets {
    pub entries: Vec<TransmogSetInfo>,
    /// By set and inventory slot, counted from 1.
    pub slot_sources: BTreeMap<(i32, i32), Vec<i64>>,
    /// Disabled base filters; absence means checked, separate from outfit filters.
    pub base_filters: BTreeSet<i32>,
    pub latest_source: Option<i32>,
    pub camera_ids: (Option<u32>, Option<u32>),
    pub class_filter: Option<i32>,
}

#[derive(Debug, Clone, Default)]
pub struct TransmogSetPrimaryAppearanceInfo {
    pub appearance_id: i32,
    pub collected: bool,
}

#[derive(Debug, Clone, Default)]
pub struct TransmogSetItemInfo {
    pub item_id: i32,
    pub item_modified_appearance_id: i32,
    pub inventory_slot: i32,
    pub inventory_type: String,
}

#[derive(Debug, Clone, Default)]
pub struct TransmogSetInfo {
    pub set_id: i32,
    pub name: String,
    pub base_set_id: Option<i32>,
    pub description: Option<String>,
    pub label: Option<String>,
    pub expansion_id: i32,
    pub patch_id: i32,
    pub ui_order: i32,
    pub class_mask: i32,
    pub hidden_until_collected: bool,
    pub required_faction: Option<String>,
    pub collected: bool,
    pub favorite: bool,
    pub limited_time_set: bool,
    pub valid_for_character: bool,
    pub grant_as_preceding_variant: bool,
    /// Host filter classification, not a returned TransmogSetInfo field.
    pub is_pvp: bool,
    pub primary_appearances: Vec<TransmogSetPrimaryAppearanceInfo>,
    pub appearances: Vec<TransmogSetItemInfo>,
}

pub fn matches_class(entry: &TransmogSetInfo, class_id: i32) -> bool {
    let mask = 1_i32
        .checked_shl(class_id.saturating_sub(1) as u32)
        .unwrap_or(0);
    entry.class_mask == 0 || entry.class_mask & mask != 0
}

impl crate::lua_api::SimState {
    /// INFERRED: only collected sources belonging to a set activate its tab indicator.
    pub fn record_collected_set_source(&mut self, source: i32) {
        if self.transmog_sets.contains_source(source) {
            self.transmog_sets.latest_source = Some(source);
            self.transmog_new_sources.insert(i64::from(source));
        }
    }
}

impl TransmogSets {
    pub fn base_filter(&self, index: i32) -> bool {
        !self.base_filters.contains(&index)
    }

    pub fn set_base_filter(&mut self, index: i32, checked: bool) -> bool {
        if checked {
            self.base_filters.remove(&index)
        } else {
            self.base_filters.insert(index)
        }
    }

    pub fn visible_base_sets(&self) -> impl Iterator<Item = &TransmogSetInfo> + '_ {
        self.entries.iter().filter(|entry| {
            let collection = if entry.collected { 1 } else { 2 };
            let content = if entry.is_pvp { 4 } else { 3 };
            is_base_set(entry)
                && self.is_visible_for_class(entry)
                && self.base_filter(collection)
                && self.base_filter(content)
        })
    }

    pub fn is_visible_for_class(&self, entry: &TransmogSetInfo) -> bool {
        let valid = self
            .class_filter
            .map_or(entry.valid_for_character, |class| {
                matches_class(entry, class)
            });
        valid && (!entry.hidden_until_collected || entry.collected)
    }

    fn contains_source(&self, source: i32) -> bool {
        self.entries
            .iter()
            .any(|entry| self.source_ids(entry).any(|id| id == i64::from(source)))
    }

    pub fn retain_latest_source(&mut self) {
        self.latest_source = self
            .latest_source
            .filter(|&source| self.contains_source(source));
    }

    pub fn source_ids<'a>(&'a self, entry: &'a TransmogSetInfo) -> impl Iterator<Item = i64> + 'a {
        let id = entry.set_id;
        let appearance_ids = entry
            .appearances
            .iter()
            .map(|item| i64::from(item.item_modified_appearance_id));
        let slot_ids = self
            .slot_sources
            .range((id, i32::MIN)..=(id, i32::MAX))
            .flat_map(|(_, ids)| ids.iter().copied());
        appearance_ids.chain(slot_ids)
    }
}

pub fn is_base_set(entry: &TransmogSetInfo) -> bool {
    entry
        .base_set_id
        .is_none_or(|base_id| base_id == entry.set_id)
}
