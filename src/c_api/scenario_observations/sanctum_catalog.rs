//! R88h151 (Retail 70688 and Forever 70707): the sanctum getters read an
//! ordered client-held tree list and look up supplied GarrTalentTree/Cost rows.
//! The native interaction that populates the list remains UNKNOWN.
use super::{
    FromStack, TableBuilder, borrow_state, borrow_state_mut, register_methods, set_table_array,
};
use crate::lua_api::methods::{create_table, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct SanctumCatalog {
    tree_ids: Vec<u32>,
    trees: BTreeMap<u32, TreeMetadata>,
    costs: BTreeMap<u32, Vec<TalentCost>>,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TreeMetadata {
    feature_type: u32,
    ui_order: i32,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TalentCost {
    currency_id: u32,
    quantity: i64,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(state, "C_CovenantSanctumUI", &[("GetFeatures", features)])
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSanctumCatalog", supply_catalog)
}

fn supply_catalog(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let catalog = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid sanctum catalog: {error}")))?;
    borrow_state_mut(state)?
        .scenario_observations
        .sanctum_catalog = catalog;
    Ok(0)
}

impl SanctumCatalog {
    fn feature_rows(&self) -> Vec<(u32, TreeMetadata)> {
        self.tree_ids
            .iter()
            .filter_map(|id| self.trees.get(id).map(|row| (*id, *row)))
            .collect()
    }
}

fn features(state: &mut LuaState) -> LuaResult<u32> {
    let rows = borrow_state(state)?
        .scenario_observations
        .sanctum_catalog
        .feature_rows();
    let array = create_table(state);
    state.push(array);
    for (index, (id, row)) in rows.into_iter().enumerate() {
        let table = create_table(state);
        set_table_array(state, array, (index + 1) as i64, table);
        table_set(state, table, "garrTalentTreeID", Val::Num(id.into()));
        table_set(
            state,
            table,
            "featureType",
            Val::Num(row.feature_type.into()),
        );
        table_set(state, table, "uiOrder", Val::Num(row.ui_order.into()));
    }
    Ok(1)
}
