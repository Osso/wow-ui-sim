//! The buildings of the garrison: details, construction and the requests of the architect.
//!
//! Contract: `docs/specs/garrison-state.md` (answer 523-C). The simulated server answers a
//! request at once and sends the events that the original architect listens to.

use super::architect::{
    ArchitectSnapshot, Building, OwnedBuilding, Plot, find_building, push_building_details,
    push_building_identity, supplied_snapshot,
};
use crate::c_api::c_garrison_followers::identity::player_is_horde;
use crate::c_api::c_player_interaction_manager::{
    ARCHITECT_INTERACTION, GARRISON_TALENT_INTERACTION, clear_interaction_type,
};
use crate::c_api::garrison_catalogue;
use crate::c_api::garrison_values::{
    duration_text, nonzero, push_number, push_optional_number, push_optional_text, required_id,
};
use crate::c_api::helpers::set_table_array;
use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::globals::real::merchant_purchases::{Cost, affordable, pay_costs};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use crate::server_time::server_time_seconds;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use sim_data::garrison_buildings::Building as BuildingRow;

const GARRISON_RESOURCES: u32 = 824;
const COPPER_PER_GOLD: u64 = 10_000;
const WOD_GARRISON: u8 = 2;
const WOD_FOLLOWER: u32 = 1;
/// VERIFIED: areas 7703 and 7706 of `AreaTable`, which the native test names.
const SHIPYARD_AREAS: [&str; 2] = ["Frostwall Shipyard", "Lunarfall Shipyard"];

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        (
            "GetBuildingInfo",
            building_info as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetOwnedBuildingInfoAbbrev", owned_abbrev),
        ("GetOwnedBuildingInfo", owned_info),
        ("GetBuildingTimeRemaining", time_remaining),
        ("GetBuildingTooltip", building_tooltip),
        ("GetBuildingUpgradeInfo", upgrade_info),
        ("GetBuildingsForPlot", buildings_for_plot),
        ("GetTabForPlot", tab_for_plot),
        ("HasGarrison", has_garrison),
        ("IsOnGarrisonMap", is_on_garrison_map),
        ("IsOnShipyardMap", is_on_shipyard_map),
        ("GetBuildingLockInfo", removed_function),
        ("GetBuildingSpecInfo", removed_function),
        ("SetBuildingSpecialization", removed_function),
        ("PlaceBuilding", place_building),
        ("UpgradeBuilding", upgrade_building),
        ("CancelConstruction", cancel_construction),
        ("SetBuildingActive", activate_building),
        ("SwapBuildings", swap_buildings),
        ("UpgradeGarrison", upgrade_garrison),
        ("SetUsingPartyGarrison", set_using_party_garrison),
        ("CloseArchitect", close_architect),
        ("CloseTalentNPC", close_talent_npc),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// VERIFIED (answer 523-C): the native functions of the building locks and specializations read
/// no argument, change nothing and return nothing.
fn removed_function(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn now() -> i64 {
    server_time_seconds() as i64
}

impl OwnedBuilding {
    fn row(&self) -> Option<&'static BuildingRow> {
        garrison_catalogue::building(self.building_id)
    }

    fn build_seconds(&self) -> u32 {
        self.row().map_or(0, |row| row.build_seconds)
    }

    fn seconds_left(&self) -> i64 {
        if self.active {
            return 0;
        }
        (self.start_time + i64::from(self.build_seconds()) - now()).max(0)
    }

    fn is_under_construction(&self) -> bool {
        self.seconds_left() > 0
    }

    fn can_activate(&self) -> bool {
        !self.active && !self.is_under_construction()
    }
}

fn building_on(snapshot: &ArchitectSnapshot, plot_id: u32) -> Option<&OwnedBuilding> {
    let mut owned = snapshot.owned_buildings.iter();
    owned.find(|building| building.plot_id == plot_id)
}

fn owned_building(state: &LuaState, plot_id: u32) -> LuaResult<Option<(OwnedBuilding, Building)>> {
    let snapshot = supplied_snapshot(state)?;
    let Some(owned) = snapshot.and_then(|snapshot| building_on(&snapshot, plot_id).cloned()) else {
        return Ok(None);
    };
    let building = find_building(state, owned.building_id)?;
    Ok(building.map(|building| (owned, building)))
}

// Details.

fn building_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let Some(building) = find_building(state, id)? else {
        return Ok(0);
    };
    push_building_details(state, &building)?;
    push_upgrade_details(state, &building, true)?;
    Ok(17)
}

/// Results 12 to 17: prebuilt, specializations, levels, upgradable, last level, follower slot.
/// The specializations are empty, because the client no longer describes one.
fn push_upgrade_details(state: &mut LuaState, building: &Building, active: bool) -> LuaResult<()> {
    state.push(Val::Bool(false));
    let Some(row) = garrison_catalogue::building(building.building_id) else {
        (0..5).for_each(|_| state.push(Val::Nil));
        return Ok(());
    };
    let specializations = create_table(state);
    state.push(specializations);
    let levels = (1..).map_while(|level| garrison_catalogue::building_of_level(row, level));
    push_ids(state, levels.map(|(id, _)| id));
    let next = garrison_catalogue::building_of_level(row, row.level + 1);
    let can_upgrade = active && can_place(state, next.map(|(id, _)| id))?;
    state.push(Val::Bool(can_upgrade));
    state.push(Val::Bool(next.is_none()));
    state.push(Val::Bool(row.max_followers > 0));
    Ok(())
}

/// INFERRED: a building can be built when the player has its plan.
fn can_place(state: &LuaState, building_id: Option<u32>) -> LuaResult<bool> {
    let Some(id) = building_id else {
        return Ok(false);
    };
    Ok(find_building(state, id)?.is_some_and(|building| !building.needs_plan))
}

fn push_ids(state: &mut LuaState, ids: impl Iterator<Item = u32>) {
    let result = create_table(state);
    for (index, id) in ids.enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    state.push(result);
}

fn owned_abbrev(state: &mut LuaState) -> LuaResult<u32> {
    let plot_id = u32::from_stack(state, 1)?;
    let Some((owned, building)) = owned_building(state, plot_id)? else {
        return Ok(0);
    };
    let horde = player_is_horde(state)?;
    push_building_identity(state, &building, horde);
    push_number(state, building.rank);
    state.push(Val::Bool(owned.is_under_construction()));
    push_number(state, owned.start_time as f64);
    push_number(state, owned.build_seconds());
    state.push(Val::Bool(owned.can_activate()));
    let next = owned
        .row()
        .and_then(|row| garrison_catalogue::building_of_level(row, row.level + 1));
    let can_upgrade = owned.active && can_place(state, next.map(|(id, _)| id))?;
    state.push(Val::Bool(can_upgrade));
    state.push(Val::Bool(false));
    Ok(11)
}

fn owned_info(state: &mut LuaState) -> LuaResult<u32> {
    let plot_id = required_id(
        state,
        "Usage: C_Garrison.GetOwnedBuildingInfo(plotInstanceID)",
    )?;
    let Some((owned, building)) = owned_building(state, plot_id)? else {
        return Ok(0);
    };
    push_building_details(state, &building)?;
    push_upgrade_details(state, &building, owned.active)?;
    let known_specializations = create_table(state);
    state.push(known_specializations);
    push_number(state, 0);
    state.push(Val::Nil);
    state.push(Val::Bool(owned.is_under_construction()));
    push_number(state, owned.start_time as f64);
    push_number(state, owned.build_seconds());
    push_optional_text(state, Some(&duration_text(owned.seconds_left())));
    state.push(Val::Bool(owned.can_activate()));
    Ok(25)
}

fn time_remaining(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetBuildingTimeRemaining(plotInstanceID)";
    let plot_id = required_id(state, usage)?;
    let Some((owned, _)) = owned_building(state, plot_id)? else {
        return Ok(0);
    };
    let left = owned.seconds_left();
    push_number(state, left as f64);
    push_optional_text(state, Some(&duration_text(left)));
    Ok(2)
}

fn building_tooltip(state: &mut LuaState) -> LuaResult<u32> {
    let id = required_id(state, "Usage: C_Garrison.GetBuildingTooltip(buildingID)")?;
    let (Some(row), Some(building)) = (garrison_catalogue::building(id), find_building(state, id)?)
    else {
        return Ok(0);
    };
    push_optional_text(state, Some(&row.tooltip));
    push_number(state, building.currency_qty);
    push_number(state, building.gold_qty);
    push_number(state, building.currency_id);
    push_optional_text(state, Some(&building.build_time));
    state.push(Val::Bool(building.needs_plan));
    Ok(6)
}

fn upgrade_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = required_id(
        state,
        "Usage: C_Garrison.GetBuildingUpgradeInfo(buildingID)",
    )?;
    let next = garrison_catalogue::building(id)
        .and_then(|row| garrison_catalogue::building_of_level(row, row.level + 1));
    let Some((next_id, row)) = next else {
        return Ok(0);
    };
    let horde = player_is_horde(state)?;
    let kit = if horde {
        &row.horde_texture_kit
    } else {
        &row.alliance_texture_kit
    };
    push_number(state, next_id);
    push_optional_text(state, Some(row.name(horde)));
    push_optional_text(state, Some(kit.as_str()).filter(|kit| !kit.is_empty()));
    push_optional_number(state, nonzero(row.icon));
    push_number(state, row.level);
    push_number(state, row.currency_id);
    push_number(state, row.currency_cost);
    push_number(state, row.gold_cost);
    push_optional_text(state, Some(&duration_text(i64::from(row.build_seconds))));
    push_optional_text(state, Some(&row.tooltip));
    Ok(10)
}

fn buildings_for_plot(state: &mut LuaState) -> LuaResult<u32> {
    let plot_id = required_id(
        state,
        "Usage: C_Garrison.GetBuildingsForPlot(plotInstanceID)",
    )?;
    let Some(ids) = garrison_catalogue::buildings_for_plot(plot_id) else {
        return Ok(0);
    };
    push_ids(state, ids);
    Ok(1)
}

fn tab_for_plot(state: &mut LuaState) -> LuaResult<u32> {
    let plot_id = required_id(state, "Usage: C_Garrison.GetTabForPlot(plotInstanceID)")?;
    let Some(tab) = category_of_plot(plot_id) else {
        return Ok(0);
    };
    push_number(state, tab);
    Ok(1)
}

fn category_of_plot(plot_id: u32) -> Option<u32> {
    let plot = garrison_catalogue::buildings()?
        .plot_instances
        .get(&plot_id)?;
    Some(plot.plot_id)
}

// Where the player is.

/// The native error text names `HasGarrisonOfType`; the lookup uses the low byte of the number.
fn has_garrison(state: &mut LuaState) -> LuaResult<u32> {
    let kind = required_id(state, "Usage: C_Garrison.HasGarrisonOfType(garrisonType)")? as u8;
    let owned = borrow_state(state)?.garrison_landing_page.owns(kind);
    state.push(Val::Bool(owned));
    Ok(1)
}

impl super::GarrisonLandingPage {
    /// INFERRED: the player owns the garrisons of the host inputs. Type 0 is none.
    fn owns(&self, kind: u8) -> bool {
        let is_shown = self.garrison_type == Some(u32::from(kind))
            || self.minimap_button_records.contains_key(&kind);
        kind != 0 && (is_shown || (kind == WOD_GARRISON && self.architect.is_some()))
    }
}

fn is_on_garrison_map(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = borrow_state(state)?.world.instance_id as u32;
    let on_map = garrison_catalogue::buildings()
        .is_some_and(|rows| rows.garrison_maps.contains_key(&map_id));
    state.push(Val::Bool(on_map));
    Ok(1)
}

fn is_on_shipyard_map(state: &mut LuaState) -> LuaResult<u32> {
    let in_shipyard = {
        let sim = borrow_state(state)?;
        SHIPYARD_AREAS.contains(&sim.world.sub_zone_name.as_str())
    };
    state.push(Val::Bool(in_shipyard));
    Ok(1)
}

// Requests of the architect.

struct Price {
    currency_id: u32,
    currency: u32,
    gold: u32,
}

impl Price {
    fn of(row: &BuildingRow) -> Self {
        Self {
            currency_id: row.currency_id,
            currency: row.currency_cost,
            gold: row.gold_cost,
        }
    }

    fn copper(&self) -> u64 {
        u64::from(self.gold) * COPPER_PER_GOLD
    }

    fn costs(&self) -> [Cost; 1] {
        [Cost::Currency(self.currency_id, self.currency)]
    }

    fn is_affordable(&self, sim: &SimState) -> bool {
        affordable(sim, self.copper(), &self.costs(), 1)
    }

    fn pay(&self, sim: &mut SimState) {
        pay_costs(sim, &self.costs(), 1);
        sim.player.money -= self.copper() as i64;
    }

    fn refund(&self, sim: &mut SimState) {
        if let Some(record) = sim.currency_info.get_mut(&(self.currency_id as i32)) {
            record.quantity += self.currency as i32;
        }
        sim.player.money += self.copper() as i64;
    }
}

fn publish_payment(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(state, "CURRENCY_DISPLAY_UPDATE", &[])?;
    dispatch_event_now(state, "PLAYER_MONEY", &[])
}

fn number(value: u32) -> Val {
    Val::Num(f64::from(value))
}

fn publish_placed(state: &mut LuaState, plot_id: u32, is_new: bool) -> LuaResult<()> {
    let args = [number(plot_id), Val::Bool(is_new)];
    dispatch_event_now(state, "GARRISON_BUILDING_PLACED", &args)
}

fn publish_removed(state: &mut LuaState, plot_id: u32, building_id: u32) -> LuaResult<()> {
    let args = [number(plot_id), number(building_id)];
    dispatch_event_now(state, "GARRISON_BUILDING_REMOVED", &args)
}

/// Changes the garrison of the player, if there is one.
fn with_garrison<T>(
    state: &LuaState,
    change: impl FnOnce(&mut ArchitectSnapshot) -> Option<T>,
) -> LuaResult<Option<T>> {
    let mut sim = borrow_state_mut(state)?;
    Ok(sim
        .garrison_landing_page
        .architect
        .as_mut()
        .and_then(change))
}

fn place_building(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.PlaceBuilding(plotInstanceID, buildingID)";
    let plot_id = required_id(state, usage)?;
    let building_id = read_usage_number(state, 2, NumberKind::Int32, usage)? as u32;
    build(state, plot_id, building_id)
}

fn upgrade_building(state: &mut LuaState) -> LuaResult<u32> {
    let plot_id = required_id(state, "Usage: C_Garrison.UpgradeBuilding(plotInstanceID)")?;
    let owned = owned_building(state, plot_id)?.filter(|(owned, _)| owned.active);
    let next = owned
        .and_then(|(owned, _)| owned.row())
        .and_then(|row| garrison_catalogue::building_of_level(row, row.level + 1));
    match next {
        Some((next_id, _)) => build(state, plot_id, next_id),
        None => Ok(0),
    }
}

/// INFERRED server rules: the building fits on the plot, the player has the plan and can pay, the
/// same kind stands on no other plot, and a higher level replaces the level below it.
fn build(state: &mut LuaState, plot_id: u32, building_id: u32) -> LuaResult<u32> {
    let Some(row) = garrison_catalogue::building(building_id) else {
        return Ok(0);
    };
    let fits = garrison_catalogue::buildings_for_plot(plot_id)
        .is_some_and(|mut ids| ids.any(|id| id == building_id));
    let Some(snapshot) = supplied_snapshot(state)?.filter(|_| fits) else {
        return Ok(0);
    };
    let price = Price::of(row);
    if !can_place(state, Some(building_id))?
        || !is_next_step(&snapshot, plot_id, row)
        || !price.is_affordable(&*borrow_state(state)?)
    {
        return Ok(0);
    }
    price.pay(&mut *borrow_state_mut(state)?);
    let replaced = building_on(&snapshot, plot_id).filter(|_| row.level == 1);
    let replaced = replaced.map(|old| old.building_id);
    with_garrison(state, |garrison| {
        garrison
            .owned_buildings
            .retain(|old| old.plot_id != plot_id);
        garrison.owned_buildings.push(OwnedBuilding {
            building_id,
            ui_tab: category_of_plot(plot_id)?,
            plot_id,
            start_time: now(),
            active: false,
        });
        Some(())
    })?;
    publish_payment(state)?;
    if let Some(old) = replaced {
        publish_removed(state, plot_id, old)?;
    }
    publish_placed(state, plot_id, true)?;
    Ok(0)
}

fn is_next_step(snapshot: &ArchitectSnapshot, plot_id: u32, row: &BuildingRow) -> bool {
    let mut owned = snapshot.owned_buildings.iter();
    let same = owned.find_map(|building| {
        let found = building.row()?;
        (found.building_type == row.building_type).then_some((building.plot_id, found.level))
    });
    match same {
        Some((plot, level)) => plot == plot_id && level + 1 == row.level,
        None => row.level == 1,
    }
}

/// The cost comes back (`GARRISON_CANCEL_BUILD_BUILDING`, `GARRISON_CANCEL_UPGRADE_BUILDING`).
fn cancel_construction(state: &mut LuaState) -> LuaResult<u32> {
    let plot_id = required_id(
        state,
        "Usage: C_Garrison.CancelConstruction(plotInstanceID)",
    )?;
    let owned = owned_building(state, plot_id)?;
    let owned = owned
        .map(|(owned, _)| owned)
        .filter(OwnedBuilding::is_under_construction);
    let Some((owned, row)) = owned.and_then(|owned| owned.row().map(|row| (owned, row))) else {
        return Ok(0);
    };
    let previous = garrison_catalogue::building_of_level(row, row.level - 1).map(|(id, _)| id);
    Price::of(row).refund(&mut *borrow_state_mut(state)?);
    with_garrison(state, |garrison| {
        garrison
            .owned_buildings
            .retain(|old| old.plot_id != plot_id);
        garrison.owned_buildings.push(OwnedBuilding {
            building_id: previous?,
            active: true,
            ..owned.clone()
        });
        Some(())
    })?;
    publish_payment(state)?;
    match previous {
        Some(_) => publish_placed(state, plot_id, false)?,
        None => publish_removed(state, plot_id, owned.building_id)?,
    }
    Ok(0)
}

fn activate_building(state: &mut LuaState) -> LuaResult<u32> {
    let plot_id = required_id(state, "Usage: C_Garrison.SetBuildingActive(plotInstanceID)")?;
    let activated = with_garrison(state, |garrison| {
        let mut owned = garrison.owned_buildings.iter_mut();
        let building = owned.find(|old| old.plot_id == plot_id && old.can_activate())?;
        building.active = true;
        Some(building.building_id)
    })?;
    if let Some(building_id) = activated {
        let args = [number(plot_id), number(building_id)];
        dispatch_event_now(state, "GARRISON_BUILDING_ACTIVATED", &args)?;
    }
    Ok(0)
}

/// INFERRED: both plots have the same category; one of them can be empty.
fn swap_buildings(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.SwapBuildings(plotInstanceID1, plotInstanceID2)";
    let first = required_id(state, usage)?;
    let second = read_usage_number(state, 2, NumberKind::Int32, usage)? as u32;
    let category = category_of_plot(first);
    if first == second || category.is_none() || category != category_of_plot(second) {
        return Ok(0);
    }
    let Some(before) = supplied_snapshot(state)? else {
        return Ok(0);
    };
    with_garrison(state, |garrison| {
        for building in &mut garrison.owned_buildings {
            building.plot_id = match building.plot_id {
                plot if plot == first => second,
                plot if plot == second => first,
                plot => plot,
            };
        }
        Some(())
    })?;
    for (from, to) in [(first, second), (second, first)] {
        let moved_in = building_on(&before, to).is_some();
        match building_on(&before, from) {
            Some(gone) if !moved_in => publish_removed(state, from, gone.building_id)?,
            _ if moved_in => publish_placed(state, from, false)?,
            _ => {}
        }
    }
    Ok(0)
}

fn upgrade_garrison(state: &mut LuaState) -> LuaResult<u32> {
    let follower_type = required_id(state, "Usage: C_Garrison.UpgradeGarrison(followerType)")?;
    let snapshot = supplied_snapshot(state)?;
    let Some(snapshot) = snapshot.filter(|x| follower_type == WOD_FOLLOWER && x.can_upgrade) else {
        return Ok(0);
    };
    let price = Price {
        currency_id: GARRISON_RESOURCES,
        currency: snapshot.material_upgrade_cost,
        gold: snapshot.gold_upgrade_cost,
    };
    if !price.is_affordable(&*borrow_state(state)?) {
        return Ok(0);
    }
    price.pay(&mut *borrow_state_mut(state)?);
    with_garrison(state, |garrison| garrison.reach_next_level())?;
    publish_payment(state)?;
    dispatch_event_now(state, "GARRISON_UPDATE", &[])?;
    Ok(0)
}

impl ArchitectSnapshot {
    /// The map, plots and costs of the next level of the same site. Without a known site only the
    /// level changes.
    fn reach_next_level(&mut self) -> Option<()> {
        self.level += 1;
        self.can_upgrade = false;
        let rows = garrison_catalogue::buildings()?;
        let mut levels = rows.site_levels.values();
        let site = levels
            .find(|row| row.texture_kit == self.map_texture_kit)?
            .site_id;
        let at_level = |level| {
            let mut levels = rows.site_levels.iter();
            levels.find(|(_, row)| (row.site_id, row.garrison_level) == (site, level))
        };
        let (site_level_id, next) = at_level(self.level)?;
        self.map_texture_kit = next.texture_kit.clone();
        (self.town_hall_x, self.town_hall_y) = (next.town_hall_x, next.town_hall_y);
        // A row holds the price of the step from its level to the next one.
        self.material_upgrade_cost = next.upgrade_cost;
        self.gold_upgrade_cost = next.upgrade_gold_cost;
        let plots = rows.site_plots.values();
        self.plots = plots
            .filter(|plot| plot.site_level_id == *site_level_id)
            .filter_map(|plot| {
                Some(Plot {
                    id: plot.plot_instance_id,
                    size: plot.marker_size,
                    category_id: category_of_plot(plot.plot_instance_id)?,
                    x: plot.marker_x,
                    y: plot.marker_y,
                })
            })
            .collect();
        Some(())
    }
}

/// INFERRED: the server accepts the leader's garrison while the visit is available.
fn set_using_party_garrison(state: &mut LuaState) -> LuaResult<u32> {
    let wanted = bool::from_stack(state, 1)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let lists = &mut sim.garrison_mission_lists;
        let changed = lists.using_party_garrison != wanted && (lists.visit_available || !wanted);
        lists.using_party_garrison ^= changed;
        changed
    };
    if changed {
        dispatch_event_now(state, "GARRISON_USE_PARTY_GARRISON_CHANGED", &[])?;
    }
    Ok(0)
}

fn close_architect(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, ARCHITECT_INTERACTION)?;
    Ok(0)
}

fn close_talent_npc(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, GARRISON_TALENT_INTERACTION)?;
    Ok(0)
}
