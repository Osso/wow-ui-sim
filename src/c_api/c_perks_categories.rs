//! Perks vendor categories: Retail/PTR catalogue; Forever host-supplied catalogue.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{create_string, create_table, table_set_num, table_set_static};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Forever 70707 PerksProgramDocumentation.lua:18,36,403.
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_PerksProgram")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetAvailableCategoryIDs",
        available_category_ids,
    )?;
    table_set_rust_fn_static(state, namespace, "GetCategoryInfo", category_info)
}

fn available_category_ids(state: &mut LuaState) -> LuaResult<u32> {
    let result = create_table(state);
    let Val::Table(table) = result else {
        unreachable!()
    };
    for (index, id) in category_ids(state)?.into_iter().enumerate() {
        table_set_num(state, table, (index + 1) as f64, Val::Num(id as f64));
    }
    state.push(result);
    Ok(1)
}

fn category_ids(state: &LuaState) -> LuaResult<Vec<i32>> {
    #[cfg(feature = "client-wowforever")]
    return Ok(crate::lua_api::methods::borrow_state(state)?
        .perks_program
        .categories
        .iter()
        .map(|row| row.id)
        .collect());
    #[cfg(not(feature = "client-wowforever"))]
    {
        let _ = state;
        Ok(sim_data::perks_categories::CATEGORIES
            .iter()
            .map(|row| row.0)
            .collect())
    }
}

fn category_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    #[cfg(feature = "client-wowforever")]
    return supplied_category_info(state, id);
    #[cfg(not(feature = "client-wowforever"))]
    catalogue_category_info(state, id)
}

#[cfg(not(feature = "client-wowforever"))]
fn catalogue_category_info(state: &mut LuaState, id: i32) -> LuaResult<u32> {
    let Some(&(_, name, scene)) = sim_data::perks_categories::CATEGORIES
        .iter()
        .find(|row| row.0 == id)
    else {
        return Ok(0);
    };
    push_category(state, id, name, scene as f64)
}

fn push_category(state: &mut LuaState, id: i32, name: &str, scene: f64) -> LuaResult<u32> {
    let result = create_table(state);
    // Root the caller-owned table before allocating its fields.
    state.push(result);
    table_set_static(state, result, "ID", Val::Num(id as f64));
    let name = create_string(state, name);
    table_set_static(state, result, "displayName", name);
    table_set_static(state, result, "defaultUIModelSceneID", Val::Num(scene));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct SuppliedCategory {
    #[serde(rename = "ID")]
    id: i32,
    display_name: String,
    #[serde(rename = "defaultUIModelSceneID")]
    default_ui_model_scene_id: u32,
}

#[cfg(feature = "client-wowforever")]
fn supplied_category_info(state: &mut LuaState, id: i32) -> LuaResult<u32> {
    let row = crate::lua_api::methods::borrow_state(state)?
        .perks_program
        .categories
        .iter()
        .find(|row| row.id == id)
        .cloned();
    let Some(row) = row else {
        return Ok(0);
    };
    push_category(
        state,
        row.id,
        &row.display_name,
        f64::from(row.default_ui_model_scene_id),
    )
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_admin(
    builder: crate::lua_bridge::TableBuilder,
) -> LuaResult<crate::lua_bridge::TableBuilder> {
    builder.set_function("SetPerksProgramCategories", set_categories)
}

#[cfg(feature = "client-wowforever")]
fn set_categories(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let categories: Vec<SuppliedCategory> = serde_json::from_str(&input)
        .map_err(|error| rilua::runtime_error(format!("SetPerksProgramCategories: {error}")))?;
    let mut ids = std::collections::HashSet::new();
    for category in &categories {
        if category.id <= 0 || !ids.insert(category.id) {
            return Err(rilua::runtime_error(
                "SetPerksProgramCategories: IDs must be positive and distinct",
            ));
        }
    }
    crate::lua_api::methods::borrow_state_mut(state)?
        .perks_program
        .categories = categories;
    Ok(0)
}
