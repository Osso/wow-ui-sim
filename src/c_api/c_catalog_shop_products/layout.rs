//! Host-supplied bundle and section snapshots; no seeded storefront records.

use super::*;

#[derive(Clone, Debug, Default)]
pub struct CatalogShopBundleChildInfo {
    pub child_product_id: f64,
    pub display_order: f64,
    pub quantity_in_bundle: f64,
}

#[derive(Clone, Debug, Default)]
pub struct CatalogShopSectionInfo {
    pub id: f64,
    pub display_name: String,
    /// Product IDs in supplied section display order.
    pub product_ids: Vec<i32>,
    pub parent_catalog_shop_category_info_id: Option<f64>,
    pub card_type: Option<String>,
    pub scroll_grid_size: Option<f64>,
    pub should_show_recommendation_opt_out_disclaimer: bool,
}

pub(super) fn register(
    state: &mut LuaState,
    namespace: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, namespace, "GetProductIDsForBundle", bundle_children)?;
    table_set_rust_fn_static(state, namespace, "GetSectionIDsForCategory", section_ids)?;
    table_set_rust_fn_static(state, namespace, "GetCategorySectionInfo", section_info)?;
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
            | crate::client_profile::ClientProfile::Mists
    ) {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetProductIDsForCategory",
            category_products,
        )?;
        table_set_rust_fn_static(
            state,
            namespace,
            "GetProductIDsForCategorySection",
            section_products,
        )?;
    }
    Ok(())
}

fn bundle_children(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_public_id(state, 1)?;
    // INFERRED: unknown bundles have no children; no synthetic quantity of one.
    let children = borrow_state(state)?
        .catalog_shop_products
        .bundle_children
        .get(&id)
        .cloned()
        .unwrap_or_default();
    let result = create_table(state);
    state.push(result);
    for (index, child) in children.iter().enumerate() {
        let row = create_table(state);
        state.push(row);
        for (key, value) in [
            ("childProductID", child.child_product_id),
            ("displayOrder", child.display_order),
            ("quantityInBundle", child.quantity_in_bundle),
        ] {
            table_set_static(state, row, key, Val::Num(value));
        }
        set_table_array(state, result, index as i64 + 1, row);
        state.pop();
    }
    Ok(1)
}

fn section_ids(state: &mut LuaState) -> LuaResult<u32> {
    let category = read_public_id(state, 1)?;
    let mut ids: Vec<i32> = borrow_state(state)?
        .catalog_shop_products
        .sections
        .keys()
        .filter_map(|&(category_id, section_id)| (category_id == category).then_some(section_id))
        .collect();
    // INFERRED: stable numeric order until the host supplies section display order.
    ids.sort_unstable();
    let result = create_table(state);
    state.push(result);
    for (index, id) in ids.into_iter().enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    Ok(1)
}

fn section_info(state: &mut LuaState) -> LuaResult<u32> {
    let category = read_public_id(state, 1)?;
    let section = read_public_id(state, 2)?;
    // INFERRED: missing nonnullable DTO is an explicit input error, not a fake row.
    let input = borrow_state(state)?
        .catalog_shop_products
        .sections
        .get(&(category, section))
        .cloned()
        .ok_or_else(|| {
            rilua::runtime_error(&format!(
                "C_CatalogShop.GetCategorySectionInfo: missing host section {category}/{section}"
            ))
        })?;
    push_section(state, &input);
    Ok(1)
}

fn push_section(state: &mut LuaState, input: &CatalogShopSectionInfo) {
    let row = create_table(state);
    state.push(row);
    table_set_static(state, row, "ID", Val::Num(input.id));
    let name = create_string(state, &input.display_name);
    table_set_static(state, row, "displayName", name);
    for (key, value) in [
        (
            "parentCatalogShopCategoryInfoID",
            input.parent_catalog_shop_category_info_id,
        ),
        ("scrollGridSize", input.scroll_grid_size),
    ] {
        if let Some(value) = value {
            table_set_static(state, row, key, Val::Num(value));
        }
    }
    if let Some(value) = &input.card_type {
        let value = create_string(state, value);
        table_set_static(state, row, "cardType", value);
    }
    table_set_static(
        state,
        row,
        "shouldShowRecommendationOptOutDisclaimer",
        Val::Bool(input.should_show_recommendation_opt_out_disclaimer),
    );
}

// INFERRED: category/section queries project the same supplied product catalog.
// Retail CatalogShopDocumentation.lua:195,210; Forever :195,210.
fn category_products(state: &mut LuaState) -> LuaResult<u32> {
    let category = read_public_id(state, 1)?;
    let ids = {
        let sim = borrow_state(state)?;
        let catalog = &sim.catalog_shop_products;
        let mut sections: Vec<_> = catalog
            .sections
            .iter()
            .filter(|(key, _)| key.0 == category)
            .collect();
        sections.sort_by_key(|(key, _)| key.1);
        let mut seen = std::collections::HashSet::new();
        sections
            .into_iter()
            .flat_map(|(_, section)| section.product_ids.iter().copied())
            .filter(|id| catalog.products.contains_key(id) && seen.insert(*id))
            .collect::<Vec<_>>()
    };
    push_product_ids(state, ids)
}

fn section_products(state: &mut LuaState) -> LuaResult<u32> {
    let category = read_public_id(state, 1)?;
    let section = read_public_id(state, 2)?;
    let ids = {
        let sim = borrow_state(state)?;
        let catalog = &sim.catalog_shop_products;
        catalog
            .sections
            .get(&(category, section))
            .map_or_else(Vec::new, |row| {
                row.product_ids
                    .iter()
                    .copied()
                    .filter(|id| catalog.products.contains_key(id))
                    .collect()
            })
    };
    push_product_ids(state, ids)
}

fn push_product_ids(state: &mut LuaState, ids: Vec<i32>) -> LuaResult<u32> {
    let result = create_table(state);
    for (index, id) in ids.into_iter().enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    state.push(result);
    Ok(1)
}
