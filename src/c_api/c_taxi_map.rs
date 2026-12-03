//! INFERRED (R88cp): taxi-node queries filter supplied nodes by UI map ID.
//! `ShouldMapShowTaxiNodes` is true for Continent and Zone map types in the existing map-info catalog.

use crate::c_api::c_player_interaction_manager::TAXI_NODE_INTERACTION;
use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table_with_capacity, table_get,
    table_set_static, val_to_string,
};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val, runtime_error};

const SET_NODES_ERROR: &str = "A_Admin.SetTaxiMapNodes: expected an array of node tables";
const UI_MAP_TYPE_CONTINENT: i32 = 2;
const UI_MAP_TYPE_ZONE: i32 = 3;

#[derive(Clone, Debug, PartialEq)]
pub struct TaxiMapNode {
    pub map_id: i32,
    pub node_id: u32,
    pub name: String,
    pub atlas_name: String,
    pub texture_kit: String,
    pub faction: u8,
    pub x: f64,
    pub y: f64,
    pub state: u8,
    pub slot_index: u32,
    pub undiscovered: bool,
    pub use_special_icon: bool,
    pub special_icon_cost_string: Option<String>,
    pub map_layer_transition: bool,
    /// Copper cost read by `TaxiNodeCost`; 0 when the host supplies none.
    pub cost: u64,
    /// Hops `(sourceSlot, destinationSlot)` from the current node to this node.
    pub routes: Vec<(u32, u32)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct TaxiMapState {
    pub ui_map_id: i32,
    pub nodes: Vec<TaxiMapNode>,
    pub selected_slot: Option<u32>,
    pub pending_fare: Option<i64>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_TaxiMap")?;
    table_set_rust_fn_static(state, namespace, "GetAllTaxiNodes", get_all_taxi_nodes)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetTaxiNodesForMap",
        get_taxi_nodes_for_map,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "ShouldMapShowTaxiNodes",
        should_map_show_nodes,
    )?;
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, state.global, "TakeTaxiNode", take_taxi_node)?;
    // INFERRED on Camelot: the selected TaxiFrame and FlightMap close on TAXIMAP_CLOSED.
    table_set_rust_fn_static(state, state.global, "CloseTaxiMap", close_taxi_map)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetTaxiMapNodes", set_taxi_map_nodes)?
        .set_function("SetTaxiMapID", set_taxi_map_id)?
        .set_function("OpenTaxiMap", open_taxi_map)
}

fn get_all_taxi_nodes(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let nodes = nodes_for_map(state, map_id)?;
    let result = create_table_with_capacity(state, nodes.len());
    for (index, node) in nodes.iter().enumerate() {
        let value = taxi_node_info(state, node)?;
        set_table_array(state, result, index as i64 + 1, value);
    }
    state.push(result);
    Ok(1)
}

fn get_taxi_nodes_for_map(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let nodes = nodes_for_map(state, map_id)?;
    let result = create_table_with_capacity(state, nodes.len());
    for (index, node) in nodes.iter().enumerate() {
        let value = map_taxi_node_info(state, node)?;
        set_table_array(state, result, index as i64 + 1, value);
    }
    state.push(result);
    Ok(1)
}

fn should_map_show_nodes(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let map_type = {
        let sim_state = borrow_state(state)?;
        crate::c_api::c_map::map_type_for_ui_map_id(&sim_state.maps, map_id)
    };
    let should_show = map_type
        .is_some_and(|map_type| matches!(map_type, UI_MAP_TYPE_CONTINENT | UI_MAP_TYPE_ZONE));
    state.push(Val::Bool(should_show));
    Ok(1)
}

fn set_taxi_map_nodes(state: &mut LuaState) -> LuaResult<u32> {
    let nodes = read_taxi_map_nodes(state, stack_val(state, 1))?;
    borrow_state_mut(state)?.taxi_map.nodes = nodes;
    Ok(0)
}

fn set_taxi_map_id(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    borrow_state_mut(state)?.taxi_map.ui_map_id = map_id;
    Ok(0)
}

fn open_taxi_map(state: &mut LuaState) -> LuaResult<u32> {
    let ui_map_system = i32::from_stack(state, 1)?;
    open_taxi_interaction(state, ui_map_system)?;
    Ok(0)
}

fn open_taxi_interaction(state: &mut LuaState, ui_map_system: i32) -> LuaResult<()> {
    borrow_state_mut(state)?
        .active_player_interactions
        .insert(TAXI_NODE_INTERACTION);
    fire_named_event_state(
        state,
        "PLAYER_INTERACTION_MANAGER_FRAME_SHOW",
        &[Val::Num(f64::from(TAXI_NODE_INTERACTION))],
    );
    fire_named_event_state(
        state,
        "TAXIMAP_OPENED",
        &[Val::Num(f64::from(ui_map_system))],
    );
    Ok(())
}

fn close_taxi_map(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_player_interaction_manager::clear_interaction_type(
        state,
        TAXI_NODE_INTERACTION,
    )?;
    Ok(0)
}

// R88h159: selection checks the fare but does not itself debit it.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn take_taxi_node(state: &mut LuaState) -> LuaResult<u32> {
    let slot = u32::from_stack(state, 1)?;
    if request_taxi_flight(&mut *borrow_state_mut(state)?, slot) {
        crate::lua_api::timer_layout::defer_rust_event(
            state,
            complete_departure,
            "taxi departure",
        )?;
    }
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn request_taxi_flight(sim: &mut crate::lua_api::SimState, slot: u32) -> bool {
    if sim.player.on_taxi
        || sim.taxi_map.pending_fare.is_some()
        || !sim
            .active_player_interactions
            .contains(&TAXI_NODE_INTERACTION)
    {
        return false;
    }
    let Some(node) = sim
        .taxi_map
        .nodes
        .iter()
        .find(|node| node.slot_index == slot && node.state == 1 && !node.routes.is_empty())
    else {
        return false;
    };
    let Ok(cost) = i64::try_from(node.cost) else {
        return false;
    };
    if sim.player.money < cost {
        return false;
    }
    sim.taxi_map.selected_slot = Some(slot);
    sim.taxi_map.pending_fare = Some(cost);
    true
}

// INFERRED: complete the local departure at the next timer boundary.
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn complete_departure(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        let Some(cost) = sim.taxi_map.pending_fare.take() else {
            return Ok(0);
        };
        if sim.player.money < cost
            || !sim
                .active_player_interactions
                .contains(&TAXI_NODE_INTERACTION)
        {
            return Ok(0);
        }
        sim.player.money -= cost;
        sim.player.on_taxi = true;
    }
    fire_named_event_state(state, "PLAYER_MONEY", &[]);
    close_taxi_map(state)?;
    fire_named_event_state(state, "PLAYER_CONTROL_LOST", &[]);
    Ok(0)
}

fn read_taxi_map_nodes(state: &mut LuaState, value: Val) -> LuaResult<Vec<TaxiMapNode>> {
    let Val::Table(array_ref) = value else {
        return Err(runtime_error(SET_NODES_ERROR));
    };
    let length = state
        .gc
        .tables
        .get(array_ref)
        .ok_or_else(|| runtime_error(SET_NODES_ERROR))?
        .len(&state.gc.string_arena);
    (1..=length)
        .map(|index| {
            let entry = state
                .gc
                .tables
                .get(array_ref)
                .map(|array| array.get_int(index as i64))
                .unwrap_or(Val::Nil);
            read_taxi_map_node(state, entry)
        })
        .collect()
}

fn read_taxi_map_node(state: &mut LuaState, value: Val) -> LuaResult<TaxiMapNode> {
    let Val::Table(table) = value else {
        return Err(runtime_error(SET_NODES_ERROR));
    };
    Ok(TaxiMapNode {
        map_id: read_integer(state, table, "mapID", i32::MIN.into(), i32::MAX.into())? as i32,
        node_id: read_integer(state, table, "nodeID", 0.0, u32::MAX as f64)? as u32,
        name: read_string(state, table, "name")?,
        atlas_name: read_string(state, table, "atlasName")?,
        texture_kit: read_string(state, table, "textureKit")?,
        faction: read_integer(state, table, "faction", 0.0, 2.0)? as u8,
        x: read_number(state, table, "x")?,
        y: read_number(state, table, "y")?,
        state: read_integer(state, table, "state", 0.0, 2.0)? as u8,
        slot_index: read_integer(state, table, "slotIndex", 0.0, u32::MAX as f64)? as u32,
        undiscovered: read_bool(state, table, "isUndiscovered")?,
        use_special_icon: read_bool(state, table, "useSpecialIcon")?,
        special_icon_cost_string: read_optional_string(state, table, "specialIconCostString")?,
        map_layer_transition: read_bool(state, table, "isMapLayerTransition")?,
        cost: read_optional_integer(state, table, "cost", u64::MAX as f64)?.unwrap_or(0) as u64,
        routes: read_routes(state, table)?,
    })
}

fn read_optional_integer(
    state: &mut LuaState,
    table: GcRef<Table>,
    key: &str,
    max: f64,
) -> LuaResult<Option<i64>> {
    match table_get(state, Val::Table(table), key) {
        Val::Nil => Ok(None),
        _ => read_integer(state, table, key, 0.0, max).map(Some),
    }
}

fn read_routes(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<Vec<(u32, u32)>> {
    let routes = match table_get(state, Val::Table(table), "routes") {
        Val::Nil => return Ok(Vec::new()),
        Val::Table(routes) => routes,
        _ => return Err(invalid_field("routes")),
    };
    let length = state
        .gc
        .tables
        .get(routes)
        .map_or(0, |array| array.len(&state.gc.string_arena));
    (1..=length)
        .map(|index| {
            let hop = state
                .gc
                .tables
                .get(routes)
                .map_or(Val::Nil, |array| array.get_int(index as i64));
            read_route_hop(state, hop)
        })
        .collect()
}

fn read_route_hop(state: &mut LuaState, hop: Val) -> LuaResult<(u32, u32)> {
    let Val::Table(hop) = hop else {
        return Err(invalid_field("routes"));
    };
    let max = f64::from(u32::MAX);
    let source = read_integer(state, hop, "sourceSlot", 1.0, max)? as u32;
    let destination = read_integer(state, hop, "destinationSlot", 1.0, max)? as u32;
    Ok((source, destination))
}

fn read_number(state: &mut LuaState, table: GcRef<Table>, key: &str) -> LuaResult<f64> {
    match table_get(state, Val::Table(table), key) {
        Val::Num(value) if value.is_finite() => Ok(value),
        _ => Err(invalid_field(key)),
    }
}

fn read_integer(
    state: &mut LuaState,
    table: GcRef<Table>,
    key: &str,
    min: f64,
    max: f64,
) -> LuaResult<i64> {
    let value = read_number(state, table, key)?;
    if value.fract() == 0.0 && (min..=max).contains(&value) {
        Ok(value as i64)
    } else {
        Err(invalid_field(key))
    }
}

fn read_string(state: &mut LuaState, table: GcRef<Table>, key: &str) -> LuaResult<String> {
    let value = table_get(state, Val::Table(table), key);
    val_to_string(state, value).ok_or_else(|| invalid_field(key))
}

fn read_optional_string(
    state: &mut LuaState,
    table: GcRef<Table>,
    key: &str,
) -> LuaResult<Option<String>> {
    let value = table_get(state, Val::Table(table), key);
    match value {
        Val::Nil => Ok(None),
        value => val_to_string(state, value)
            .map(Some)
            .ok_or_else(|| invalid_field(key)),
    }
}

fn read_bool(state: &mut LuaState, table: GcRef<Table>, key: &str) -> LuaResult<bool> {
    match table_get(state, Val::Table(table), key) {
        Val::Bool(value) => Ok(value),
        _ => Err(invalid_field(key)),
    }
}

fn invalid_field(key: &str) -> rilua::LuaError {
    runtime_error(format!("A_Admin.SetTaxiMapNodes: invalid {key}"))
}

fn nodes_for_map(state: &LuaState, map_id: i32) -> LuaResult<Vec<TaxiMapNode>> {
    Ok(borrow_state(state)?
        .taxi_map
        .nodes
        .iter()
        .filter(|node| node.map_id == map_id)
        .cloned()
        .collect())
}

fn taxi_node_info(state: &mut LuaState, node: &TaxiMapNode) -> LuaResult<Val> {
    let position = super::c_map::create_world_position_vector(state, node.x, node.y)?;
    let info = create_table_with_capacity(state, 10);
    set_node_identity_fields(state, info, node, position);
    table_set_static(state, info, "state", Val::Num(f64::from(node.state)));
    table_set_static(
        state,
        info,
        "slotIndex",
        Val::Num(f64::from(node.slot_index)),
    );
    table_set_static(
        state,
        info,
        "useSpecialIcon",
        Val::Bool(node.use_special_icon),
    );
    table_set_static(
        state,
        info,
        "isMapLayerTransition",
        Val::Bool(node.map_layer_transition),
    );
    if let Some(value) = &node.special_icon_cost_string {
        let value = create_string(state, value);
        table_set_static(state, info, "specialIconCostString", value);
    }
    Ok(info)
}

fn map_taxi_node_info(state: &mut LuaState, node: &TaxiMapNode) -> LuaResult<Val> {
    let position = super::c_map::create_world_position_vector(state, node.x, node.y)?;
    let info = create_table_with_capacity(state, 7);
    set_node_identity_fields(state, info, node, position);
    let atlas_name = create_string(state, &node.atlas_name);
    table_set_static(state, info, "atlasName", atlas_name);
    table_set_static(state, info, "faction", Val::Num(f64::from(node.faction)));
    table_set_static(state, info, "isUndiscovered", Val::Bool(node.undiscovered));
    Ok(info)
}

fn set_node_identity_fields(state: &mut LuaState, info: Val, node: &TaxiMapNode, position: Val) {
    let name = create_string(state, &node.name);
    let texture_kit = create_string(state, &node.texture_kit);
    table_set_static(state, info, "nodeID", Val::Num(f64::from(node.node_id)));
    table_set_static(state, info, "position", position);
    table_set_static(state, info, "name", name);
    table_set_static(state, info, "textureKit", texture_kit);
}
