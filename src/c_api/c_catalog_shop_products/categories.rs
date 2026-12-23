//! INFERRED: host category/navigation snapshots for the selected Catalog Shop.
//! Retail and Forever CatalogShopDocumentation.lua:67-78,100-112,673-685.
use super::*;
use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::vm::{gc::arena::GcRef, table::Table};

#[derive(Clone, Debug, Default)]
pub struct CatalogShopCategoryInfo {
    pub id: i32,
    pub display_name: String,
    pub icon_texture: String,
    pub link_tag: String,
    pub is_disabled: bool,
    pub show_persistent_refund_button: bool,
    pub available: bool,
}

impl CatalogShopProducts {
    pub(crate) fn with_navigation_defaults() -> Self {
        // Migrate the existing example navigation from housing_catalog_state.lua.
        let categories = [
            (18, "All", "all", true),
            (101, "Featured", "featured", true),
            (102, "Decor", "housing", false),
        ]
        .into_iter()
        .map(|(id, name, tag, available)| CatalogShopCategoryInfo {
            id,
            display_name: name.into(),
            link_tag: tag.into(),
            icon_texture: "Interface\\Icons\\INV_Misc_QuestionMark".into(),
            available,
            ..Default::default()
        })
        .collect();
        Self {
            categories,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            observations: observations::CatalogObservations::with_shipped_balance(),
            ..Default::default()
        }
    }
}

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::WowForever | ClientProfile::Mists
    ) {
        table_set_rust_fn_static(
            state,
            namespace,
            "GetAvailableCategoryIDs",
            available_category_ids,
        )?;
        table_set_rust_fn_static(state, namespace, "GetCategoryInfo", category_info)?;
    }
    Ok(())
}

fn available_category_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids: Vec<_> = borrow_state(state)?
        .catalog_shop_products
        .categories
        .iter()
        .filter(|row| row.available)
        .map(|row| row.id)
        .collect();
    let result = create_table(state);
    state.push(result);
    for (index, id) in ids.into_iter().enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    Ok(1)
}

fn category_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_public_id(state, 1)?;
    let category = borrow_state(state)?
        .catalog_shop_products
        .categories
        .iter()
        .find(|row| row.id == id)
        .cloned();
    if let Some(row) = category {
        push_category(state, &row);
    } else {
        state.push(Val::Nil);
    }
    Ok(1)
}

pub(super) fn push_category(state: &mut LuaState, input: &CatalogShopCategoryInfo) {
    let row = create_table(state);
    state.push(row);
    table_set_static(state, row, "ID", Val::Num(f64::from(input.id)));
    for (key, text) in [
        ("displayName", &input.display_name),
        ("iconTexture", &input.icon_texture),
        ("linkTag", &input.link_tag),
    ] {
        let value = create_string(state, text);
        table_set_static(state, row, key, value);
    }
    table_set_static(state, row, "isDisabled", Val::Bool(input.is_disabled));
    table_set_static(
        state,
        row,
        "showPersistentRefundButton",
        Val::Bool(input.show_persistent_refund_button),
    );
}
