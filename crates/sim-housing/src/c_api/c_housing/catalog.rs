pub use sim_base::c_api::c_housing::catalog::ALL_CATEGORY_ID;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogCategoryRecord;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogEntryID;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogEntryPresentation;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogEntryRecord;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogEntryVariantID;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogState;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogSubcategoryRecord;
pub use sim_base::c_api::c_housing::catalog::HousingCatalogVariantRecord;
pub use sim_base::c_api::c_housing::catalog::HousingDecorDyeSlot;
mod categories;
mod category_search;
pub mod decor_identity;
mod input;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod limits;
#[cfg(modern_retail_api)]
pub mod market_inputs;
mod preview_cart;
#[cfg(modern_retail_api)]
pub mod products;
pub mod queries;
mod search;
mod search_text;
mod snapshot;
pub mod storage;

#[cfg(modern_retail_api)]
pub(super) use decor_identity::DECOR_ENTRY_TYPE;
pub(super) use storage::publish_storage_update;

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
    #[serde(default)]
    is_allowed_indoors: bool,
    #[serde(default)]
    is_allowed_outdoors: bool,
    #[serde(default, rename = "categoryIDs")]
    category_ids: Vec<i32>,
    #[serde(default, rename = "subcategoryIDs")]
    subcategory_ids: Vec<i32>,
    #[serde(default, rename = "dataTagsByID")]
    data_tags: std::collections::BTreeMap<i32, String>,
    #[serde(default)]
    size: i32,
    quality: Option<i32>,
    date_added: Option<i64>,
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
            is_allowed_indoors: input.is_allowed_indoors,
            is_allowed_outdoors: input.is_allowed_outdoors,
            category_ids: input.category_ids,
            subcategory_ids: input.subcategory_ids,
            data_tags: input.data_tags,
            size: input.size,
            quality: input.quality,
            date_added: input.date_added,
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
