//! Explicit empty-backed catalog entries, variants and filter-free search snapshots.
//! Entry metadata and variant stacks have distinct identifiers and records.

use std::collections::HashMap;

mod categories;
mod category_search;
mod decor_identity;
mod input;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod limits;
#[cfg(modern_retail_api)]
pub mod market_inputs;
mod preview_cart;
#[cfg(modern_retail_api)]
pub(super) mod products;
mod queries;
mod snapshot;
mod storage;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub use limits::StorageCounts;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use limits::register as register_limits;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use limits::register_admin as register_limits_admin;

#[cfg(modern_retail_api)]
pub(super) use decor_identity::DECOR_ENTRY_TYPE;
pub(super) use decor_identity::register as register_decor_identity;
pub(super) use queries::register;
pub(super) use storage::publish_storage_update;
pub(crate) use storage::set_variant_stored_count;

#[cfg(modern_retail_api)]
pub(super) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> rilua::LuaResult<crate::lua_bridge::TableBuilder> {
    let builder = market_inputs::register_admin(builder)?;
    let builder = products::register_admin(builder)?;
    builder.set_function("SetHousingCatalogCategory", set_category)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn register_base_entry_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> rilua::LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetHousingCatalogBaseEntry", set_base_entry)
}

#[cfg(modern_retail_api)]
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

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct BaseEntryInput {
    #[serde(rename = "recordID")]
    record_id: i32,
    entry_type: i32,
    #[serde(rename = "itemID")]
    item_id: Option<i32>,
    name: String,
    is_unique_trophy: bool,
    total_num_stored: u32,
    total_num_placed: u32,
    remaining_redeemable: u32,
    num_stored: i32,
    destroyable_instance_count: i32,
    icon_texture: i32,
    placement_cost: u32,
    first_acquisition_bonus: u32,
    source_text: String,
    can_customize: bool,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_base_entry(state: &mut rilua::vm::state::LuaState) -> rilua::LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let json = String::from_stack(state, 1)?;
    let input: BaseEntryInput = serde_json::from_str(&json)
        .map_err(|error| rilua::runtime_error(format!("SetHousingCatalogBaseEntry: {error}")))?;
    if input.num_stored < 0 || input.destroyable_instance_count < 0 {
        return Err(rilua::runtime_error(
            "SetHousingCatalogBaseEntry: negative variant count",
        ));
    }
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    store_base_entry(&mut sim.housing.catalog, input);
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn store_base_entry(catalog: &mut HousingCatalogState, input: BaseEntryInput) {
    let id = HousingCatalogEntryID {
        record_id: input.record_id,
        entry_type: input.entry_type,
    };
    store_base_variant(catalog, id, &input);
    catalog.entries.insert(
        id,
        HousingCatalogEntryRecord {
            item_id: input.item_id,
            name: input.name,
            is_unique_trophy: input.is_unique_trophy,
            total_num_stored: Some(input.total_num_stored),
            total_num_placed: Some(input.total_num_placed),
            remaining_redeemable: Some(input.remaining_redeemable),
        },
    );
    catalog.presentations.insert(
        id,
        HousingCatalogEntryPresentation {
            icon_texture: input.icon_texture,
            placement_cost: input.placement_cost,
            first_acquisition_bonus: input.first_acquisition_bonus,
            source_text: input.source_text,
            can_customize: input.can_customize,
        },
    );
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn store_base_variant(
    catalog: &mut HousingCatalogState,
    id: HousingCatalogEntryID,
    input: &BaseEntryInput,
) {
    catalog.variants.insert(
        HousingCatalogEntryVariantID {
            record_id: id.record_id,
            entry_type: id.entry_type,
            variant_identifier: 0,
        },
        HousingCatalogVariantRecord {
            num_stored: input.num_stored,
            destroyable_instance_count: input.destroyable_instance_count,
            dye_slots: Vec::new(),
        },
    );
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

/// HousingCatalogUIDocumentation.lua:537–566 declares these presentation fields.
#[derive(Clone, Debug)]
pub struct HousingCatalogEntryPresentation {
    pub icon_texture: i32,
    pub placement_cost: u32,
    pub first_acquisition_bonus: u32,
    pub source_text: String,
    pub can_customize: bool,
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
