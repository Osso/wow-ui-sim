//! Which catalog entries a searcher selects. The rules are in
//! `docs/specs/housing-catalog-variants.md`.

use super::search_text::{SearchText, fold};
use super::{
    ALL_CATEGORY_ID, HousingCatalogEntryID, HousingCatalogEntryPresentation,
    HousingCatalogEntryRecord, HousingCatalogEntryVariantID, HousingCatalogState,
};
use crate::lua_api::methods::{table_get_num, table_get_static, val_to_string};
use rilua::Val;
use rilua::vm::state::LuaState;
use std::cmp::Reverse;

/// INFERRED: `SetHousingCatalogBaseEntry` supplies the base variant with this identifier.
const BASE_VARIANT: i32 = 0;
/// `Enum.HousingCatalogSortType`; the other member is `DateAdded`.
const SORT_ALPHABETICAL: i32 = 1;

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
    text: SearchText,
    /// For each tag group with an inactive tag, the tags that are active.
    tag_groups: Vec<Vec<i32>>,
    sort_type: i32,
}

/// An entry with its display data; an entry without them has the documented defaults.
struct Candidate<'a> {
    id: HousingCatalogEntryVariantID,
    stored: u32,
    placed: u32,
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
            .map(|tags| {
                read_sequence(state, tags)
                    .into_iter()
                    .filter_map(number)
                    .collect()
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
            text: SearchText::parse(&text),
            tag_groups,
            sort_type: sort_type.unwrap_or(SORT_ALPHABETICAL),
        }
    }

    fn select(&self, catalog: &HousingCatalogState, entry: &Candidate) -> bool {
        (!self.base_variant_only || entry.id.variant_identifier == BASE_VARIANT)
            && self.select_kind(entry.presentation)
            && self.select_location(entry.presentation)
            && self.select_ownership(entry)
            && self.select_category(entry.presentation)
            && self.select_tags(entry.presentation)
            && self.text.matches(&text_fields(catalog, entry))
    }

    /// The newest date first, entries without a date last; then the name and the ID.
    fn sort_key(&self, entry: &Candidate) -> (Reverse<Option<i64>>, String, [i32; 3]) {
        let date = match self.sort_type {
            SORT_ALPHABETICAL => None,
            _ => entry.presentation.date_added,
        };
        let id = entry.id;
        let id = [id.entry_type, id.record_id, id.variant_identifier];
        (Reverse(date), fold(entry.name), id)
    }

    fn select_category(&self, entry: &HousingCatalogEntryPresentation) -> bool {
        let has = |ids: &[i32], id: Option<i32>| id.is_none_or(|id| ids.contains(&id));
        has(&entry.category_ids, self.category_id)
            && has(&entry.subcategory_ids, self.subcategory_id)
    }

    fn select_tags(&self, entry: &HousingCatalogEntryPresentation) -> bool {
        self.tag_groups
            .iter()
            .all(|tags| tags.iter().any(|tag| entry.data_tags.contains_key(tag)))
    }

    fn select_kind(&self, entry: &HousingCatalogEntryPresentation) -> bool {
        (!self.customizable_only || entry.can_customize)
            && (!self.first_acquisition_bonus_only || entry.first_acquisition_bonus > 0)
    }

    /// Both flags together do not restrict the search.
    fn select_location(&self, entry: &HousingCatalogEntryPresentation) -> bool {
        (self.allowed_indoors && self.allowed_outdoors)
            || (self.allowed_indoors && entry.is_allowed_indoors)
            || (self.allowed_outdoors && entry.is_allowed_outdoors)
    }

    fn select_ownership(&self, entry: &Candidate) -> bool {
        let is_collected = entry.stored > 0 || entry.placed > 0;
        let is_included = if is_collected {
            self.collected
        } else {
            self.uncollected
        };
        is_included && (!self.stored_only || entry.stored > 0)
    }
}

pub(super) fn find_entries(
    catalog: &HousingCatalogState,
    parameters: &SearchParameters,
) -> Vec<HousingCatalogEntryVariantID> {
    let no_data = HousingCatalogEntryPresentation::default();
    let mut entries: Vec<_> = catalog
        .variants
        .keys()
        .map(|id| candidate(catalog, *id, &no_data))
        .filter(|entry| parameters.select(catalog, entry))
        .collect();
    entries.sort_by_cached_key(|entry| parameters.sort_key(entry));
    entries.into_iter().map(|entry| entry.id).collect()
}

/// The names that the documentation of `SetSearchText` lists.
fn text_fields(catalog: &HousingCatalogState, entry: &Candidate) -> Vec<String> {
    let categories = entry.presentation.category_ids.iter();
    let categories = categories.filter_map(|id| catalog.categories.get(id)?.name.as_ref());
    let subcategories = entry.presentation.subcategory_ids.iter();
    let subcategories = subcategories.filter_map(|id| catalog.subcategories.get(id)?.name.as_ref());
    categories
        .chain(subcategories)
        .chain(entry.presentation.data_tags.values())
        .map(String::as_str)
        .chain([entry.name])
        .map(fold)
        .collect()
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
    let entry_id = HousingCatalogEntryID {
        record_id: id.record_id,
        entry_type: id.entry_type,
    };
    let record = catalog.entries.get(&entry_id);
    let count = |read: fn(&HousingCatalogEntryRecord) -> Option<u32>| {
        record.and_then(read).unwrap_or_default()
    };
    Candidate {
        id,
        // An unredeemed instance is in storage too (documentation of `remainingRedeemable`).
        stored: count(|record| record.total_num_stored)
            .saturating_add(count(|record| record.remaining_redeemable)),
        placed: count(|record| record.total_num_placed),
        name: record.map_or("", |record| &record.name),
        presentation: catalog.presentations.get(&entry_id).unwrap_or(no_data),
    }
}
