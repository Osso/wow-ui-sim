//! INFERRED host-owned catalog and navigation records for trackable content.
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table_with_fields};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

const SUCCESS: f64 = 0.0;
const FAILURE: f64 = 2.0;

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct TrackingCatalog {
    pub trackables: Vec<Trackable>,
    encounters: Vec<Encounter>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Trackable {
    #[serde(rename = "trackableID")]
    id: i32,
    trackable_type: u32,
    target_type: u32,
    #[serde(rename = "targetID")]
    target_id: i32,
    title: String,
    objective_text: String,
    objective_plain_text: String,
    waypoint_text: String,
    #[serde(rename = "mapID")]
    map_id: Option<i32>,
    waypoints: Vec<Waypoint>,
}

impl Trackable {
    pub(super) fn key(&self) -> (u32, i32) {
        (self.trackable_type, self.id)
    }

    #[cfg(feature = "client-retail")]
    pub(super) fn scenario_achievement(info: &crate::lua_api::state::AchievementInfo) -> Self {
        // ContentTrackingTypesDocumentation.lua:54,69.
        Self {
            id: info.achievement_id,
            trackable_type: super::actions::ACHIEVEMENT,
            target_type: 2, // ContentTrackingTargetType.Achievement
            target_id: info.achievement_id,
            title: info.name.clone(),
            objective_text: info.description.clone(),
            objective_plain_text: info.description.clone(),
            waypoint_text: String::new(),
            map_id: None,
            waypoints: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Waypoint {
    #[serde(rename = "mapID")]
    map_id: i32,
    x: f64,
    y: f64,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct Encounter {
    #[serde(rename = "targetID")]
    target_id: i32,
    encounter_name: String,
    #[serde(rename = "journalEncounterID")]
    journal_encounter_id: Option<i32>,
    #[serde(rename = "journalInstanceID")]
    journal_instance_id: Option<i32>,
    instance_name: String,
    sub_text: Option<String>,
    #[serde(rename = "difficultyID")]
    difficulty_id: Option<i32>,
    #[serde(rename = "lfgDungeonID")]
    lfg_dungeon_id: Option<i32>,
    #[serde(rename = "groupFinderActivityID")]
    group_finder_activity_id: Option<i32>,
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Both profiles: ContentTrackingDocumentation.lua:10,46,64,80,98,116,181,198,216.
    for (name, f) in [
        (
            "GetBestMapForTrackable",
            best_map as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("GetCurrentTrackingTarget", current_target),
        ("GetEncounterTrackingInfo", encounter),
        ("GetNextWaypointForTrackable", next_waypoint),
        ("GetObjectiveText", objective),
        ("GetTitle", title),
        ("GetWaypointText", waypoint_text),
        ("IsNavigable", navigable),
        ("IsTrackable", trackable),
        ("GetCollectableSourceTypes", source_types),
    ] {
        table_set_rust_fn_static(state, ns, name, f)?;
    }
    Ok(())
}

pub(super) fn supply_catalog(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let catalog: TrackingCatalog = serde_json::from_str(&json)
        .map_err(|e| runtime_error(format!("SetContentTrackingCatalog: {e}")))?;
    borrow_state_mut(state)?.content_tracking.catalog = catalog;
    Ok(0)
}

pub(super) fn read_key(state: &mut LuaState) -> LuaResult<(u32, i32)> {
    Ok((u32::from_stack(state, 1)?, i32::from_stack(state, 2)?))
}

fn read_trackable(state: &mut LuaState) -> LuaResult<Option<Trackable>> {
    let key = read_key(state)?;
    Ok(borrow_state(state)?
        .content_tracking
        .catalog
        .trackables
        .iter()
        .find(|row| row.key() == key)
        .cloned())
}

fn source_types(state: &mut LuaState) -> LuaResult<u32> {
    // ContentTrackingTypesDocumentation.lua: appearance, mount and decor.
    let table = crate::lua_api::methods::create_table(state);
    for (index, kind) in [0, 1, 3].into_iter().enumerate() {
        crate::c_api::helpers::set_table_array(
            state,
            table,
            index as i64 + 1,
            Val::Num(f64::from(kind)),
        );
    }
    state.push(table);
    Ok(1)
}

fn trackable(state: &mut LuaState) -> LuaResult<u32> {
    let present = read_trackable(state)?.is_some();
    state.push(Val::Bool(present));
    Ok(1)
}

fn current_target(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = read_trackable(state)? else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(row.target_type)));
    state.push(Val::Num(f64::from(row.target_id)));
    Ok(2)
}

fn best_map(state: &mut LuaState) -> LuaResult<u32> {
    let ignore_waypoint = Option::<bool>::from_stack(state, 3)?.unwrap_or(false);
    let map = read_trackable(state)?.and_then(|row| {
        if ignore_waypoint {
            row.map_id
        } else {
            row.waypoints.first().map(|w| w.map_id).or(row.map_id)
        }
    });
    state.push(Val::Num(if map.is_some() { SUCCESS } else { FAILURE }));
    state.push(optional_number(map));
    Ok(2)
}

fn next_waypoint(state: &mut LuaState) -> LuaResult<u32> {
    let map = i32::from_stack(state, 3)?;
    let row = read_trackable(state)?;
    let point = row
        .as_ref()
        .and_then(|row| row.waypoints.iter().find(|w| w.map_id == map));
    state.push(Val::Num(if point.is_some() { SUCCESS } else { FAILURE }));
    let value = match (row.as_ref(), point) {
        (Some(row), Some(point)) => waypoint_record(state, row, point),
        _ => Val::Nil,
    };
    state.push(value);
    Ok(2)
}

fn waypoint_record(state: &mut LuaState, row: &Trackable, point: &Waypoint) -> Val {
    let text = string(state, &row.waypoint_text);
    create_table_with_fields(
        state,
        &[
            ("x", Val::Num(point.x)),
            ("y", Val::Num(point.y)),
            ("trackableType", Val::Num(f64::from(row.trackable_type))),
            ("trackableID", Val::Num(f64::from(row.id))),
            ("targetType", Val::Num(f64::from(row.target_type))),
            ("targetID", Val::Num(f64::from(row.target_id))),
            ("waypointText", text),
        ],
    )
}

fn navigable(state: &mut LuaState) -> LuaResult<u32> {
    let row = read_trackable(state)?;
    let navigable = row
        .as_ref()
        .is_some_and(|row| row.map_id.is_some() || !row.waypoints.is_empty());
    state.push(Val::Num(if row.is_some() { SUCCESS } else { FAILURE }));
    state.push(Val::Bool(navigable));
    Ok(2)
}

fn objective(state: &mut LuaState) -> LuaResult<u32> {
    let (kind, id) = read_key(state)?;
    let links = Option::<bool>::from_stack(state, 3)?.unwrap_or(true);
    let text = borrow_state(state)?
        .content_tracking
        .catalog
        .trackables
        .iter()
        .find(|row| row.target_type == kind && row.target_id == id)
        .map(|row| {
            if links {
                &row.objective_text
            } else {
                &row.objective_plain_text
            }
        })
        .cloned()
        .unwrap_or_default();
    push_string(state, &text)
}

fn title(state: &mut LuaState) -> LuaResult<u32> {
    let text = read_trackable(state)?
        .map(|row| row.title)
        .unwrap_or_default();
    push_string(state, &text)
}

fn waypoint_text(state: &mut LuaState) -> LuaResult<u32> {
    let text = read_trackable(state)?
        .map(|row| row.waypoint_text)
        .unwrap_or_default();
    push_string(state, &text)
}

fn encounter(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let row = borrow_state(state)?
        .content_tracking
        .catalog
        .encounters
        .iter()
        .find(|row| row.target_id == id)
        .cloned();
    let Some(row) = row else { return Ok(0) };
    let value = encounter_record(state, &row);
    state.push(value);
    Ok(1)
}

fn encounter_record(state: &mut LuaState, row: &Encounter) -> Val {
    let name = string(state, &row.encounter_name);
    let instance = string(state, &row.instance_name);
    let sub_text = row
        .sub_text
        .as_ref()
        .map_or(Val::Nil, |text| string(state, text));
    create_table_with_fields(
        state,
        &[
            ("encounterName", name),
            ("instanceName", instance),
            ("subText", sub_text),
            (
                "journalEncounterID",
                optional_number(row.journal_encounter_id),
            ),
            (
                "journalInstanceID",
                optional_number(row.journal_instance_id),
            ),
            ("difficultyID", optional_number(row.difficulty_id)),
            ("lfgDungeonID", optional_number(row.lfg_dungeon_id)),
            (
                "groupFinderActivityID",
                optional_number(row.group_finder_activity_id),
            ),
        ],
    )
}

fn optional_number(value: Option<i32>) -> Val {
    value.map_or(Val::Nil, |value| Val::Num(f64::from(value)))
}

fn string(state: &mut LuaState, text: &str) -> Val {
    Val::Str(state.gc.intern_string(text.as_bytes()))
}

fn push_string(state: &mut LuaState, text: &str) -> LuaResult<u32> {
    let value = string(state, text);
    state.push(value);
    Ok(1)
}
