//! INFERRED house layout observations from the scenario, not a 3D placement solver.

use crate::c_api::helpers::ensure_namespace;
use crate::c_api::patch_12_0_7_inputs::{authenticate_arguments, integer_selector};
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "camelCase")]
pub struct LayoutState {
    pub(super) room: Option<String>,
    pub(super) door: Option<DoorSelection>,
    floorplan: Option<i32>,
    accessible_drag: Option<bool>,
    budget: Option<RoomBudget>,
    pub(super) connections: BTreeSet<(String, i32, i32)>,
    #[cfg(modern_retail_api)]
    pub rooms: Vec<super::layout_rooms::LayoutRoom>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(super) struct DoorSelection {
    component_id: i32,
    pub(super) room_guid: String,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct RoomBudget {
    maximum: Option<u32>,
    spent: Option<u32>,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PrecisionState {
    active: Option<i32>,
    restrictions: BTreeMap<i32, i32>,
}

// HousingExpertModeUIDocumentation.lua:259–270,293–304 (both profiles).
const NO_RESTRICTION: i32 = 0;
const LAST_RESTRICTION: i32 = 3;
const LAST_SUBMODE: i32 = 2;

fn supports_profile() -> bool {
    ACTIVE.shares_retail_12_api()
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !supports_profile() {
        return Ok(());
    }
    register_layout(state)?;
    let ns = ensure_namespace(state, "C_HousingExpertMode")?;
    for (name, function) in [
        ("GetPrecisionSubmode", precision_submode as rilua::RustFn),
        ("GetPrecisionSubmodeRestriction", precision_restriction),
        ("SetPrecisionSubmode", set_precision_submode),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

fn register_layout(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_HousingLayout")?;
    for (name, function) in [
        ("GetSelectedDoor", selected_door as rilua::RustFn),
        ("GetSelectedFloorplan", selected_floorplan),
        ("HasAnySelections", has_any_selections),
        ("HasRoomPlacementBudget", has_budget),
        ("GetRoomPlacementBudget", max_budget),
        ("GetSpentPlacementBudget", spent_budget),
        ("HasSelectedDoor", has_door),
        ("HasSelectedFloorplan", has_floorplan),
        ("HasSelectedRoom", has_room),
        ("HasValidConnection", has_valid_connection),
        ("IsDraggingRoom", is_dragging),
        ("SelectFloorplan", select_floorplan),
        ("DeselectFloorplan", deselect_floorplan),
        ("CancelActiveLayoutEditing", cancel_layout),
        ("DeselectRoomOrDoor", deselect_room_or_door),
        ("StopDraggingRoom", stop_drag),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !supports_profile() {
        return Ok(builder);
    }
    builder
        .set_function("SetHousingLayout", set_layout)?
        .set_function("SetHousingPrecision", set_precision)
}

fn set_layout(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let input: LayoutState = serde_json::from_str(&json)
        .map_err(|err| runtime_error(format!("A_Admin.SetHousingLayout: {err}")))?;
    if input.room.is_some() && input.door.is_some() {
        return Err(runtime_error(
            "Room and door selections are mutually exclusive",
        ));
    }
    borrow_state_mut(state)?.housing.layout = input;
    Ok(0)
}

fn set_precision(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let input: PrecisionState = serde_json::from_str(&json)
        .map_err(|err| runtime_error(format!("A_Admin.SetHousingPrecision: {err}")))?;
    if input.active.is_some_and(|value| !valid_submode(value))
        || input.restrictions.iter().any(|(&mode, &restriction)| {
            !valid_submode(mode) || !(NO_RESTRICTION..=LAST_RESTRICTION).contains(&restriction)
        })
    {
        return Err(runtime_error(
            "A_Admin.SetHousingPrecision: invalid enum value",
        ));
    }
    borrow_state_mut(state)?.housing.precision = input;
    Ok(0)
}

fn valid_submode(value: i32) -> bool {
    (0..=LAST_SUBMODE).contains(&value)
}

fn read_submode(state: &mut LuaState) -> LuaResult<i32> {
    let args = authenticate_arguments(state)?;
    args.first()
        .copied()
        .and_then(integer_selector)
        .filter(|&mode| valid_submode(mode))
        .ok_or_else(|| runtime_error("invalid HousingPrecisionSubmode"))
}

fn selected_door(state: &mut LuaState) -> LuaResult<u32> {
    let door = borrow_state(state)?.housing.layout.door.clone();
    let Some(door) = door else {
        return Ok(0);
    };
    let room = create_string(state, &door.room_guid);
    state.push(Val::Num(f64::from(door.component_id)));
    state.push(room);
    Ok(2)
}

fn selected_floorplan(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?.housing.layout.floorplan;
    state.push(selected.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

fn has_any_selections(state: &mut LuaState) -> LuaResult<u32> {
    let any = {
        let sim = borrow_state(state)?;
        let layout = &sim.housing.layout;
        [
            layout.room.is_some(),
            layout.door.is_some(),
            layout.floorplan.is_some(),
            layout.accessible_drag.is_some(),
        ]
        .into_iter()
        .any(|selected| selected)
    };
    state.push(Val::Bool(any));
    Ok(1)
}

fn has_budget(state: &mut LuaState) -> LuaResult<u32> {
    let has_budget = borrow_state(state)?.housing.layout.budget.is_some();
    state.push(Val::Bool(has_budget));
    Ok(1)
}

fn max_budget(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .housing
        .layout
        .budget
        .as_ref()
        .and_then(|b| b.maximum);
    state.push(value.map_or(Val::Nil, |v| Val::Num(f64::from(v))));
    Ok(1)
}

fn spent_budget(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .housing
        .layout
        .budget
        .as_ref()
        .and_then(|b| b.spent);
    state.push(value.map_or(Val::Nil, |v| Val::Num(f64::from(v))));
    Ok(1)
}

fn has_door(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.housing.layout.door.is_some();
    state.push(Val::Bool(value));
    Ok(1)
}

fn has_floorplan(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.housing.layout.floorplan.is_some();
    state.push(Val::Bool(value));
    Ok(1)
}

fn has_room(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.housing.layout.room.is_some();
    state.push(Val::Bool(value));
    Ok(1)
}

fn has_valid_connection(state: &mut LuaState) -> LuaResult<u32> {
    let args = authenticate_arguments(state)?;
    let room = args.first().copied().and_then(|value| match value {
        Val::Str(_) => val_to_string(state, value),
        _ => None,
    });
    let component = args.get(1).copied().and_then(integer_selector);
    let floorplan = args.get(2).copied().and_then(integer_selector);
    let valid = match (room, component, floorplan) {
        (Some(room), Some(component), Some(floorplan)) => borrow_state(state)?
            .housing
            .layout
            .connections
            .contains(&(room, component, floorplan)),
        _ => false,
    };
    state.push(Val::Bool(valid));
    Ok(1)
}

fn is_dragging(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.housing.layout.accessible_drag;
    state.push(Val::Bool(value.is_some()));
    state.push(Val::Bool(value.unwrap_or(false)));
    Ok(2)
}

fn select_floorplan(state: &mut LuaState) -> LuaResult<u32> {
    let args = authenticate_arguments(state)?;
    let id = args
        .first()
        .copied()
        .and_then(integer_selector)
        .ok_or_else(|| runtime_error("invalid room ID"))?;
    let previous = borrow_state_mut(state)?
        .housing
        .layout
        .floorplan
        .replace(id);
    if previous != Some(id) {
        floorplan_event(state, true, id)?;
    }
    Ok(0)
}

fn floorplan_event(state: &mut LuaState, selected: bool, id: i32) -> LuaResult<()> {
    dispatch_event_now(
        state,
        "HOUSING_LAYOUT_FLOORPLAN_SELECTION_CHANGED",
        &[Val::Bool(selected), Val::Num(f64::from(id)), Val::Nil],
    )
}

fn deselect_floorplan(state: &mut LuaState) -> LuaResult<u32> {
    let previous = borrow_state_mut(state)?.housing.layout.floorplan.take();
    if let Some(id) = previous {
        floorplan_event(state, false, id)?;
    }
    Ok(0)
}

fn cancel_layout(state: &mut LuaState) -> LuaResult<u32> {
    clear_selections(state)?;
    stop_drag(state)
}

/// End the selection of a room, a door and a floorplan.
pub(super) fn clear_selections(state: &mut LuaState) -> LuaResult<()> {
    clear_room_selection(state)?;
    deselect_floorplan(state)?;
    Ok(())
}

fn deselect_room_or_door(state: &mut LuaState) -> LuaResult<u32> {
    clear_room_selection(state)?;
    Ok(0)
}

pub(super) fn clear_room_selection(state: &mut LuaState) -> LuaResult<()> {
    let (room, door) = {
        let mut sim = borrow_state_mut(state)?;
        let layout = &mut sim.housing.layout;
        (layout.room.take(), layout.door.take())
    };
    selection_end_event(
        state,
        room.is_some(),
        "HOUSING_LAYOUT_ROOM_SELECTION_CHANGED",
    )?;
    selection_end_event(
        state,
        door.is_some(),
        "HOUSING_LAYOUT_DOOR_SELECTION_CHANGED",
    )
}

fn selection_end_event(
    state: &mut LuaState,
    previously_selected: bool,
    event: &str,
) -> LuaResult<()> {
    if previously_selected {
        dispatch_event_now(state, event, &[Val::Bool(false)])?;
    }
    Ok(())
}

fn stop_drag(state: &mut LuaState) -> LuaResult<u32> {
    let previous = borrow_state_mut(state)?
        .housing
        .layout
        .accessible_drag
        .take();
    if previous.is_some() {
        drag_end_event(state)?;
    }
    Ok(0)
}

fn drag_end_event(state: &mut LuaState) -> LuaResult<()> {
    dispatch_event_now(
        state,
        "HOUSING_LAYOUT_DRAG_TARGET_CHANGED",
        &[Val::Bool(false)],
    )
}

fn precision_submode(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.housing.precision.active;
    state.push(active.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(1)
}

#[cfg(modern_retail_api)]
impl LayoutState {
    pub(super) fn is_dragging(&self) -> bool {
        self.accessible_drag.is_some()
    }

    pub(super) fn release_budget(&mut self, cost: u32) {
        let spent = self
            .budget
            .as_mut()
            .and_then(|budget| budget.spent.as_mut());
        if let Some(spent) = spent {
            *spent = spent.saturating_sub(cost);
        }
    }

    pub(super) fn selected_room(&self) -> Option<String> {
        self.room.clone()
    }

    /// The room, the door and the floorplan of a pending stair operation.
    pub(super) fn stair_target(&self) -> Option<(String, i32, i32)> {
        let door = self.door.as_ref()?;
        Some((door.room_guid.clone(), door.component_id, self.floorplan?))
    }
}

impl PrecisionState {
    #[cfg(modern_retail_api)]
    pub(super) fn active(&self) -> Option<i32> {
        self.active
    }

    fn restriction(&self, submode: i32) -> i32 {
        self.restrictions
            .get(&submode)
            .copied()
            .unwrap_or(NO_RESTRICTION)
    }
}

fn precision_restriction(state: &mut LuaState) -> LuaResult<u32> {
    let submode = read_submode(state)?;
    let value = borrow_state(state)?.housing.precision.restriction(submode);
    state.push(Val::Num(f64::from(value)));
    Ok(1)
}

fn set_precision_submode(state: &mut LuaState) -> LuaResult<u32> {
    let submode = read_submode(state)?;
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        let precision = &mut sim.housing.precision;
        if precision.restriction(submode) != NO_RESTRICTION {
            return Ok(0);
        }
        precision.active.replace(submode) != Some(submode)
    };
    if changed {
        dispatch_event_now(
            state,
            "HOUSING_DECOR_PRECISION_SUBMODE_CHANGED",
            &[Val::Num(f64::from(submode))],
        )?;
    }
    Ok(0)
}
