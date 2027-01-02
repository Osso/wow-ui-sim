//! Which catalog entries a searcher selects. The rules are in
//! `docs/specs/housing-catalog-variants.md`.

use super::{
    HousingCatalogEntryID, HousingCatalogEntryPresentation, HousingCatalogEntryRecord,
    HousingCatalogEntryVariantID, HousingCatalogState,
};
use crate::lua_api::methods::table_get_static;
use rilua::Val;
use rilua::vm::state::LuaState;

/// The parameters of a searcher, with the field names of `searcher.lua`.
pub(super) struct SearchParameters {
    customizable_only: bool,
    first_acquisition_bonus_only: bool,
    allowed_indoors: bool,
    allowed_outdoors: bool,
    collected: bool,
    uncollected: bool,
    stored_only: bool,
}

/// An entry with its display data; an entry without them has the documented defaults.
struct Candidate {
    id: HousingCatalogEntryVariantID,
    stored: u32,
    placed: u32,
    presentation: HousingCatalogEntryPresentation,
}

impl SearchParameters {
    pub(super) fn read(state: &mut LuaState, table: Val) -> Self {
        let mut flag = |field| table_get_static(state, table, field) == Val::Bool(true);
        Self {
            customizable_only: flag("CustomizableOnly"),
            first_acquisition_bonus_only: flag("FirstAcquisitionBonusOnly"),
            allowed_indoors: flag("AllowedIndoors"),
            allowed_outdoors: flag("AllowedOutdoors"),
            collected: flag("Collected"),
            uncollected: flag("Uncollected"),
            stored_only: flag("StoredOnly"),
        }
    }

    fn select(&self, entry: &Candidate) -> bool {
        self.select_kind(&entry.presentation)
            && self.select_location(&entry.presentation)
            && self.select_ownership(entry)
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
    catalog
        .variants
        .keys()
        .map(|id| candidate(catalog, *id))
        .filter(|entry| parameters.select(entry))
        .map(|entry| entry.id)
        .collect()
}

fn candidate(catalog: &HousingCatalogState, id: HousingCatalogEntryVariantID) -> Candidate {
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
        presentation: catalog
            .presentations
            .get(&entry_id)
            .cloned()
            .unwrap_or_default(),
    }
}
