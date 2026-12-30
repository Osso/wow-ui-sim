//! WoD architect catalogue and supplied garrison observations.
//!
//! VERIFIED source rows: exact Retail 70783 GarrPlot/GarrPlotBuilding/GarrBuilding/
//! UiTextureKit exports in data/db2/retail-12.1.5.70783. INFERRED R88h120:
//! category IDs are plot record IDs; no player plan/ownership is supplied by the DB2 catalogue.

use std::sync::LazyLock;

use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

const WOD_GARRISON: u32 = 2;
const WOD_FOLLOWER: u32 = 1;
#[cfg(not(feature = "client-ptr"))]
const ARCHITECT_JSON: &str =
    include_str!("../../../data/db2/retail-12.1.5.70783/garrison-architect-catalog.json");
#[cfg(feature = "client-ptr")]
const ARCHITECT_JSON: &str =
    include_str!("../../../data/db2/ptr-12.1.7.70493/garrison-architect-catalog.json");

static STOCK_CATALOG: LazyLock<ArchitectCatalog> = LazyLock::new(|| {
    serde_json::from_str(ARCHITECT_JSON).expect("exact-build garrison catalogue must be valid")
});

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ArchitectSnapshot {
    level: u32,
    map_texture_kit: String,
    town_hall_x: f64,
    town_hall_y: f64,
    #[serde(flatten)]
    catalog: ArchitectCatalog,
    material_upgrade_cost: u32,
    gold_upgrade_cost: u32,
    can_upgrade: bool,
    spec_change_currency: Option<u32>,
    spec_change_cost: Option<u32>,
    #[serde(default)]
    owned_buildings: Vec<OwnedBuilding>,
    #[serde(default)]
    plots: Vec<Plot>,
}

#[derive(Clone, Debug, serde::Deserialize)]
struct ArchitectCatalog {
    sizes: Vec<BuildingSize>,
    buildings: Vec<Building>,
}

#[derive(Clone, Debug, serde::Deserialize)]
struct BuildingSize {
    id: u32,
    name: String,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Building {
    #[serde(rename = "buildingID")]
    building_id: u32,
    #[serde(rename = "sizeID")]
    size_id: u32,
    name: String,
    horde_name: Option<String>,
    icon: u32,
    description: String,
    rank: u32,
    #[serde(rename = "currencyID")]
    currency_id: u32,
    currency_qty: u32,
    gold_qty: u32,
    build_time: String,
    needs_plan: bool,
    texture_kit: Option<String>,
    horde_texture_kit: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct OwnedBuilding {
    #[serde(rename = "buildingID")]
    building_id: u32,
    ui_tab: u32,
    #[serde(rename = "plotID")]
    plot_id: u32,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Plot {
    id: u32,
    size: u32,
    #[serde(rename = "categoryID")]
    category_id: u32,
    x: f64,
    y: f64,
}

impl super::GarrisonLandingPage {
    pub(in crate::c_api) fn owned_building_ids(&self) -> impl Iterator<Item = u32> {
        let owned = self.architect.iter();
        owned
            .flat_map(|snapshot| &snapshot.owned_buildings)
            .map(|building| building.building_id)
    }
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetGarrisonArchitectSnapshot", set_snapshot)
}

fn set_snapshot(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let snapshot: ArchitectSnapshot = serde_json::from_str(&input)
        .map_err(|error| runtime_error(format!("SetGarrisonArchitectSnapshot: {error}")))?;
    if snapshot.catalog.sizes.len() != 3 || !(1..=3).contains(&snapshot.level) {
        return Err(runtime_error(
            "architect requires three building sizes and level 1..3",
        ));
    }
    borrow_state_mut(state)?.garrison_landing_page.architect = Some(snapshot);
    Ok(0)
}

// Original Retail Blizzard_GarrisonBuildingUI.lua:96–135,150–163,286–329,
// 339–381,420–449,575–601,1059–1132; native unused tuple fields remain UNKNOWN.
pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        (
            "GetGarrisonInfo",
            garrison_info as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetBuildingSizes", building_sizes),
        ("GetBuildingsForSize", buildings_for_size),
        ("GetBuildings", owned_buildings),
        ("GetPlots", plots),
        ("GetPlotsForBuilding", plots_for_building),
        ("GetBuildingInfo", building_info),
        ("GetOwnedBuildingInfoAbbrev", owned_abbrev),
        ("RequestGarrisonUpgradeable", request_upgradeable),
        ("CanUpgradeGarrison", can_upgrade),
        ("GetGarrisonUpgradeCost", upgrade_cost),
        ("GetSpecChangeCost", spec_change_cost),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

fn supplied_snapshot(state: &LuaState) -> LuaResult<Option<ArchitectSnapshot>> {
    Ok(borrow_state(state)?.garrison_landing_page.architect.clone())
}

fn catalog(state: &LuaState) -> LuaResult<ArchitectCatalog> {
    Ok(
        supplied_snapshot(state)?
            .map_or_else(|| STOCK_CATALOG.clone(), |snapshot| snapshot.catalog),
    )
}

fn player_is_horde(state: &LuaState) -> LuaResult<bool> {
    let race = borrow_state(state)?.player.race_index;
    Ok(crate::lua_api::game_data::is_horde_race(race))
}

impl Building {
    fn name(&self, horde: bool) -> &str {
        if horde {
            self.horde_name.as_deref().unwrap_or(&self.name)
        } else {
            &self.name
        }
    }

    fn kit(&self, horde: bool) -> Option<&str> {
        if horde {
            self.horde_texture_kit
                .as_deref()
                .or(self.texture_kit.as_deref())
        } else {
            self.texture_kit.as_deref()
        }
    }
}

fn push_number(state: &mut LuaState, value: u32) {
    state.push(Val::Num(f64::from(value)));
}

fn push_text(state: &mut LuaState, value: &str) {
    let value = create_string(state, value);
    state.push(value);
}

fn set_text(state: &mut LuaState, row: Val, field: &'static str, value: &str) {
    let value = create_string(state, value);
    table_set_static(state, row, field, value);
}

fn set_number(state: &mut LuaState, row: Val, field: &'static str, value: u32) {
    table_set_static(state, row, field, Val::Num(f64::from(value)));
}

fn garrison_info(state: &mut LuaState) -> LuaResult<u32> {
    if u32::from_stack(state, 1)? != WOD_GARRISON {
        return Ok(0);
    }
    let Some(snapshot) = supplied_snapshot(state)? else {
        return Ok(0);
    };
    push_number(state, snapshot.level);
    push_text(state, &snapshot.map_texture_kit);
    state.push(Val::Num(snapshot.town_hall_x));
    state.push(Val::Num(snapshot.town_hall_y));
    Ok(4)
}

fn building_sizes(state: &mut LuaState) -> LuaResult<u32> {
    let sizes = catalog(state)?.sizes;
    let result = create_table(state);
    for (index, size) in sizes.iter().enumerate() {
        let row = create_table(state);
        set_number(state, row, "id", size.id);
        set_text(state, row, "name", &size.name);
        set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

fn buildings_for_size(state: &mut LuaState) -> LuaResult<u32> {
    let kind = u32::from_stack(state, 1)?;
    let size = u32::from_stack(state, 2)?;
    let buildings = catalog(state)?.buildings;
    let horde = player_is_horde(state)?;
    let result = create_table(state);
    let matching = buildings
        .iter()
        .filter(|building| kind == WOD_GARRISON && building.size_id == size);
    for (index, building) in matching.enumerate() {
        let row = building_row(state, building, horde);
        set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

fn building_row(state: &mut LuaState, building: &Building, horde: bool) -> Val {
    let row = create_table(state);
    set_number(state, row, "buildingID", building.building_id);
    set_text(state, row, "name", building.name(horde));
    set_number(state, row, "icon", building.icon);
    table_set_static(state, row, "needsPlan", Val::Bool(building.needs_plan));
    row
}

fn owned_buildings(state: &mut LuaState) -> LuaResult<u32> {
    let kind = u32::from_stack(state, 1)?;
    let records = supplied_snapshot(state)?
        .filter(|_| kind == WOD_GARRISON)
        .map(|snapshot| snapshot.owned_buildings)
        .unwrap_or_default();
    let result = create_table(state);
    for (index, building) in records.iter().enumerate() {
        let row = create_table(state);
        set_number(state, row, "buildingID", building.building_id);
        set_number(state, row, "plotID", building.plot_id);
        set_number(state, row, "uiTab", building.ui_tab);
        set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

fn plots(state: &mut LuaState) -> LuaResult<u32> {
    let follower = u32::from_stack(state, 1)?;
    let records = supplied_snapshot(state)?
        .filter(|_| follower == WOD_FOLLOWER)
        .map(|snapshot| snapshot.plots)
        .unwrap_or_default();
    let result = create_table(state);
    for (index, plot) in records.iter().enumerate() {
        let row = create_table(state);
        set_number(state, row, "id", plot.id);
        set_number(state, row, "size", plot.size);
        table_set_static(state, row, "x", Val::Num(plot.x));
        table_set_static(state, row, "y", Val::Num(plot.y));
        set_table_array(state, result, index as i64 + 1, row);
    }
    state.push(result);
    Ok(1)
}

fn find_building(state: &LuaState, id: u32) -> LuaResult<Option<Building>> {
    Ok(catalog(state)?
        .buildings
        .into_iter()
        .find(|building| building.building_id == id))
}

fn plots_for_building(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let size = find_building(state, id)?.map(|building| building.size_id);
    let records = supplied_snapshot(state)?
        .map(|snapshot| snapshot.plots)
        .unwrap_or_default();
    let result = create_table(state);
    for (index, plot) in records
        .iter()
        .filter(|plot| Some(plot.category_id) == size)
        .enumerate()
    {
        set_table_array(
            state,
            result,
            index as i64 + 1,
            Val::Num(f64::from(plot.id)),
        );
    }
    state.push(result);
    Ok(1)
}

fn push_building_identity(state: &mut LuaState, building: &Building, horde: bool) {
    push_number(state, building.building_id);
    push_text(state, building.name(horde));
    if let Some(kit) = building.kit(horde) {
        push_text(state, kit);
    } else {
        state.push(Val::Nil);
    }
    push_number(state, building.icon);
}

fn building_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let Some(building) = find_building(state, id)? else {
        return Ok(0);
    };
    let horde = player_is_horde(state)?;
    push_building_identity(state, &building, horde);
    push_text(state, &building.description);
    push_number(state, building.rank);
    push_number(state, building.currency_id);
    push_number(state, building.currency_qty);
    push_number(state, building.gold_qty);
    push_text(state, &building.build_time);
    state.push(Val::Bool(building.needs_plan));
    // No prebuilt/specification/upgrade/follower-slot observations from this catalogue.
    for _ in 0..6 {
        state.push(Val::Nil);
    }
    Ok(17)
}

fn owned_abbrev(state: &mut LuaState) -> LuaResult<u32> {
    let plot = u32::from_stack(state, 1)?;
    let owned = supplied_snapshot(state)?.and_then(|snapshot| {
        snapshot
            .owned_buildings
            .into_iter()
            .find(|building| building.plot_id == plot)
    });
    let Some(owned) = owned else {
        return Ok(0);
    };
    let Some(building) = find_building(state, owned.building_id)? else {
        return Ok(0);
    };
    let horde = player_is_horde(state)?;
    push_building_identity(state, &building, horde);
    push_number(state, building.rank);
    for _ in 0..6 {
        state.push(Val::Nil);
    }
    Ok(11)
}

fn request_upgradeable(state: &mut LuaState) -> LuaResult<u32> {
    if u32::from_stack(state, 1)? == WOD_FOLLOWER {
        crate::lua_api::globals::state_backed_queries::dispatch_event_now(
            state,
            "GARRISON_UPGRADEABLE_RESULT",
            &[],
        )?;
    }
    Ok(0)
}

fn can_upgrade(state: &mut LuaState) -> LuaResult<u32> {
    let available = supplied_snapshot(state)?.is_some_and(|snapshot| snapshot.can_upgrade);
    state.push(Val::Bool(available));
    Ok(1)
}

fn upgrade_cost(state: &mut LuaState) -> LuaResult<u32> {
    if u32::from_stack(state, 1)? != WOD_FOLLOWER {
        return Ok(0);
    }
    let Some(snapshot) = supplied_snapshot(state)? else {
        return Ok(0);
    };
    push_number(state, snapshot.material_upgrade_cost);
    push_number(state, snapshot.gold_upgrade_cost);
    Ok(2)
}

fn spec_change_cost(state: &mut LuaState) -> LuaResult<u32> {
    let snapshot = supplied_snapshot(state)?;
    for cost in [
        snapshot.as_ref().and_then(|x| x.spec_change_currency),
        snapshot.and_then(|x| x.spec_change_cost),
    ] {
        state.push(cost.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
    }
    Ok(2)
}
