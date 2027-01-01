//! INFERRED: host category/navigation snapshots for the selected Catalog Shop.
//! Retail and Forever CatalogShopDocumentation.lua:67-78,100-112,673-685.
use super::*;
use crate::client_profile::{ACTIVE, ClientProfile};
use rilua::vm::{gc::arena::GcRef, table::Table};
pub use sim_base::c_api::c_catalog_shop_products::categories::CatalogShopCategoryInfo;

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    if ACTIVE != ClientProfile::Wrath {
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
