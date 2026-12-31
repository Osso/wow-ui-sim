//! Changes of a whole room, and of a door, in the customize mode of the house editor.
//!
//! Evidence: clean-room answer 578. The calls need the customize mode with a target and only
//! send a request; the reply changes the room components.

use super::editing_input::editor_mode_is;
use super::editor::MODE_CUSTOMIZE;
use super::recently_used::remember;
use super::room_customization::{RoomComponent, RoomCustomizationState};
use super::service_requests::{HousingRequest, Reply, SUCCESS, request_reply, send};
use crate::c_api::helpers::ensure_namespace;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

/// `Enum.HousingRoomComponentType.Wall`.
const WALL: i32 = 1;
/// `Enum.HousingRoomComponentDoorType`: None, Doorway and Threshold.
const DOOR_TYPES: std::ops::RangeInclusive<i32> = 0..=2;

#[derive(Clone, Debug)]
pub(super) enum ComponentChange {
    Theme(i32),
    Wallpaper(i32),
    DoorType { component_id: i32, door_type: i32 },
}

/// A change of components, with the component that a refusal names.
#[derive(Clone, Debug)]
pub(super) struct RoomRequest {
    room_guid: String,
    component_id: i32,
    change: ComponentChange,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: &[(&str, RustFn)] = &[
        ("ApplyThemeToRoom", apply_theme_to_room),
        ("ApplyWallpaperToAllWalls", apply_wallpaper_to_walls),
        ("SetRoomComponentDoorType", set_door_type),
    ];
    let namespace = ensure_namespace(state, "C_HousingCustomizeMode")?;
    for &(name, function) in functions {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// The room and component of the active target, which each of the calls needs.
fn active_target(state: &LuaState) -> LuaResult<Option<(String, i32)>> {
    let sim = borrow_state(state)?;
    let selected = sim.housing.room_customization.selected.as_ref();
    Ok(selected
        .filter(|_| editor_mode_is(&sim, MODE_CUSTOMIZE))
        .map(|component| (component.room_guid.clone(), component.component_id)))
}

fn apply_theme_to_room(state: &mut LuaState) -> LuaResult<u32> {
    let theme = i32::from_stack(state, 1)?;
    let Some((room_guid, component_id)) = active_target(state)? else {
        return Ok(0);
    };
    send(
        state,
        HousingRequest::ThemeOfRoom {
            room: room_guid.clone(),
            theme,
        },
    )?;
    remember(
        &mut borrow_state_mut(state)?
            .housing
            .room_customization
            .recent_themes,
        theme,
    );
    let request = RoomRequest {
        room_guid,
        component_id,
        change: ComponentChange::Theme(theme),
    };
    request_reply(state, Reply::RoomComponents(request))
}

fn apply_wallpaper_to_walls(state: &mut LuaState) -> LuaResult<u32> {
    let texture = i32::from_stack(state, 1)?;
    let Some((room_guid, component_id)) = active_target(state)? else {
        return Ok(0);
    };
    send(
        state,
        HousingRequest::WallpaperOfRoom {
            room: room_guid.clone(),
            texture,
        },
    )?;
    remember(
        &mut borrow_state_mut(state)?
            .housing
            .room_customization
            .recent_wallpapers,
        texture,
    );
    let request = RoomRequest {
        room_guid,
        component_id,
        change: ComponentChange::Wallpaper(texture),
    };
    request_reply(state, Reply::RoomComponents(request))
}

/// VERIFIED: the named component does not have to be the active target.
fn set_door_type(state: &mut LuaState) -> LuaResult<u32> {
    let room_guid = String::from_stack(state, 1)?;
    let component_id = i32::from_stack(state, 2)?;
    let door_type = i32::from_stack(state, 3)?;
    if active_target(state)?.is_none() {
        return Ok(0);
    }
    send(
        state,
        HousingRequest::DoorType {
            room: room_guid.clone(),
            component: component_id,
            door_type,
        },
    )?;
    let request = RoomRequest {
        room_guid,
        component_id,
        change: ComponentChange::DoorType {
            component_id,
            door_type,
        },
    };
    request_reply(state, Reply::RoomComponents(request))
}

impl ComponentChange {
    /// True when the component took a new value.
    fn apply(&self, component: &mut RoomComponent) -> bool {
        match *self {
            Self::Theme(theme) => {
                component.available_theme_sets.contains(&theme)
                    && component.current_theme_set.replace(theme) != Some(theme)
            }
            Self::Wallpaper(texture) => {
                component.component_type == WALL
                    && component.current_texture.replace(texture) != Some(texture)
            }
            Self::DoorType {
                component_id,
                door_type,
            } => {
                component.component_id == component_id
                    && DOOR_TYPES.contains(&door_type)
                    && std::mem::replace(&mut component.door_type, door_type) != door_type
            }
        }
    }
}

impl RoomCustomizationState {
    /// The component IDs that changed. The model knows the selected and the hovered component.
    fn change_room(&mut self, room_guid: &str, change: &ComponentChange) -> Vec<i32> {
        let mut changed = Vec::new();
        for component in [&mut self.selected, &mut self.hovered]
            .into_iter()
            .flatten()
        {
            if component.room_guid != room_guid || !component.can_be_customized {
                continue;
            }
            if change.apply(component) && !changed.contains(&component.component_id) {
                changed.push(component.component_id);
            }
        }
        changed
    }
}

/// INFERRED: each changed component gives its event; a refusal names the requested component.
pub(super) fn complete(state: &mut LuaState, request: RoomRequest, result: u8) -> LuaResult<()> {
    if result != SUCCESS {
        let room = create_string(state, &request.room_guid);
        let component = Val::Num(f64::from(request.component_id));
        return dispatch_event_now(
            state,
            "HOUSING_ROOM_COMPONENT_CUSTOMIZATION_CHANGE_FAILED",
            &[room, component, Val::Num(f64::from(result))],
        );
    }
    let changed = borrow_state_mut(state)?
        .housing
        .room_customization
        .change_room(&request.room_guid, &request.change);
    for component_id in changed {
        publish_change(state, &request.room_guid, component_id)?;
    }
    Ok(())
}

pub(super) fn publish_change(
    state: &mut LuaState,
    room_guid: &str,
    component_id: i32,
) -> LuaResult<()> {
    let room = create_string(state, room_guid);
    dispatch_event_now(
        state,
        "HOUSING_ROOM_COMPONENT_CUSTOMIZATION_CHANGED",
        &[room, Val::Num(f64::from(component_id))],
    )
}
