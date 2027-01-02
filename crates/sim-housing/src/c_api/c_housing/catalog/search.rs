//! Which catalog entries a searcher selects. The rules are in
//! `docs/specs/housing-catalog-variants.md`.

use super::{
    ALL_CATEGORY_ID, HousingCatalogEntryID, HousingCatalogEntryPresentation,
    HousingCatalogEntryRecord, HousingCatalogEntryVariantID, HousingCatalogState,
};
use crate::lua_api::methods::{table_get_num, table_get_static, val_to_string};
use rilua::Val;
use rilua::vm::state::LuaState;
use std::cmp::Reverse;
use std::collections::HashSet;

const BASE_VARIANT: i32 = 0;
/// `Enum.HousingCatalogSortType`; the other member is `DateAdded`.
const SORT_ALPHABETICAL: i32 = 1;
/// `Enum.HousingCatalogEntryType.Room`.
const ROOM_ENTRY_TYPE: i32 = 2;
/// A tag of a group that stands for the entries without a tag of the group. Answer 680 names
/// -33 and 0xffffffff, which is -1 here; which of them is right is open.
const UNTAGGED: [i32; 2] = [-33, -1];

/// The parameters of a searcher, with the field names of `searcher.lua`.
pub(super) struct SearchParameters {
    customizable_only: bool,
    first_acquisition_bonus_only: bool,
    allowed_indoors: bool,
    allowed_outdoors: bool,
    collected: bool,
    uncollected: bool,
    stored_only: bool,
    base_variant_only: bool,
    category_id: Option<i32>,
    subcategory_id: Option<i32>,
    /// In lower case; an empty text does not restrict.
    text: String,
    tag_groups: Vec<TagGroup>,
    sort_type: i32,
}

struct TagGroup {
    active: Vec<i32>,
    inactive: Vec<i32>,
}

/// An entry with its display data; an entry without them has the documented defaults.
struct Candidate<'a> {
    id: HousingCatalogEntryVariantID,
    is_stored: bool,
    is_placed: bool,
    name: &'a str,
    presentation: &'a HousingCatalogEntryPresentation,
}

impl SearchParameters {
    pub(super) fn read(state: &mut LuaState, table: Val) -> Self {
        let number = |value| match value {
            Val::Num(number) => Some(number as i32),
            _ => None,
        };
        let category_id = number(table_get_static(state, table, "filteredCategoryID"));
        let subcategory_id = number(table_get_static(state, table, "filteredSubcategoryID"));
        let sort_type = number(table_get_static(state, table, "sortType"));
        let text = table_get_static(state, table, "searchText");
        let text = val_to_string(state, text).unwrap_or_default();
        let tag_groups = table_get_static(state, table, "tagGroups");
        let tag_groups = read_sequence(state, tag_groups)
            .into_iter()
            .map(|group| {
                let mut tags = |field| {
                    let tags = table_get_static(state, group, field);
                    let tags = read_sequence(state, tags).into_iter();
                    tags.filter_map(number).collect()
                };
                TagGroup {
                    active: tags("active"),
                    inactive: tags("inactive"),
                }
            })
            .collect();
        let mut flag = |field| table_get_static(state, table, field) == Val::Bool(true);
        Self {
            customizable_only: flag("CustomizableOnly"),
            first_acquisition_bonus_only: flag("FirstAcquisitionBonusOnly"),
            allowed_indoors: flag("AllowedIndoors"),
            allowed_outdoors: flag("AllowedOutdoors"),
            collected: flag("Collected"),
            uncollected: flag("Uncollected"),
            stored_only: flag("StoredOnly"),
            base_variant_only: flag("BaseVariantOnly"),
            category_id: category_id.filter(|id| *id != ALL_CATEGORY_ID),
            subcategory_id,
            text: text.to_ascii_lowercase(),
            tag_groups,
            sort_type: sort_type.unwrap_or(SORT_ALPHABETICAL),
        }
    }

    fn select(&self, catalog: &HousingCatalogState, entry: &Candidate) -> bool {
        self.select_kind(entry.presentation)
            && self.select_location(entry.presentation)
            && self.select_ownership(entry)
            && self.select_category(entry.presentation)
            && self
                .tag_groups
                .iter()
                .all(|group| group.select(entry.presentation))
            && self.select_text(catalog, entry)
    }

    /// INFERRED: names from A to Z. The entry type is descending, the IDs are ascending.
    fn sort_key(&self, entry: &Candidate) -> (Reverse<i32>, String, i32, i32) {
        let name = match self.sort_type {
            SORT_ALPHABETICAL => entry.name.to_ascii_lowercase(),
            _ => String::new(),
        };
        let id = entry.id;
        (
            Reverse(id.entry_type),
            name,
            id.record_id,
            id.variant_identifier,
        )
    }

    fn select_text(&self, catalog: &HousingCatalogState, entry: &Candidate) -> bool {
        self.text.is_empty()
            || text_fields(catalog, entry)
                .iter()
                .any(|field| field.to_ascii_lowercase().contains(&self.text))
    }

    fn select_category(&self, entry: &HousingCatalogEntryPresentation) -> bool {
        let has = |ids: &[i32], id: Option<i32>| id.is_none_or(|id| ids.contains(&id));
        has(&entry.category_ids, self.category_id)
            && has(&entry.subcategory_ids, self.subcategory_id)
    }

    fn select_kind(&self, entry: &HousingCatalogEntryPresentation) -> bool {
        (!self.customizable_only || entry.can_customize)
            && (!self.first_acquisition_bonus_only || entry.first_acquisition_bonus != 0)
    }

    fn select_location(&self, entry: &HousingCatalogEntryPresentation) -> bool {
        (self.allowed_indoors && entry.is_allowed_indoors)
            || (self.allowed_outdoors && entry.is_allowed_outdoors)
    }

    fn select_ownership(&self, entry: &Candidate) -> bool {
        let is_included = if entry.is_stored || entry.is_placed {
            self.collected
        } else {
            self.uncollected
        };
        is_included && (!self.stored_only || entry.is_stored)
    }
}

impl TagGroup {
    /// Any active tag of the group is enough. A group without an active tag does not restrict.
    fn select(&self, entry: &HousingCatalogEntryPresentation) -> bool {
        let has_any = |tags: &[i32]| tags.iter().any(|tag| entry.data_tags.contains_key(tag));
        let selects_untagged = self.active.iter().any(|tag| UNTAGGED.contains(tag));
        self.active.is_empty()
            || has_any(&self.active)
            || (selects_untagged && !has_any(&self.inactive))
    }
}

pub(super) fn find_entries(
    catalog: &HousingCatalogState,
    parameters: &SearchParameters,
) -> Vec<HousingCatalogEntryVariantID> {
    let no_data = HousingCatalogEntryPresentation::default();
    let ids: Vec<_> = if parameters.base_variant_only {
        catalog.entries.keys().map(base_variant).collect()
    } else {
        catalog.variants.keys().copied().collect()
    };
    let mut entries: Vec<_> = ids
        .into_iter()
        .map(|id| candidate(catalog, id, &no_data))
        .filter(|entry| parameters.select(catalog, entry))
        .collect();
    entries.sort_by_cached_key(|entry| parameters.sort_key(entry));
    entries.into_iter().map(|entry| entry.id).collect()
}

/// INFERRED: owned is in storage, unredeemed or placed, and each entry counts once.
pub(super) fn count_owned(
    catalog: &HousingCatalogState,
    results: &[HousingCatalogEntryVariantID],
) -> u64 {
    let entries: HashSet<_> = results.iter().map(base_entry).collect();
    let records = entries.iter().filter_map(|id| catalog.entries.get(id));
    records
        .flat_map(|record| {
            [
                record.total_num_stored,
                record.remaining_redeemable,
                record.total_num_placed,
            ]
        })
        .flatten()
        .map(u64::from)
        .sum()
}

fn base_entry(id: &HousingCatalogEntryVariantID) -> HousingCatalogEntryID {
    HousingCatalogEntryID {
        record_id: id.record_id,
        entry_type: id.entry_type,
    }
}

fn base_variant(entry: &HousingCatalogEntryID) -> HousingCatalogEntryVariantID {
    HousingCatalogEntryVariantID {
        record_id: entry.record_id,
        entry_type: entry.entry_type,
        variant_identifier: BASE_VARIANT,
    }
}

fn text_fields<'a>(catalog: &'a HousingCatalogState, entry: &Candidate<'a>) -> Vec<&'a str> {
    let categories = entry.presentation.category_ids.iter();
    let categories = categories.filter_map(|id| catalog.categories.get(id)?.name.as_deref());
    let subcategories = entry.presentation.subcategory_ids.iter();
    let subcategories =
        subcategories.filter_map(|id| catalog.subcategories.get(id)?.name.as_deref());
    let tags = entry.presentation.data_tags.values().map(String::as_str);
    let names = [entry.name].into_iter().chain(categories);
    names.chain(subcategories).chain(tags).collect()
}

fn read_sequence(state: &LuaState, sequence: Val) -> Vec<Val> {
    let Val::Table(sequence) = sequence else {
        return Vec::new();
    };
    (1..)
        .map(|index| table_get_num(state, sequence, f64::from(index)))
        .take_while(|value| *value != Val::Nil)
        .collect()
}

fn candidate<'a>(
    catalog: &'a HousingCatalogState,
    id: HousingCatalogEntryVariantID,
    no_data: &'a HousingCatalogEntryPresentation,
) -> Candidate<'a> {
    let entry_id = base_entry(&id);
    let record = catalog.entries.get(&entry_id);
    let count = |read: fn(&HousingCatalogEntryRecord) -> Option<u32>| {
        record.and_then(read).unwrap_or_default()
    };
    let is_redeemable =
        id.variant_identifier == BASE_VARIANT && count(|record| record.remaining_redeemable) > 0;
    let has_instance = if id.entry_type == ROOM_ENTRY_TYPE {
        count(|record| record.total_num_stored) > 0
    } else {
        let variant = catalog.variants.get(&id);
        variant.is_some_and(|variant| variant.num_stored > 0)
    };
    Candidate {
        id,
        is_stored: is_redeemable || has_instance,
        is_placed: count(|record| record.total_num_placed) > 0,
        name: record.map_or("", |record| &record.name),
        presentation: catalog.presentations.get(&entry_id).unwrap_or(no_data),
    }
}
