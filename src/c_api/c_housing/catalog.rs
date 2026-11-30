//! Explicit empty-backed catalog entries, variants and filter-free search snapshots.
//! Entry metadata and variant stacks have distinct identifiers and records.

use std::collections::HashMap;

mod categories;
mod category_search;
mod input;
mod preview_cart;
mod queries;
mod snapshot;
mod storage;

pub(super) use queries::register;
pub(super) use storage::publish_storage_update;
pub(crate) use storage::set_variant_stored_count;

#[cfg(feature = "client-retail")]
pub(super) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> rilua::LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetHousingCatalogCategory", set_category)
}

#[cfg(feature = "client-retail")]
fn set_category(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let id = i32::from_stack(state, 1)?;
    let record = HousingCatalogCategoryRecord {
        order_index: i32::from_stack(state, 2)?,
        name: Some(String::from_stack(state, 3)?),
        icon: Option::<String>::from_stack(state, 4)?,
        any_stored_entries: bool::from_stack(state, 5)?,
        subcategory_ids: Vec::new(),
        editor_mode_contexts: vec![i32::from_stack(state, 6)?],
    };
    crate::lua_api::methods::borrow_state_mut(state)?
        .housing
        .catalog
        .categories
        .insert(id, record);
    Ok(0)
}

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

/// Per-environment input; Default supplies no records or fallback data.
#[derive(Clone, Debug, Default)]
pub struct HousingCatalogState {
    pub categories: HashMap<i32, HousingCatalogCategoryRecord>,
    pub subcategories: HashMap<i32, HousingCatalogSubcategoryRecord>,
    pub entries: HashMap<HousingCatalogEntryID, HousingCatalogEntryRecord>,
    pub variants: HashMap<HousingCatalogEntryVariantID, HousingCatalogVariantRecord>,
    /// Per-GUID visibility of local cart preview objects, not purchased ownership.
    pub shown_preview_guids: std::collections::HashSet<String>,
}

impl HousingCatalogState {
    /// INFERRED: the gameplay catalog must have the original consumer's All
    /// category even when the player owns nothing. Raw input defaults stay empty.
    pub(crate) fn initialize_login(&mut self) {
        // HousingCatalogConsts.HOUSING_CATALOG_ALL_CATEGORY_ID (18).
        self.categories
            .entry(18)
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
