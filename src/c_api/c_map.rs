//! `C_Map` probe surface backed by `SimState.maps`, Retail UiMap data,
//! and `SimState.player_map_position`.
//!
//! Migrates 7 entries off `NAMESPACE_NIL_STUBS`:
//!
//! - `C_Map.GetMapArtID(uiMapID)` — returns the art ID from generated
//!   map-art data for known maps, or nothing for an unknown map.
//! - `C_Map.GetMapInfo(uiMapID)` — returns a `UiMapDetails`-shaped
//!   table for listed maps and all Retail UiMap records. Unknown
//!   IDs return nothing on Retail, Forever, Era and Anniversary (INFERRED);
//!   other profiles retain generic details for other positive IDs.
//! - `C_Map.GetMapInfoAtPosition(uiMapID, normalizedX, normalizedY[, ignoreZoneMapPositionData])`
//!   — the map at a normalized point of a map, or nothing. The fourth argument skips the
//!   zone position data that Era, Anniversary and Forever have.
//! - `C_Map.GetMapRectOnMap(uiMapID, topMapID)` — the rect of `uiMapID` in
//!   the coordinates of its ancestor `topMapID`; four zeros without a chain of
//!   rects between them, nothing for an unknown map. `c_map/map_rects.rs` has the
//!   rules of both. Wrath reads supplied rects (`c_map/seeded_rects.rs`); all other
//!   profiles take them from UiMapAssignment rows (`c_map/assignments.rs`).
//! - `C_Map.GetMapChildrenInfo(uiMapID, mapType?, allDescendants?)`
//!   — returns children in the map list and, on Retail, children from UiMap parent
//!   links as `UiMapDetails` tables. `mapType` filters by the UIMapType
//!   enum; `allDescendants` recursively walks the subtree. Unknown maps
//!   return nothing; known maps with no matching children return an empty array.
//! - `C_Map.GetMapGroupID` and `GetMapGroupMembersInfo` read explicitly supplied map-group membership (INFERRED, R88cy pending).
//! - `C_Map.GetPlayerMapPosition(uiMapID, unitToken)` — returns
//!   `{x, y}` vector2 from the player map-position model. Forever projects
//!   its world coordinate through containing, related 70707 map assignments;
//!   other profiles retain their normalized fixture. Active party members
//!   publish matching explicit input. Returns `nil` when unavailable.
//! - `C_Map.GetBestMapForUnit` and `C_Map.GetFallbackWorldMapID` read
//!   the simulator quest-log selection on Retail and Forever, defaulting
//!   to the initial player map. Native equivalence is not established.
//! - `C_Map.MapHasArt(uiMapID)` — whether a known map has an art record.
//! - `C_Map.OpenWorldMap(uiMapID?)` — dispatches the original world map open event.
//! - `C_Map.RequestPreloadMap(uiMapID)` — queues map art + overlay textures.

use super::helpers::{ensure_namespace, set_table_array};
use super::number_argument::{NumberKind, number_or_reason};
use crate::lua_api::globals::unit_api::{active_group_member_index, canonical_unit};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, create_table_with_capacity,
    table_get, table_set, table_set_static, val_to_string,
};
use crate::lua_api::state::{MapData, MapRect};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_bridge::TableBuilder;
#[cfg(feature = "retail-12-1-0")]
use crate::lua_bridge::val_to_i32;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
#[cfg(not(feature = "client-wrath"))]
use rilua::runtime_error;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
use std::collections::HashSet;

mod assignment_choice;
#[cfg(not(feature = "client-wrath"))]
mod assignment_rects;
#[cfg(not(feature = "client-wrath"))]
use assignment_rects as rect_source;
mod assignments;
#[cfg(feature = "client-wowforever")]
pub(crate) use assignments::first_assigned_world_map_id;
pub(crate) mod highlights;
#[cfg(not(feature = "client-wrath"))]
mod levels;
mod map_conversion;
mod map_rects;
#[cfg(client_map_tables)]
mod player_position;
#[cfg(client_map_tables)]
pub use player_position::PlayerWorldPosition;
mod quest_log_selection;
#[cfg(feature = "client-wrath")]
#[path = "c_map/seeded_rects.rs"]
mod rect_source;
mod user_waypoint;
mod world_position;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod world_size;
#[cfg(not(feature = "client-wrath"))]
mod zone_grid;

type LuaTableRef = GcRef<Table>;
type RustLuaFn = rilua::vm::closure::RustFn;

/// Explicit normalized position associated with one UI map.
#[derive(Clone, Copy, Debug)]
pub struct UnitMapPosition {
    pub ui_map_id: i32,
    pub position: (f64, f64),
}

/// Session-only waypoint state; account/character ownership and persistence are UNKNOWN.
#[derive(Clone, Copy, Debug)]
pub(crate) struct UserWaypoint {
    pub(crate) ui_map_id: i32,
    pub(crate) x: f64,
    pub(crate) y: f64,
    pub(crate) z: Option<f64>,
}

impl UserWaypoint {
    pub(crate) fn is_valid(&self) -> bool {
        self.ui_map_id != 0 && is_normalized_coordinate(self.x) && is_normalized_coordinate(self.y)
    }
}

fn is_normalized_coordinate(value: f64) -> bool {
    value.is_finite() && (0.0..=1.0).contains(&value)
}

const MAP_ART_LAYER_HASH_FIELDS: usize = 7;

const C_MAP_METHODS: &[(&str, RustLuaFn)] = &[
    (
        "GetMapArtBackgroundAtlas",
        c_map_get_map_art_background_atlas,
    ),
    ("GetMapArtID", c_map_get_map_art_id),
    #[cfg(not(feature = "client-wrath"))]
    (
        "GetMapArtHelpTextPosition",
        c_map_get_map_art_help_text_position,
    ),
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    (
        "GetMapArtZoneTextPosition",
        c_map_get_map_art_zone_text_position,
    ),
    ("GetMapArtLayerTextures", c_map_get_map_art_layer_textures),
    ("GetMapArtLayers", c_map_get_map_art_layers),
    // Forever MapDocumentation.lua:216-228 declares the same hideMapIcons result.
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    ("GetMapDisplayInfo", c_map_get_map_display_info),
    #[cfg(not(any(feature = "client-wowforever", feature = "client-wrath")))]
    ("GetAreaInfo", c_map_get_area_info),
    #[cfg(feature = "client-wowforever")]
    ("GetAreaInfo", forever_area_info),
    ("GetMapInfo", c_map_get_map_info),
    ("GetMapInfoAtPosition", c_map_get_map_info_at_position),
    ("GetMapRectOnMap", c_map_get_map_rect_on_map),
    // Retail and Forever MapDocumentation.lua:420–434.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    ("GetMapWorldSize", world_size::query),
    ("GetMapChildrenInfo", c_map_get_map_children_info),
    #[cfg(not(feature = "client-wrath"))]
    ("GetMapGroupID", c_map_get_map_group_id),
    #[cfg(not(feature = "client-wrath"))]
    ("GetMapGroupMembersInfo", c_map_get_map_group_members_info),
    (
        "GetWorldPosFromMapPos",
        world_position::get_world_pos_from_map_pos,
    ),
    (
        "GetMapPosFromWorldPos",
        world_position::get_map_pos_from_world_pos,
    ),
    ("GetPlayerMapPosition", c_map_get_player_map_position),
    ("GetBestMapForUnit", c_map_get_best_map_for_unit),
    ("GetCurrentMapID", c_map_get_current_map_id),
    ("GetFallbackWorldMapID", c_map_get_fallback_world_map_id),
    ("MapHasArt", c_map_map_has_art),
    ("RequestPreloadMap", c_map_request_preload_map),
];

pub(crate) fn register_c_map_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_Map")?;
    register_c_map_methods(state, table_ref)?;
    highlights::register(state, table_ref)?;
    #[cfg(not(feature = "client-wrath"))]
    levels::register(state, table_ref)?;
    quest_log_selection::register(state, table_ref)?;
    super::c_map_bounties::register(state)
}

fn register_c_map_methods(state: &mut LuaState, table_ref: LuaTableRef) -> LuaResult<()> {
    for (name, rust_fn) in C_MAP_METHODS {
        table_set_rust_fn_static(state, table_ref, name, *rust_fn)?;
    }
    register_world_map_actions(state, table_ref)?;
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        // Retail and Forever MapDocumentation.lua:548-561.
        table_set_rust_fn_static(
            state,
            table_ref,
            "IsMapValidForNavBarDropdown",
            c_map_is_map_valid_for_nav_bar_dropdown,
        )?;
    }
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
    ) {
        table_set_rust_fn_static(
            state,
            table_ref,
            "GetMapDisplayInfo",
            c_map_get_map_display_info,
        )?;
    }
    user_waypoint::register(state, table_ref)?;
    Ok(())
}

fn register_world_map_actions(state: &mut LuaState, table_ref: LuaTableRef) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        return Ok(());
    }
    // Pinned Retail, PTR and Forever MapDocumentation.lua:29-36, 578-585.
    table_set_rust_fn_static(
        state,
        table_ref,
        "CloseWorldMapInteraction",
        close_world_map_interaction,
    )?;
    table_set_rust_fn_static(state, table_ref, "OpenWorldMap", c_map_open_world_map)
}

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function("SetMapAreaName", supply_forever_area_name)?;
    let builder = levels::register_admin(builder)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let builder = highlights::register_admin(builder)?;
    #[cfg(feature = "retail-12-1-5")]
    let builder = builder.set_function("SetAdventureMapMapID", set_adventure_map_id)?;
    builder.set_function("SetMapGroupMember", set_map_group_member)
}

#[cfg(feature = "retail-12-1-5")]
fn set_adventure_map_id(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i64::from_stack(state, 1)?;
    borrow_state_mut(state)?.adventure_map.map_id = map_id;
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn set_map_group_member(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let group_id = i32::from_stack(state, 2)?;
    let relative_height_index = i32::from_stack(state, 3)?;
    let mut sim_state = borrow_state_mut(state)?;
    let Some(map) = sim_state.maps.get_mut(&map_id) else {
        return Err(runtime_error(format!(
            "A_Admin.SetMapGroupMember: unknown map {map_id}"
        )));
    };
    map.map_group_id = Some(group_id);
    map.map_group_relative_height_index = relative_height_index;
    Ok(0)
}

fn close_world_map_interaction(state: &mut LuaState) -> LuaResult<u32> {
    const WORLD_MAP_INTERACTION: i32 = 29;
    let was_active = borrow_state_mut(state)?
        .active_player_interactions
        .remove(&WORLD_MAP_INTERACTION);
    if was_active {
        crate::lua_api::script_helpers::fire_named_event_state(
            state,
            "PLAYER_INTERACTION_MANAGER_FRAME_HIDE",
            &[Val::Num(f64::from(WORLD_MAP_INTERACTION))],
        );
    }
    Ok(0)
}

/// INFERRED: MapDocumentation.lua:641-648 declares a synchronous event with
/// the same optional map ID; the original WorldMapMixin OnEvent opens the panel.
fn c_map_open_world_map(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::real::protected_globals::refused_inside;
    if refused_inside(state, "C_Map.OpenWorldMap")? {
        return Ok(0);
    }
    let map_id = Option::<i32>::from_stack(state, 1)?;
    let payload = map_id.map_or(Val::Nil, |id| Val::Num(f64::from(id)));
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "WORLD_MAP_OPEN",
        &[payload],
    )?;
    Ok(0)
}

pub(crate) const DEFAULT_PLAYER_MAP_ID: i32 = if cfg!(feature = "client-wowforever") {
    1436 // Westfall
} else if crate::client_profile::ACTIVE.is_vanilla_client() {
    1429 // Elwynn Forest
} else if cfg!(feature = "client-mists") {
    37 // Elwynn Forest
} else {
    2248 // Isle of Dorn
};

/// Start position on the default map: Goldshire (INFERRED from the example quests), Sentinel
/// Hill or The Forgegrounds in Dornogal. `tools/gen_areas.py` has the same positions.
pub(crate) const DEFAULT_PLAYER_MAP_POSITION: (f64, f64) =
    if crate::client_profile::ACTIVE.starts_in_elwynn_forest() {
        (0.42, 0.65)
    } else if cfg!(feature = "client-wowforever") {
        (0.533, 0.493)
    } else if cfg!(feature = "retail-12-1-5") {
        (0.497, 0.472)
    } else {
        (0.5, 0.5)
    };

/// The world map and the world position of the start position.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn start_world_position() -> Option<(i32, (f32, f32))> {
    let position = assignment_choice::single(DEFAULT_PLAYER_MAP_POSITION);
    world_position::on_world_map(DEFAULT_PLAYER_MAP_ID, position)
}
const DEFAULT_MAP_ART_BACKGROUND_ATLAS: &str = "AdventureMap_TileBg";
const MAP_DETAILS_HASH_FIELDS: usize = 5;

fn c_map_get_map_art_background_atlas(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = i32::from_stack(state, 1)?;
    if crate::map_art::get_map_art(ui_map_id as u32).is_none() {
        return Ok(0);
    }
    let atlas = create_string(state, DEFAULT_MAP_ART_BACKGROUND_ATLAS);
    state.push(atlas);
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn forever_area_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = Option::<i32>::from_stack(state, 1)?;
    let name = {
        let sim = borrow_state(state)?;
        id.and_then(|id| sim.map_area_names.get(&id).cloned())
    };
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn supply_forever_area_name(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let name = Option::<String>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(name) = name {
        sim.map_area_names.insert(id, name);
    } else {
        sim.map_area_names.remove(&id);
    }
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn default_forever_area_names() -> std::collections::HashMap<i32, String> {
    // INFERRED for Forever: classic IDs 1, 219 and 922 match the verified
    // Retail 70783 AreaTable names; the latter two occur in Forever Westfall art.
    [
        (1, "Dun Morogh"),
        (219, "Alexston Farmstead"),
        (922, "The Dust Plains"),
    ]
    .into_iter()
    .map(|(id, name)| (id, name.to_owned()))
    .collect()
}

#[cfg(not(any(feature = "client-wowforever", feature = "client-wrath")))]
fn c_map_get_area_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(area_id) = read_optional_area_id(state)? else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let value =
        crate::areas::area_name(area_id).map_or(Val::Nil, |name| create_string(state, name));
    state.push(value);
    Ok(1)
}

#[cfg(not(any(feature = "client-wowforever", feature = "client-wrath")))]
fn read_optional_area_id(state: &LuaState) -> LuaResult<Option<i32>> {
    #[cfg(feature = "retail-12-1-0")]
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    #[cfg(not(feature = "retail-12-1-0"))]
    let value = stack_val(state, 1);
    if matches!(value, Val::Nil) {
        return Ok(None);
    }
    #[cfg(feature = "retail-12-1-0")]
    {
        val_to_i32(value, 1).map(Some)
    }
    #[cfg(not(feature = "retail-12-1-0"))]
    {
        i32::from_stack(state, 1).map(Some)
    }
}

fn read_scalar_map_id(state: &LuaState) -> LuaResult<i32> {
    #[cfg(feature = "retail-12-1-0")]
    {
        let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
        val_to_i32(value, 1)
    }
    #[cfg(not(feature = "retail-12-1-0"))]
    {
        i32::from_stack(state, 1)
    }
}

#[cfg(not(feature = "client-wrath"))]
fn c_map_get_map_group_id(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = read_scalar_map_id(state)?;
    let group_id = borrow_state(state)?
        .maps
        .get(&map_id)
        .and_then(|map| map.map_group_id);
    if let Some(group_id) = group_id {
        state.push(Val::Num(f64::from(group_id)));
        return Ok(1);
    }
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn c_map_get_map_group_members_info(state: &mut LuaState) -> LuaResult<u32> {
    let group_id = i32::from_stack(state, 1)?;
    let maps = borrow_state(state)?.maps.clone();
    let members = map_group_members(&maps, group_id);
    if members.is_empty() {
        return Ok(0);
    }
    let result = create_table_with_capacity(state, members.len());
    for (index, map) in members.iter().enumerate() {
        let info = push_map_group_member_info(state, map);
        set_table_array(state, result, index as i64 + 1, info);
    }
    state.push(result);
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn map_group_members(
    maps: &std::collections::HashMap<i32, MapData>,
    group_id: i32,
) -> Vec<&MapData> {
    let mut members: Vec<_> = maps
        .values()
        .filter(|map| map.map_group_id == Some(group_id))
        .collect();
    // INFERRED (R88cy pending): display lower relative-height indexes first.
    members.sort_by_key(|map| (map.map_group_relative_height_index, map.ui_map_id));
    members
}

#[cfg(not(feature = "client-wrath"))]
fn push_map_group_member_info(state: &mut LuaState, map: &MapData) -> Val {
    let info = create_table_with_capacity(state, 3);
    let name = create_string(state, &map.name);
    table_set_static(state, info, "mapID", Val::Num(f64::from(map.ui_map_id)));
    table_set_static(
        state,
        info,
        "relativeHeightIndex",
        Val::Num(f64::from(map.map_group_relative_height_index)),
    );
    table_set_static(state, info, "name", name);
    info
}

fn c_map_get_map_art_id(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = read_scalar_map_id(state)?;
    if map_info_source(&borrow_state(state)?.maps, ui_map_id).is_none() {
        return Ok(0);
    }

    let art_id = u32::try_from(ui_map_id)
        .ok()
        .and_then(crate::map_art::get_map_art)
        .map_or(0, |map_art| map_art.art_id);
    state.push(Val::Num(f64::from(art_id)));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn c_map_get_map_art_help_text_position(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = read_scalar_map_id(state)?;
    let position = help_text_position(map_id).unwrap_or(0);
    state.push(Val::Num(f64::from(position)));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn help_text_position(map_id: i32) -> Option<u32> {
    let lookup = match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::WowForever => {
            sim_data::ui_map_help_text_positions_forever::get_ui_map_help_text_position
        }
        _ => sim_data::ui_map_help_text_positions::get_ui_map_help_text_position,
    };
    u32::try_from(map_id).ok().and_then(lookup).map(u32::from)
}

/// `UiMap.HelpTextPosition` of the client table.
#[cfg(classic_client_api)]
fn help_text_position(map_id: i32) -> Option<u32> {
    use crate::client_map_tables as tables;
    tables::rows(tables::UI_MAP)
        .find(|row| tables::number::<i32>(row, 1) == map_id)
        .map(|row| tables::number(&row, 9))
}

// INFERRED: Retail 70688 reads UiMap.MapArtZoneTextPosition; missing records return 0.
// Retail and Forever MapDocumentation.lua:168–181 declare the same non-nil enum result.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn c_map_get_map_art_zone_text_position(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = read_scalar_map_id(state)?;
    let lookup = match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::WowForever => {
            sim_data::ui_map_help_text_positions_forever::get_ui_map_zone_text_position
        }
        _ => sim_data::ui_map_help_text_positions::get_ui_map_zone_text_position,
    };
    let position = u32::try_from(map_id).ok().map_or(0, lookup);
    state.push(Val::Num(f64::from(position)));
    Ok(1)
}

fn c_map_get_map_art_layers(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = Option::<i32>::from_stack(state, 1)?.unwrap_or(DEFAULT_PLAYER_MAP_ID);
    let Some(map_art) = crate::map_art::get_map_art(ui_map_id as u32) else {
        return Ok(0);
    };

    let layers = create_table(state);
    for (index, layer) in map_art.layers.iter().enumerate() {
        let layer_info = create_map_art_layer_table(state, layer);
        set_table_array(state, layers, index as i64 + 1, layer_info);
    }

    state.push(layers);
    Ok(1)
}

fn create_map_art_layer_table(state: &mut LuaState, layer: &crate::map_art::MapArtLayer) -> Val {
    let layer_info = create_table_with_capacity(state, MAP_ART_LAYER_HASH_FIELDS);
    table_set_num_field(state, layer_info, "layerWidth", layer.layer_width as f64);
    table_set_num_field(state, layer_info, "layerHeight", layer.layer_height as f64);
    table_set_num_field(state, layer_info, "tileWidth", layer.tile_width as f64);
    table_set_num_field(state, layer_info, "tileHeight", layer.tile_height as f64);
    table_set_num_field(state, layer_info, "minScale", layer.min_scale as f64);
    table_set_num_field(state, layer_info, "maxScale", layer.max_scale as f64);
    table_set_num_field(
        state,
        layer_info,
        "additionalZoomSteps",
        layer.additional_zoom_steps as f64,
    );
    layer_info
}

fn table_set_num_field(state: &mut LuaState, table: Val, key: &str, value: f64) {
    table_set(state, table, key, Val::Num(value));
}

fn c_map_get_map_art_layer_textures(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = i32::from_stack(state, 1)?;
    let layer_index = i32::from_stack(state, 2)?;
    if layer_index < 1 {
        return Ok(0);
    }

    let Some(map_art) = crate::map_art::get_map_art(ui_map_id as u32) else {
        return Ok(0);
    };
    let Some(textures) = map_art.tiles.get((layer_index - 1) as usize) else {
        return Ok(0);
    };

    let texture_ids = create_table(state);
    for (index, file_data_id) in textures.iter().copied().enumerate() {
        set_table_array(
            state,
            texture_ids,
            index as i64 + 1,
            Val::Num(file_data_id as f64),
        );
    }
    state.push(texture_ids);
    Ok(1)
}

fn read_map_display_id(state: &LuaState) -> LuaResult<i32> {
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Num(number) = value else {
        return Err(rilua::runtime_error(
            "map display selector #1 requires a number",
        ));
    };
    let is_exact_integer = number.is_finite() && number.fract() == 0.0;
    let is_in_range = (i32::MIN as f64..=i32::MAX as f64).contains(&number);
    if !is_exact_integer || !is_in_range {
        return Err(rilua::runtime_error(
            "map display selector #1 requires an integer representable as i32",
        ));
    }
    Ok(number as i32)
}

fn c_map_get_map_display_info(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = read_map_display_id(state)?;
    let hide_icons = borrow_state(state)?
        .map_display_hide_icons
        .get(&ui_map_id)
        .copied();
    let Some(hide_icons) = hide_icons else {
        return Ok(0);
    };
    state.push(Val::Bool(hide_icons));
    Ok(1)
}

fn c_map_get_map_info(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local info = C_Map.GetMapInfo(uiMapID)";
    let ui_map_id = number_or_reason(state, 1, NumberKind::Int32, USAGE)
        .map_err(|reason| rilua::stdlib::arg_error(state, 1, &reason))?
        .trunc() as i32;
    let map = borrow_state(state)?.maps.get(&ui_map_id).cloned();
    let details = match map {
        Some(map) => push_map_details_table(state, &map),
        None => match ui_map_table_entry(ui_map_id) {
            Some(info) => push_ui_map_table_details(state, ui_map_id, info),
            None => return Ok(0),
        },
    };
    state.push(details);
    Ok(1)
}

const UI_MAP_TYPE_CONTINENT: i32 = 2;
const UI_MAP_TYPE_ZONE: i32 = 3;
const UI_MAP_FLAG_FORCE_ON_NAVBAR: i32 = 0x8000;
const UI_MAP_FLAG_DO_NOT_SHOW_ON_NAVBAR: i32 = 0x80000;

/// INFERRED (R-request pending): a known map is valid when its UiMap flags
/// do not carry `DoNotShowOnNavbar` and it is a continent or zone or carries
/// `ForceOnNavbar` (Forever `MapConstantsDocumentation.lua:55,59`).
fn c_map_is_map_valid_for_nav_bar_dropdown(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = i32::from_stack(state, 1)?;
    let valid = map_info_source(&borrow_state(state)?.maps, ui_map_id)
        .is_some_and(|map| is_nav_bar_dropdown_map(map.map_type(), map.flags()));
    state.push(Val::Bool(valid));
    Ok(1)
}

fn is_nav_bar_dropdown_map(map_type: i32, flags: i32) -> bool {
    if flags & UI_MAP_FLAG_DO_NOT_SHOW_ON_NAVBAR != 0 {
        return false;
    }
    flags & UI_MAP_FLAG_FORCE_ON_NAVBAR != 0
        || matches!(map_type, UI_MAP_TYPE_CONTINENT | UI_MAP_TYPE_ZONE)
}

fn c_map_get_map_info_at_position(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = i32::from_stack(state, 1)?;
    let normalized_x = f64::from_stack(state, 2)?;
    let normalized_y = f64::from_stack(state, 3)?;
    let ignore_zone_data = Option::<bool>::from_stack(state, 4)?.unwrap_or(false);
    let resolved = {
        let sim = borrow_state(state)?;
        let point = (normalized_x, normalized_y);
        map_rects::map_at(&sim, ui_map_id, point, ignore_zone_data)
            .and_then(|found| map_info_source(&sim.maps, found))
    };
    let Some(found) = resolved else {
        return Ok(0);
    };
    let details = found.push_details(state);
    state.push(details);
    Ok(1)
}

/// Result for two known maps without a complete chain of rectangles between them.
const NO_MAP_RECT: MapRect = MapRect {
    left: 0.0,
    right: 0.0,
    top: 0.0,
    bottom: 0.0,
};

fn c_map_get_map_rect_on_map(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = i32::from_stack(state, 1)?;
    let top_map_id = i32::from_stack(state, 2)?;
    let rect = {
        let sim = borrow_state(state)?;
        let known = |id| map_info_source(&sim.maps, id).is_some();
        if !known(ui_map_id) || !known(top_map_id) {
            return Ok(0);
        }
        map_rects::map_rect_on_map(&sim, ui_map_id, top_map_id).unwrap_or(NO_MAP_RECT)
    };
    state.push(Val::Num(rect.left));
    state.push(Val::Num(rect.right));
    state.push(Val::Num(rect.top));
    state.push(Val::Num(rect.bottom));
    Ok(4)
}

fn push_map_details_table(state: &mut LuaState, map: &MapData) -> Val {
    let t = create_table_with_capacity(state, MAP_DETAILS_HASH_FIELDS);
    let name = create_string(state, &map.name);
    table_set_static(state, t, "mapID", Val::Num(map.ui_map_id as f64));
    table_set_static(state, t, "name", name);
    table_set_static(state, t, "mapType", Val::Num(map.map_type as f64));
    table_set_static(state, t, "parentMapID", Val::Num(map.parent_map_id as f64));
    table_set_static(state, t, "flags", Val::Num(map.flags as f64));
    t
}

/// The client's UiMap row of a map that `SimState.maps` does not list. Only Retail and
/// PTR use the shared table this way.
fn ui_map_table_entry(ui_map_id: i32) -> Option<&'static crate::ui_maps::UiMapInfo> {
    if !crate::client_profile::ACTIVE.uses_retail_model() {
        return None;
    }
    u32::try_from(ui_map_id)
        .ok()
        .and_then(crate::ui_maps::get_ui_map)
}

enum MapInfoSource {
    Seeded(MapData),
    UiMap {
        ui_map_id: i32,
        info: &'static crate::ui_maps::UiMapInfo,
    },
}

impl MapInfoSource {
    fn map_type(&self) -> i32 {
        match self {
            Self::Seeded(map) => map.map_type,
            Self::UiMap { info, .. } => info.map_type as i32,
        }
    }

    fn flags(&self) -> i32 {
        match self {
            Self::Seeded(map) => map.flags,
            Self::UiMap { info, .. } => info.flags as i32,
        }
    }

    fn push_details(self, state: &mut LuaState) -> Val {
        match self {
            Self::Seeded(map) => push_map_details_table(state, &map),
            Self::UiMap { ui_map_id, info } => push_ui_map_table_details(state, ui_map_id, info),
        }
    }
}

#[cfg(scenario_api)]
pub(super) fn has_known_map(maps: &std::collections::HashMap<i32, MapData>, map_id: i32) -> bool {
    maps.contains_key(&map_id) || ui_map_table_entry(map_id).is_some()
}

fn map_info_source(
    maps: &std::collections::HashMap<i32, MapData>,
    ui_map_id: i32,
) -> Option<MapInfoSource> {
    if let Some(map) = maps.get(&ui_map_id) {
        return Some(MapInfoSource::Seeded(map.clone()));
    }
    let info = ui_map_table_entry(ui_map_id)?;
    Some(MapInfoSource::UiMap { ui_map_id, info })
}

pub(crate) fn map_type_for_ui_map_id(
    maps: &std::collections::HashMap<i32, MapData>,
    ui_map_id: i32,
) -> Option<i32> {
    map_info_source(maps, ui_map_id).map(|info| info.map_type())
}

type MapChildrenByParent = std::collections::HashMap<i32, Vec<i32>>;

fn insert_map_child(children: &mut MapChildrenByParent, parent_id: i32, child_id: i32) {
    let child_ids = children.entry(parent_id).or_default();
    if !child_ids.contains(&child_id) {
        child_ids.push(child_id);
    }
}

fn append_explicit_map_children(
    maps: &std::collections::HashMap<i32, MapData>,
    children: &mut MapChildrenByParent,
) {
    for map in maps.values() {
        children
            .entry(map.ui_map_id)
            .or_default()
            .extend(map.child_map_ids.iter().copied());
    }
}

fn append_seeded_map_parent_links(
    maps: &std::collections::HashMap<i32, MapData>,
    children: &mut MapChildrenByParent,
) {
    let mut parent_links = maps
        .values()
        .map(|map| (map.parent_map_id, map.ui_map_id))
        .collect::<Vec<_>>();
    parent_links.sort_unstable();
    for (parent_id, child_id) in parent_links {
        insert_map_child(children, parent_id, child_id);
    }
}

fn append_ui_map_catalog_children(
    maps: &std::collections::HashMap<i32, MapData>,
    children: &mut MapChildrenByParent,
) {
    let mut parent_links = crate::ui_maps::UI_MAP_DB
        .entries()
        .filter_map(|(ui_map_id, info)| {
            let ui_map_id = i32::try_from(*ui_map_id).ok()?;
            if maps.contains_key(&ui_map_id) {
                return None;
            }
            let parent_id = i32::try_from(info.parent_map_id).ok()?;
            Some((parent_id, ui_map_id))
        })
        .collect::<Vec<_>>();
    parent_links.sort_unstable();
    for (parent_id, child_id) in parent_links {
        insert_map_child(children, parent_id, child_id);
    }
}

fn map_children_by_parent(maps: &std::collections::HashMap<i32, MapData>) -> MapChildrenByParent {
    let mut children = MapChildrenByParent::new();
    append_explicit_map_children(maps, &mut children);
    if crate::client_profile::ACTIVE.uses_retail_model() {
        append_seeded_map_parent_links(maps, &mut children);
        append_ui_map_catalog_children(maps, &mut children);
    }
    children
}

fn push_ui_map_table_details(
    state: &mut LuaState,
    ui_map_id: i32,
    info: &crate::ui_maps::UiMapInfo,
) -> Val {
    let t = create_table_with_capacity(state, MAP_DETAILS_HASH_FIELDS);
    let name = create_string(state, info.name);
    table_set_static(state, t, "mapID", Val::Num(ui_map_id as f64));
    table_set_static(state, t, "name", name);
    table_set_static(state, t, "mapType", Val::Num(info.map_type as f64));
    table_set_static(state, t, "parentMapID", Val::Num(info.parent_map_id as f64));
    table_set_static(state, t, "flags", Val::Num(info.flags as f64));
    t
}

fn collect_children(
    maps: &std::collections::HashMap<i32, MapData>,
    root: i32,
    all_descendants: bool,
    map_type_filter: Option<i32>,
) -> Option<Vec<MapInfoSource>> {
    map_info_source(maps, root)?;
    let children_by_parent = map_children_by_parent(maps);
    Some(collect_children_from_index(
        maps,
        &children_by_parent,
        root,
        all_descendants,
        map_type_filter,
    ))
}

fn append_map_children(
    frontier: &mut Vec<i32>,
    children_by_parent: &MapChildrenByParent,
    parent_id: i32,
) {
    if let Some(children) = children_by_parent.get(&parent_id) {
        frontier.extend(children.iter().copied());
    }
}

fn collect_children_from_index(
    maps: &std::collections::HashMap<i32, MapData>,
    children_by_parent: &MapChildrenByParent,
    root: i32,
    all_descendants: bool,
    map_type_filter: Option<i32>,
) -> Vec<MapInfoSource> {
    let mut out = Vec::new();
    let mut visited = HashSet::new();
    let mut frontier = children_by_parent.get(&root).cloned().unwrap_or_default();

    while let Some(child_id) = frontier.pop() {
        if !visited.insert(child_id) {
            continue;
        }
        let Some(child) = map_info_source(maps, child_id) else {
            continue;
        };
        if map_type_filter.is_none_or(|filter| child.map_type() == filter) {
            out.push(child);
        }
        if all_descendants {
            append_map_children(&mut frontier, children_by_parent, child_id);
        }
    }

    out
}

fn c_map_get_map_children_info(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = i32::from_stack(state, 1)?;
    let map_type_filter = match stack_val(state, 2) {
        Val::Num(n) => Some(n as i32),
        _ => None,
    };
    let all_descendants = matches!(stack_val(state, 3), Val::Bool(true));
    let children = collect_children(
        &borrow_state(state)?.maps,
        ui_map_id,
        all_descendants,
        map_type_filter,
    );
    let Some(children) = children else {
        return Ok(0);
    };

    let array = create_table(state);
    for (index, child) in children.into_iter().enumerate() {
        let entry = child.push_details(state);
        set_table_array(state, array, index as i64 + 1, entry);
    }
    state.push(array);
    Ok(1)
}

pub(super) fn create_world_position_vector(state: &mut LuaState, x: f64, y: f64) -> LuaResult<Val> {
    let vector = create_table(state);
    table_set_static(state, vector, "x", Val::Num(x));
    table_set_static(state, vector, "y", Val::Num(y));
    let Val::Table(vector_ref) = vector else {
        unreachable!("create_table must return table");
    };
    table_set_rust_fn_static(state, vector_ref, "GetXY", world_position_get_xy)?;
    Ok(Val::Table(vector_ref))
}

fn world_position_get_xy(state: &mut LuaState) -> LuaResult<u32> {
    let position = stack_val(state, 1);
    let x = match table_get(state, position, "x") {
        Val::Num(value) => value,
        _ => 0.0,
    };
    let y = match table_get(state, position, "y") {
        Val::Num(value) => value,
        _ => 0.0,
    };
    state.push(Val::Num(x));
    state.push(Val::Num(y));
    Ok(2)
}

fn c_map_get_player_map_position(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = i32::from_stack(state, 1)?;
    let unit_token = val_to_string(state, stack_val(state, 2)).unwrap_or_default();
    let position = {
        let sim = borrow_state(state)?;
        unit_position_on_map(&sim, ui_map_id, &unit_token)
    };
    let Some((x, y)) = position else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let position = create_world_position_vector(state, x, y)?;
    state.push(position);
    Ok(1)
}

fn unit_position_on_map(
    sim: &crate::lua_api::SimState,
    ui_map_id: i32,
    unit: &str,
) -> Option<(f64, f64)> {
    if !sim.maps.contains_key(&ui_map_id) {
        return None;
    }
    let unit = canonical_unit(sim, unit);
    if matches!(unit, "player" | "") {
        return player_position_on_map(sim, ui_map_id);
    }
    active_group_member_index(sim, unit)
        .and_then(|index| sim.party_members.get(index))
        .and_then(|member| member.map_position)
        .filter(|input| input.ui_map_id == ui_map_id)
        .map(|input| input.position)
}

#[cfg(client_map_tables)]
fn player_position_on_map(sim: &crate::lua_api::SimState, ui_map_id: i32) -> Option<(f64, f64)> {
    player_position::player_position_on_map(sim, ui_map_id)
}

#[cfg(not(client_map_tables))]
fn player_position_on_map(sim: &crate::lua_api::SimState, _ui_map_id: i32) -> Option<(f64, f64)> {
    Some(sim.player_map_position)
}

fn c_map_get_best_map_for_unit(state: &mut LuaState) -> LuaResult<u32> {
    let unit = stack_val(state, 1);
    let unit_token = val_to_string(state, unit).unwrap_or_default();
    if unit != Val::Nil && unit_token != "player" {
        state.push(Val::Nil);
        return Ok(1);
    }
    c_map_get_current_map_id(state)
}

pub(crate) fn best_map_for_player(state: &LuaState) -> LuaResult<f64> {
    let sim = borrow_state(state)?;
    #[cfg(client_map_tables)]
    let default = sim.player_world_position.ui_map;
    #[cfg(not(client_map_tables))]
    let default = DEFAULT_PLAYER_MAP_ID;
    Ok(sim.quest_log_selected_map_id.unwrap_or(f64::from(default)))
}

fn c_map_get_current_map_id(state: &mut LuaState) -> LuaResult<u32> {
    let current = best_map_for_player(state)?;
    state.push(Val::Num(current));
    Ok(1)
}

fn c_map_get_fallback_world_map_id(state: &mut LuaState) -> LuaResult<u32> {
    c_map_get_current_map_id(state)
}

fn c_map_map_has_art(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = i32::from_stack(state, 1)?;
    let has_art = map_info_source(&borrow_state(state)?.maps, ui_map_id).is_some()
        && u32::try_from(ui_map_id)
            .ok()
            .and_then(crate::map_art::get_map_art)
            .is_some_and(|record| record.art_id != 0);
    state.push(Val::Bool(has_art));
    Ok(1)
}

fn c_map_request_preload_map(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_id = i32::from_stack(state, 1)?;
    let queued_paths = collect_preload_paths_for_map(ui_map_id);
    borrow_state_mut(state)?.enqueue_texture_preloads(queued_paths);
    Ok(0)
}

fn collect_preload_paths_for_map(ui_map_id: i32) -> Vec<String> {
    let mut paths = Vec::new();
    if let Some(art_info) = crate::map_art::get_map_art(ui_map_id as u32) {
        for file_data_id in art_info
            .tiles
            .iter()
            .flat_map(|tiles| tiles.iter().copied())
        {
            if let Some(path) = file_data_id_to_wow_path(file_data_id) {
                paths.push(path);
            }
        }
    }
    if let Some(overlays) = crate::map_exploration::get_overlays_for_map(ui_map_id as u32) {
        for file_data_id in overlays
            .iter()
            .flat_map(|overlay| overlay.file_data_ids.iter().copied())
        {
            if let Some(path) = file_data_id_to_wow_path(file_data_id) {
                paths.push(path);
            }
        }
    }
    paths
}

fn file_data_id_to_wow_path(file_data_id: u32) -> Option<String> {
    let path = crate::manifest_interface_data::get_texture_path(file_data_id)?;
    Some(format!("Interface\\{}", path.replace('/', "\\")))
}
