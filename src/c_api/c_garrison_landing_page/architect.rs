//! Explicit host-supplied WoD architect data. No native ownership is fabricated.

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ArchitectSnapshot {
    pub level: u32,
    pub map_texture_kit: String,
    pub town_hall_x: f64,
    pub town_hall_y: f64,
    pub sizes: Vec<BuildingSize>,
    pub buildings: Vec<Building>,
    pub material_upgrade_cost: u32,
    pub gold_upgrade_cost: u32,
    pub can_upgrade: bool,
}

#[derive(Clone, Debug, serde::Deserialize)]
pub(super) struct BuildingSize {
    pub id: u32,
    pub name: String,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Building {
    #[serde(rename = "buildingID")]
    pub building_id: u32,
    #[serde(rename = "sizeID")]
    pub size_id: u32,
    pub name: String,
    pub icon: u32,
    pub description: String,
    pub rank: u32,
    #[serde(rename = "currencyID")]
    pub currency_id: u32,
    pub currency_qty: u32,
    pub gold_qty: u32,
    pub build_time: String,
    pub needs_plan: bool,
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGarrisonArchitectSnapshot", set_snapshot)
}

fn set_snapshot(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let snapshot: ArchitectSnapshot = serde_json::from_str(&input)
        .map_err(|error| runtime_error(format!("SetGarrisonArchitectSnapshot: {error}")))?;
    if snapshot.sizes.len() != 3 || !(1..=3).contains(&snapshot.level) {
        return Err(runtime_error(
            "architect requires three building sizes and level 1..3",
        ));
    }
    borrow_state_mut(state)?.garrison_landing_page.architect = Some(snapshot);
    Ok(0)
}
