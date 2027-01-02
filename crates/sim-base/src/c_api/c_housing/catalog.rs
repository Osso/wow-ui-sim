//! Explicit empty-backed catalog entries, variants and filter-free search snapshots.
//! Entry metadata and variant stacks have distinct identifiers and records.

use std::collections::{BTreeMap, HashMap};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod limits;
#[cfg(modern_retail_api)]
pub mod market_inputs;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use limits::StorageCounts;

/// Base catalog identity; never synthesize a variant identifier for this key.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HousingCatalogEntryID {
    pub record_id: i32,
    pub entry_type: i32,
}

/// Full stack identity from HousingCatalogConstantsDocumentation.lua.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct HousingCatalogEntryVariantID {
    pub record_id: i32,
    pub entry_type: i32,
    pub variant_identifier: i32,
}

/// Only explicitly supplied base fields needed by this bounded fixture slice.
/// Other entry metadata remains unmodeled; aggregates are explicit, never variant sums.
#[derive(Clone, Debug)]
pub struct HousingCatalogEntryRecord {
    pub item_id: Option<i32>,
    pub name: String,
    pub is_unique_trophy: bool,
    /// Nonnegative explicit total across variants, excluding unredeemed instances.
    /// None marks a simulator data gap, not a native nil/default contract.
    pub total_num_stored: Option<u32>,
    /// Explicit unredeemed storage instances, not included in total_num_stored.
    /// None marks missing host data, not a native nil/default contract.
    pub remaining_redeemable: Option<u32>,
    /// Nonnegative explicit total across houses, plots and variants; not pending placement.
    /// None marks a simulator data gap, not a native nil/default contract.
    pub total_num_placed: Option<u32>,
}

/// HousingCatalogUIDocumentation.lua:537–566 declares these fields. Default holds the
/// documented empty values: false, 0 (`HousingCatalogEntrySize.None`), empty tables, nil quality.
#[derive(Clone, Debug, Default)]
pub struct HousingCatalogEntryPresentation {
    pub icon_texture: i32,
    pub placement_cost: u32,
    pub first_acquisition_bonus: u32,
    pub source_text: String,
    pub can_customize: bool,
    pub is_allowed_indoors: bool,
    pub is_allowed_outdoors: bool,
    pub category_ids: Vec<i32>,
    pub subcategory_ids: Vec<i32>,
    pub data_tags: BTreeMap<i32, String>,
    pub size: i32,
    pub quality: Option<i32>,
    /// When the entry came to the collection, for the sort by date; no field of the entry info.
    pub date_added: Option<i64>,
}

/// Stored instances are not a destroyability decision.
#[derive(Clone, Debug)]
pub struct HousingCatalogVariantRecord {
    pub num_stored: i32,
    /// Explicit storage-limit-counting destroyable instances; independent of num_stored.
    pub destroyable_instance_count: i32,
    pub dye_slots: Vec<HousingDecorDyeSlot>,
}

#[derive(Clone, Debug)]
pub struct HousingDecorDyeSlot {
    pub id: i32,
    pub dye_color_category_id: i32,
    pub order_index: i32,
    pub channel: i32,
    pub dye_color_id: Option<i32>,
    pub dye_color_name: Option<String>,
}

/// Category identity is the map key; ownership is an explicit input, not a variant sum.
#[derive(Clone, Debug)]
pub struct HousingCatalogCategoryRecord {
    pub order_index: i32,
    pub name: Option<String>,
    pub icon: Option<String>,
    pub subcategory_ids: Vec<i32>,
    pub any_stored_entries: bool,
    /// Explicit host associations; empty means no known editor-mode association.
    pub editor_mode_contexts: Vec<i32>,
}

/// Subcategory identity is the map key; parent identity does not alias a category record.
#[derive(Clone, Debug)]
pub struct HousingCatalogSubcategoryRecord {
    pub order_index: i32,
    pub parent_category_id: i32,
    pub name: Option<String>,
    pub icon: Option<String>,
    pub any_stored_entries: bool,
    /// Explicit host associations; empty means no known editor-mode association.
    pub editor_mode_contexts: Vec<i32>,
}

/// `Constants.HousingCatalogConsts.HOUSING_CATALOG_ALL_CATEGORY_ID`.
pub const ALL_CATEGORY_ID: i32 = 18;

/// Per-environment input; Default supplies no records or fallback data.
#[derive(Clone, Debug, Default)]
pub struct HousingCatalogState {
    #[cfg(modern_retail_api)]
    pub market_inputs: market_inputs::MarketInputs,
    pub categories: HashMap<i32, HousingCatalogCategoryRecord>,
    pub subcategories: HashMap<i32, HousingCatalogSubcategoryRecord>,
    pub entries: HashMap<HousingCatalogEntryID, HousingCatalogEntryRecord>,
    /// Additional display metadata for entries whose visual profile is supplied.
    pub presentations: HashMap<HousingCatalogEntryID, HousingCatalogEntryPresentation>,
    pub variants: HashMap<HousingCatalogEntryVariantID, HousingCatalogVariantRecord>,
    /// Per-GUID visibility of local cart preview objects, not purchased ownership.
    pub shown_preview_guids: std::collections::HashSet<String>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub storage_counts: StorageCounts,
}

impl HousingCatalogState {
    /// INFERRED: the gameplay catalog must have the original consumer's All
    /// category even when the player owns nothing. Raw input defaults stay empty.
    pub fn initialize_login(&mut self) {
        self.categories
            .entry(ALL_CATEGORY_ID)
            .or_insert_with(|| HousingCatalogCategoryRecord {
                order_index: 0,
                name: Some("All".into()),
                icon: Some("category-icons_all_active".into()),
                subcategory_ids: Vec::new(),
                any_stored_entries: false,
                // BasicDecor=1, ExpertDecor=2 (PlayerHousingConstantsDocumentation.lua:28–29).
                editor_mode_contexts: vec![1, 2],
            });
    }
}
