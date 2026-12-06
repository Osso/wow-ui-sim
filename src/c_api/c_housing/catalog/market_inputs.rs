//! Host inputs for the catalog market and filter controls.
use super::HousingCatalogEntryID;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::collections::HashMap;

#[derive(Clone, Debug)]
pub struct MarketInputs {
    pub cart_limit: u32,
    pub refund_times: HashMap<HousingCatalogEntryID, i64>,
    pub filter_groups: Vec<FilterGroup>,
}

impl Default for MarketInputs {
    fn default() -> Self {
        Self {
            // Existing offline scenario default, not a native limit.
            cart_limit: 20,
            refund_times: HashMap::new(),
            filter_groups: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterGroup {
    #[serde(rename = "groupID")]
    pub group_id: i32,
    pub group_name: String,
    pub tags: Vec<FilterTag>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FilterTag {
    #[serde(rename = "tagID")]
    pub tag_id: i32,
    pub tag_name: String,
    pub order_index: i32,
    pub any_associated_entries: bool,
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetHousingCartSizeLimit", supply_cart_limit)?
        .set_function("SetHousingCatalogRefundTime", supply_refund_time)?
        .set_function("SetHousingCatalogFilterGroups", supply_filter_groups)
}

fn supply_cart_limit(state: &mut LuaState) -> LuaResult<u32> {
    let limit = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?
        .housing
        .catalog
        .market_inputs
        .cart_limit = limit;
    Ok(0)
}

fn supply_refund_time(state: &mut LuaState) -> LuaResult<u32> {
    let id = HousingCatalogEntryID {
        entry_type: i32::from_stack(state, 1)?,
        record_id: i32::from_stack(state, 2)?,
    };
    let timestamp = Option::<i64>::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let times = &mut sim.housing.catalog.market_inputs.refund_times;
    if let Some(timestamp) = timestamp {
        times.insert(id, timestamp);
    } else {
        times.remove(&id);
    }
    Ok(0)
}

fn supply_filter_groups(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let groups = serde_json::from_str(&input)
        .map_err(|err| rilua::runtime_error(format!("SetHousingCatalogFilterGroups: {err}")))?;
    borrow_state_mut(state)?
        .housing
        .catalog
        .market_inputs
        .filter_groups = groups;
    Ok(0)
}
