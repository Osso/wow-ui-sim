//! Wrath rows that the server sends for a battleground or a zone event: the units and flags on the
//! world map and the score rows at the top of the screen. The host supplies them as one record.
//!
//! Consumers: `WorldMapFrame.lua:856-975`, `WorldStateFrame.lua:113-175`.

use super::wrath_globals::shown_ui_map;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val, runtime_error};

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct WrathServerLists {
    /// Members of the player's battleground team outside the raid of the player.
    team: Vec<TeamMember>,
    flags: Vec<Flag>,
    vehicles: Vec<Vehicle>,
    world_states: Vec<WorldState>,
}

/// A position in `[0, 1]` on one map. Another shown map does not list it.
trait OnMap {
    fn ui_map_id(&self) -> i32;
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct TeamMember {
    #[serde(rename = "uiMapID")]
    ui_map_id: i32,
    x: f64,
    y: f64,
    name: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Flag {
    #[serde(rename = "uiMapID")]
    ui_map_id: i32,
    x: f64,
    y: f64,
    /// A file of `Interface\\WorldStateFrame`.
    texture: String,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Vehicle {
    #[serde(rename = "uiMapID")]
    ui_map_id: i32,
    x: f64,
    y: f64,
    name: String,
    /// A key of `VEHICLE_TEXTURES`.
    vehicle_type: String,
    #[serde(default)]
    orientation: f64,
    #[serde(default)]
    is_possessed: bool,
    /// The vehicle of the player; the map shows the player arrow for it.
    #[serde(default)]
    is_player: bool,
    #[serde(default = "alive")]
    is_alive: bool,
}

fn alive() -> bool {
    true
}

impl OnMap for TeamMember {
    fn ui_map_id(&self) -> i32 {
        self.ui_map_id
    }
}

impl OnMap for Flag {
    fn ui_map_id(&self) -> i32 {
        self.ui_map_id
    }
}

impl OnMap for Vehicle {
    fn ui_map_id(&self) -> i32 {
        self.ui_map_id
    }
}

/// The fields of `GetWorldStateUIInfo` in their order.
#[derive(Debug, Clone, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
struct WorldState {
    /// 1 is an objective of a zone, which the option of the player can hide.
    ui_type: i32,
    /// 0 hidden, 1 shown, 2 with a flashing dynamic icon, 3 with the dynamic icon.
    state: i32,
    text: String,
    icon: String,
    dynamic_icon: String,
    tooltip: String,
    dynamic_tooltip: String,
    /// A key of `ExtendedUI`, as `CAPTUREPOINT`.
    extended_ui: String,
    extended_ui_states: [f64; 3],
}

impl Default for WorldState {
    fn default() -> Self {
        Self {
            ui_type: 0,
            state: 1,
            text: String::new(),
            icon: String::new(),
            dynamic_icon: String::new(),
            tooltip: String::new(),
            dynamic_tooltip: String::new(),
            extended_ui: String::new(),
            extended_ui_states: [0.0; 3],
        }
    }
}

const FUNCTIONS: &[(&str, RustFn)] = &[
    ("GetNumBattlefieldPositions", |state| {
        push_count(state, |lists| &lists.team)
    }),
    ("GetBattlefieldPosition", team_position),
    ("GetNumBattlefieldFlagPositions", |state| {
        push_count(state, |lists| &lists.flags)
    }),
    ("GetBattlefieldFlagPosition", flag_position),
    ("GetNumBattlefieldVehicles", |state| {
        push_count(state, |lists| &lists.vehicles)
    }),
    ("GetBattlefieldVehicleInfo", vehicle_info),
    ("GetNumWorldStateUI", world_state_count),
    ("GetWorldStateUIInfo", world_state_info),
];

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    FUNCTIONS
        .iter()
        .try_for_each(|&(name, function)| LuaApiMut::register_function(lua, name, function))
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetServerLists", supply)
}

/// `A_Admin.SetServerLists(json)` replaces all rows. The map reads its rows on each update; the
/// score rows need their event.
fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let lists = serde_json::from_str(&json)
        .map_err(|error| runtime_error(format!("invalid server lists: {error}")))?;
    borrow_state_mut(state)?.wrath_legacy.server_lists = lists;
    dispatch_event_now(state, "UPDATE_WORLD_STATES", &[])?;
    Ok(0)
}

fn on_shown_map<T: OnMap + Clone>(
    state: &LuaState,
    rows: fn(&WrathServerLists) -> &Vec<T>,
) -> LuaResult<Vec<T>> {
    let sim = borrow_state(state)?;
    let Some(map) = shown_ui_map(&sim) else {
        return Ok(Vec::new());
    };
    let rows = rows(&sim.wrath_legacy.server_lists).iter();
    Ok(rows.filter(|row| row.ui_map_id() == map).cloned().collect())
}

fn push_count<T: OnMap + Clone>(
    state: &mut LuaState,
    rows: fn(&WrathServerLists) -> &Vec<T>,
) -> LuaResult<u32> {
    let count = on_shown_map(state, rows)?.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn read_row<T: OnMap + Clone>(
    state: &LuaState,
    rows: fn(&WrathServerLists) -> &Vec<T>,
) -> LuaResult<Option<T>> {
    let index = i32::from_stack(state, 1)?;
    let Ok(index) = usize::try_from(index - 1) else {
        return Ok(None);
    };
    Ok(on_shown_map(state, rows)?.get(index).cloned())
}

fn team_position(state: &mut LuaState) -> LuaResult<u32> {
    let member = read_row(state, |lists| &lists.team)?;
    push_point(state, member.map(|row| (row.x, row.y, row.name)))
}

fn flag_position(state: &mut LuaState) -> LuaResult<u32> {
    let flag = read_row(state, |lists| &lists.flags)?;
    push_point(state, flag.map(|row| (row.x, row.y, row.texture)))
}

/// x, y and a text. The world map hides a unit at (0, 0) and asks for all 40 members.
fn push_point(state: &mut LuaState, row: Option<(f64, f64, String)>) -> LuaResult<u32> {
    let (x, y, text) = row.unwrap_or_default();
    state.push(Val::Num(x));
    state.push(Val::Num(y));
    let text = create_string(state, &text);
    state.push(text);
    Ok(3)
}

fn vehicle_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = read_row(state, |lists| &lists.vehicles)? else {
        return Ok(0);
    };
    let name = create_string(state, &row.name);
    let vehicle_type = create_string(state, &row.vehicle_type);
    for value in [
        Val::Num(row.x),
        Val::Num(row.y),
        name,
        Val::Bool(row.is_possessed),
        vehicle_type,
        Val::Num(row.orientation),
        Val::Bool(row.is_player),
        Val::Bool(row.is_alive),
    ] {
        state.push(value);
    }
    Ok(8)
}

fn world_state_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .wrath_legacy
        .server_lists
        .world_states
        .len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn world_state_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let row = usize::try_from(index - 1).ok().and_then(|index| {
        let sim = borrow_state(state).ok()?;
        let rows = &sim.wrath_legacy.server_lists.world_states;
        rows.get(index).cloned()
    });
    let Some(row) = row else {
        return Ok(0);
    };
    state.push(Val::Num(row.ui_type.into()));
    state.push(Val::Num(row.state.into()));
    for text in [
        row.text,
        row.icon,
        row.dynamic_icon,
        row.tooltip,
        row.dynamic_tooltip,
        row.extended_ui,
    ] {
        let text = create_string(state, &text);
        state.push(text);
    }
    for value in row.extended_ui_states {
        state.push(Val::Num(value));
    }
    Ok(11)
}
