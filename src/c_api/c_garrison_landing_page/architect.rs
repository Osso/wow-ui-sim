//! WoD architect catalogue and supplied garrison observations.
//!
//! The rows come from `sim_data::garrison_buildings`. INFERRED R88h120: category IDs are plot
//! record IDs; the rows name no plans or buildings of the player.

use crate::c_api::c_garrison_followers::identity::player_is_horde;
use crate::c_api::garrison_catalogue;
use crate::c_api::garrison_values::{
    duration_text, nonzero, push_number, push_optional_number, push_optional_text,
};
use crate::c_api::helpers::set_table_array;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};
use sim_data::garrison_buildings::Building as BuildingRow;

const WOD_GARRISON: u32 = 2;
const WOD_FOLLOWER: u32 = 1;
/// `GarrPlot` rows of the small, medium and large plots: the tabs of the architect.
const TAB_PLOTS: std::ops::RangeInclusive<u32> = 12..=14;

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct ArchitectSnapshot {
    pub(super) level: u32,
    pub(super) map_texture_kit: String,
    pub(super) town_hall_x: f64,
    pub(super) town_hall_y: f64,
    #[serde(flatten)]
    pub(super) catalog: ArchitectCatalog,
    pub(super) material_upgrade_cost: u32,
    pub(super) gold_upgrade_cost: u32,
    pub(super) can_upgrade: bool,
    pub(super) spec_change_currency: Option<u32>,
    pub(super) spec_change_cost: Option<u32>,
    #[serde(default)]
    pub(super) owned_buildings: Vec<OwnedBuilding>,
    #[serde(default)]
    pub(super) plots: Vec<Plot>,
    /// Buildings whose plans the player has.
    #[serde(default)]
    pub(super) known_plans: Vec<u32>,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
pub(super) struct ArchitectCatalog {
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
pub(super) struct Building {
    #[serde(rename = "buildingID")]
    pub(super) building_id: u32,
    #[serde(rename = "sizeID")]
    pub(super) size_id: u32,
    pub(super) name: String,
    pub(super) horde_name: Option<String>,
    pub(super) icon: u32,
    pub(super) description: String,
    pub(super) rank: u32,
    #[serde(rename = "currencyID")]
    pub(super) currency_id: u32,
    pub(super) currency_qty: u32,
    pub(super) gold_qty: u32,
    pub(super) build_time: String,
    pub(super) needs_plan: bool,
    pub(super) texture_kit: Option<String>,
    pub(super) horde_texture_kit: Option<String>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct OwnedBuilding {
    #[serde(rename = "buildingID")]
    pub(super) building_id: u32,
    pub(super) ui_tab: u32,
    #[serde(rename = "plotID")]
    pub(super) plot_id: u32,
    /// Server time at which the construction began.
    #[serde(default)]
    pub(super) start_time: i64,
    /// The player has activated the finished building.
    #[serde(default = "already_active")]
    pub(super) active: bool,
}

fn already_active() -> bool {
    true
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Plot {
    pub(super) id: u32,
    pub(super) size: u32,
    #[serde(rename = "categoryID")]
    pub(super) category_id: u32,
    pub(super) x: f64,
    pub(super) y: f64,
}

impl super::GarrisonLandingPage {
    pub(in crate::c_api) fn owned_building_ids(&self) -> impl Iterator<Item = u32> {
        let owned = self.architect.iter();
        owned
            .flat_map(|snapshot| &snapshot.owned_buildings)
            .map(|building| building.building_id)
    }

    pub(in crate::c_api) fn building_on_plot(&self, plot: u32) -> Option<u32> {
        let snapshot = self.architect.as_ref()?;
        let mut owned = snapshot.owned_buildings.iter();
        let building = owned.find(|building| building.plot_id == plot)?;
        Some(building.building_id)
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
        ("RequestGarrisonUpgradeable", request_upgradeable),
        ("CanUpgradeGarrison", can_upgrade),
        ("GetGarrisonUpgradeCost", upgrade_cost),
        ("GetSpecChangeCost", spec_change_cost),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

pub(super) fn supplied_snapshot(state: &LuaState) -> LuaResult<Option<ArchitectSnapshot>> {
    Ok(borrow_state(state)?.garrison_landing_page.architect.clone())
}

fn catalog(state: &LuaState) -> LuaResult<ArchitectCatalog> {
    Ok(supplied_snapshot(state)?.map_or_else(stock_catalog, |snapshot| snapshot.catalog))
}

/// What the architect offers without a supplied catalogue: every building of level 1.
fn stock_catalog() -> ArchitectCatalog {
    let Some(rows) = garrison_catalogue::buildings() else {
        return ArchitectCatalog::default();
    };
    let sizes = rows.plots.range(TAB_PLOTS).map(|(id, plot)| BuildingSize {
        id: *id,
        name: plot.name.clone(),
    });
    let buildings = rows.buildings.iter().filter(|(_, row)| row.level == 1);
    let buildings = buildings
        .filter_map(|(id, row)| Building::of_row(*id, row, &[]))
        .filter(|building| TAB_PLOTS.contains(&building.size_id));
    ArchitectCatalog {
        sizes: sizes.collect(),
        buildings: buildings.collect(),
    }
}

impl Building {
    /// INFERRED: a building needs its plan as long as the player does not know it.
    fn of_row(id: u32, row: &BuildingRow, known_plans: &[u32]) -> Option<Self> {
        let mut plots = garrison_catalogue::buildings()?.plot_buildings.iter();
        let size_id = plots.find(|link| link.building_id == id)?.plot_id;
        let kit = |name: &String| (!name.is_empty()).then(|| name.clone());
        Some(Self {
            building_id: id,
            size_id,
            name: row.alliance_name.clone(),
            horde_name: Some(row.horde_name.clone()),
            icon: row.icon,
            description: row.description.clone(),
            rank: row.level,
            currency_id: row.currency_id,
            currency_qty: row.currency_cost,
            gold_qty: row.gold_cost,
            build_time: duration_text(i64::from(row.build_seconds)),
            needs_plan: !known_plans.contains(&id),
            texture_kit: kit(&row.alliance_texture_kit),
            horde_texture_kit: kit(&row.horde_texture_kit),
        })
    }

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
    push_optional_text(state, Some(&snapshot.map_texture_kit));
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
    let horde = player_is_horde(state)?;
    let result = create_table(state);
    for (index, building) in records.iter().enumerate() {
        let row = create_table(state);
        set_number(state, row, "buildingID", building.building_id);
        set_number(state, row, "plotID", building.plot_id);
        set_number(state, row, "uiTab", building.ui_tab);
        let kit = find_building(state, building.building_id)?;
        if let Some(kit) = kit.as_ref().and_then(|found| found.kit(horde)) {
            set_text(state, row, "textureKit", kit);
        }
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

pub(super) fn find_building(state: &LuaState, id: u32) -> LuaResult<Option<Building>> {
    let snapshot = supplied_snapshot(state)?;
    let supplied = snapshot.as_ref().and_then(|snapshot| {
        let mut buildings = snapshot.catalog.buildings.iter();
        buildings.find(|building| building.building_id == id)
    });
    if let Some(building) = supplied {
        return Ok(Some(building.clone()));
    }
    let plans = snapshot.as_ref().map_or(&[][..], |x| &x.known_plans);
    Ok(garrison_catalogue::building(id).and_then(|row| Building::of_row(id, row, plans)))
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

pub(super) fn push_building_identity(state: &mut LuaState, building: &Building, horde: bool) {
    push_number(state, building.building_id);
    push_optional_text(state, Some(building.name(horde)));
    push_optional_text(state, building.kit(horde));
    push_optional_number(state, nonzero(building.icon));
}

/// Results 1 to 11 of the building details.
pub(super) fn push_building_details(state: &mut LuaState, building: &Building) -> LuaResult<()> {
    let horde = player_is_horde(state)?;
    push_building_identity(state, building, horde);
    push_optional_text(state, Some(&building.description));
    push_number(state, building.rank);
    push_number(state, building.currency_id);
    push_number(state, building.currency_qty);
    push_number(state, building.gold_qty);
    push_optional_text(state, Some(&building.build_time));
    state.push(Val::Bool(building.needs_plan));
    Ok(())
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
