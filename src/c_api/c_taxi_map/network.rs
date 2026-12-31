//! The flight masters of the client's own `TaxiNodes` and `TaxiPath` rows
//! (`data/taxi_network`, `tools/gen_taxi_network.py`).
//!
//! INFERRED: every node of the player's faction on the taxi map is known; slots follow the
//! node ID; the route has the lowest total fare, then the fewest hops; the fare is the sum
//! of the hop costs without a discount.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::str::FromStr;

use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

use super::{TaxiMapNode, WorldMapProjection, open_taxi_interaction};
use crate::c_api::c_map::taxi_map_position;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;

#[cfg(feature = "client-mists")]
const NETWORK: &str = include_str!("../../../data/taxi_network/mists.tsv");
#[cfg(not(feature = "client-mists"))]
const NETWORK: &str = include_str!("../../../data/taxi_network/era.tsv");

/// `Enum.UIMapSystem.Taxi`.
const TAXI_MAP_SYSTEM: i32 = 1;
/// `TaxiNodes.Flags` bits.
const ALLIANCE: u8 = 1;
const HORDE: u8 = 2;

#[derive(Clone)]
struct NetworkNode {
    id: u32,
    continent: i32,
    world: (f32, f32),
    flight_map_offset: (f64, f64),
    flags: u8,
    name: &'static str,
}

struct Hop {
    from: u32,
    to: u32,
    cost: u64,
}

/// A network node on the taxi map, y from the bottom.
struct PlacedNode {
    node: NetworkNode,
    ui_map: i32,
    x: f64,
    y: f64,
}

struct Route {
    cost: u64,
    /// Node IDs from the start to the destination.
    stops: Vec<u32>,
}

/// `A_Admin.OpenFlightMaster(nodeID)`: opens the taxi map of the flight master at a
/// `TaxiNodes` row.
pub(super) fn open_flight_master(state: &mut LuaState) -> LuaResult<u32> {
    let current = u32::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let placed = nodes_on_map_of(&sim, current).ok_or_else(|| {
            runtime_error(format!(
                "A_Admin.OpenFlightMaster: node {current} is no flight master of this faction"
            ))
        })?;
        sim.taxi_map.ui_map_id = placed[0].ui_map;
        sim.taxi_map.nodes = taxi_map_nodes(&placed, current);
    }
    open_taxi_interaction(state, TAXI_MAP_SYSTEM)?;
    Ok(0)
}

fn fields<const N: usize>(tag: &'static str) -> impl Iterator<Item = [&'static str; N]> {
    NETWORK.lines().filter_map(move |line| {
        let columns = line.strip_prefix(tag)?.strip_prefix('\t')?;
        let columns: Vec<_> = columns.split('\t').collect();
        Some(columns.try_into().expect("taxi network row"))
    })
}

fn number<T: FromStr>(text: &str) -> T {
    text.parse()
        .unwrap_or_else(|_| panic!("taxi network number: {text}"))
}

fn network_nodes() -> impl Iterator<Item = NetworkNode> {
    fields("N").map(
        |[id, continent, x, y, offset_x, offset_y, flags, name]| NetworkNode {
            id: number(id),
            continent: number(continent),
            world: (number(x), number(y)),
            flight_map_offset: (number(offset_x), number(offset_y)),
            flags: number(flags),
            name,
        },
    )
}

fn network_hops() -> impl Iterator<Item = Hop> {
    fields("P").map(|[from, to, cost]| Hop {
        from: number(from),
        to: number(to),
        cost: number(cost),
    })
}

/// The nodes of the player's faction on the taxi map of `current`, in ID order.
fn nodes_on_map_of(sim: &SimState, current: u32) -> Option<Vec<PlacedNode>> {
    let faction = if sim.player.is_horde() {
        HORDE
    } else {
        ALLIANCE
    };
    let mut placed: Vec<_> = network_nodes()
        .filter(|node| node.flags & faction != 0)
        .filter_map(|node| place(sim, node))
        .collect();
    let ui_map = placed.iter().find(|entry| entry.node.id == current)?.ui_map;
    placed.retain(|entry| entry.ui_map == ui_map);
    Some(placed)
}

fn place(sim: &SimState, node: NetworkNode) -> Option<PlacedNode> {
    let (ui_map, (x, y)) = taxi_map_position(sim, node.continent, node.world)?;
    let (offset_x, offset_y) = node.flight_map_offset;
    Some(PlacedNode {
        ui_map,
        x: f64::from(x) + offset_x,
        y: 1.0 - f64::from(y) + offset_y,
        node,
    })
}

fn taxi_map_nodes(placed: &[PlacedNode], current: u32) -> Vec<TaxiMapNode> {
    let slots: HashMap<u32, u32> = (1..)
        .zip(placed)
        .map(|(slot, entry)| (entry.node.id, slot))
        .collect();
    let hops: Vec<_> = network_hops()
        .filter(|hop| slots.contains_key(&hop.from) && slots.contains_key(&hop.to))
        .collect();
    let mut routes = cheapest_routes(&hops, current);
    placed
        .iter()
        .map(|entry| {
            let id = entry.node.id;
            taxi_map_node(entry, &slots, routes.remove(&id), id == current)
        })
        .collect()
}

fn taxi_map_node(
    entry: &PlacedNode,
    slots: &HashMap<u32, u32>,
    route: Option<Route>,
    is_current: bool,
) -> TaxiMapNode {
    const CURRENT: u8 = 0;
    const REACHABLE: u8 = 1;
    const UNREACHABLE: u8 = 2;
    let state = match route {
        _ if is_current => CURRENT,
        Some(_) => REACHABLE,
        None => UNREACHABLE,
    };
    let route = route.unwrap_or(Route {
        cost: 0,
        stops: Vec::new(),
    });
    let node = &entry.node;
    TaxiMapNode {
        map_id: entry.ui_map,
        node_id: node.id,
        name: node.name.to_owned(),
        atlas_name: String::new(),
        texture_kit: String::new(),
        faction: path_faction(node.flags),
        x: entry.x,
        y: entry.y,
        state,
        slot_index: slots[&node.id],
        undiscovered: false,
        use_special_icon: false,
        special_icon_cost_string: None,
        map_layer_transition: false,
        world_map: WorldMapProjection {
            node_flag: true,
            condition_met: true,
            result_map_id: entry.ui_map,
            status: 0,
            x_offset: 0.0,
            y_offset: 0.0,
        },
        cost: route.cost,
        routes: route
            .stops
            .windows(2)
            .map(|hop| (slots[&hop[0]], slots[&hop[1]]))
            .collect(),
    }
}

/// `Enum.FlightPathFaction`.
fn path_faction(flags: u8) -> u8 {
    match flags & (ALLIANCE | HORDE) {
        HORDE => 1,
        ALLIANCE => 2,
        _ => 0,
    }
}

/// The route to each node that can be reached from `start`, `start` itself excluded.
fn cheapest_routes(hops: &[Hop], start: u32) -> HashMap<u32, Route> {
    let mut routes = HashMap::new();
    let mut open = BinaryHeap::from([Reverse((0, 1, vec![start]))]);
    while let Some(Reverse((cost, length, stops))) = open.pop() {
        let last = stops[length - 1];
        if routes.contains_key(&last) {
            continue;
        }
        for hop in hops.iter().filter(|hop| hop.from == last) {
            let mut next = stops.clone();
            next.push(hop.to);
            open.push(Reverse((cost + hop.cost, length + 1, next)));
        }
        routes.insert(last, Route { cost, stops });
    }
    routes.remove(&start);
    routes
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hop(from: u32, to: u32, cost: u64) -> Hop {
        Hop { from, to, cost }
    }

    #[test]
    fn route_has_the_lowest_fare_then_the_fewest_hops() {
        let hops = [
            hop(1, 2, 50),
            hop(2, 3, 60),
            hop(1, 3, 200),
            hop(3, 4, 10),
            hop(1, 5, 120),
            hop(5, 4, 0),
            hop(6, 1, 5),
        ];
        let routes = cheapest_routes(&hops, 1);
        assert_eq!((routes[&3].cost, &routes[&3].stops), (110, &vec![1, 2, 3]));
        assert_eq!((routes[&4].cost, &routes[&4].stops), (120, &vec![1, 5, 4]));
        assert!(!routes.contains_key(&6) && !routes.contains_key(&1));
    }
}
