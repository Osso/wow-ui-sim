//! The flight masters of the client's own `TaxiNodes` and `TaxiPath` rows
//! (`data/blizzard/taxi_network`, `tools/gen_taxi_network.py`).
//!
//! VERIFIED on Mists (answer 653), INFERRED for Era and Anniversary: slots follow the node
//! ID; a direct path comes before the shortest total length over learned nodes; the fare is
//! the sum of the hop costs. INFERRED: a node of the other faction is not on the map; a
//! node is learned if the caller does not say otherwise; no reputation discount.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};
use std::str::FromStr;

use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

use super::flight::{Flight, Stop};
use super::{TaxiMapNode, WorldMapProjection, open_taxi_interaction};
use crate::c_api::c_map::{WorldPlace, taxi_map_position};
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, stack_val};

#[cfg(feature = "client-mists")]
const NETWORK: &str = include_str!("../../../../../data/blizzard/taxi_network/mists.tsv");
#[cfg(not(feature = "client-mists"))]
const NETWORK: &str = include_str!("../../../../../data/blizzard/taxi_network/era.tsv");

/// `Enum.UIMapSystem.Taxi`.
const TAXI_MAP_SYSTEM: i32 = 1;
/// `TaxiNodes.Flags` bits.
const ALLIANCE: u8 = 1;
const HORDE: u8 = 2;

#[derive(Clone)]
struct NetworkNode {
    id: u32,
    place: WorldPlace,
    flags: u8,
    name: &'static str,
}

struct Hop {
    from: u32,
    to: u32,
    cost: u64,
    /// Yards.
    length: u64,
}

/// A network node on the taxi map, y from the top.
struct PlacedNode {
    node: NetworkNode,
    ui_map: i32,
    x: f64,
    y: f64,
}

struct Route {
    cost: u64,
    /// The node IDs from the start to the destination, with the yards from the start.
    stops: Vec<(u32, u64)>,
}

/// `A_Admin.OpenFlightMaster(nodeID, unlearnedNodeIDs)`: opens the taxi map of the flight
/// master at a `TaxiNodes` row. The optional array has the nodes the player does not know.
pub(super) fn open_flight_master(state: &mut LuaState) -> LuaResult<u32> {
    let current = u32::from_stack(state, 1)?;
    let unlearned = read_node_ids(state, 2)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let placed = nodes_on_map_of(&sim, current).ok_or_else(|| {
            runtime_error(format!(
                "A_Admin.OpenFlightMaster: node {current} is no flight master of this faction"
            ))
        })?;
        sim.taxi_map.ui_map_id = placed[0].ui_map;
        sim.taxi_map.nodes = taxi_map_nodes(&placed, current, &unlearned);
    }
    open_taxi_interaction(state, TAXI_MAP_SYSTEM)?;
    Ok(0)
}

fn read_node_ids(state: &LuaState, position: i32) -> LuaResult<HashSet<u32>> {
    let invalid = || runtime_error("A_Admin.OpenFlightMaster: expected an array of node IDs");
    let table = match stack_val(state, position) {
        Val::Nil => return Ok(HashSet::new()),
        Val::Table(table) => state.gc.tables.get(table).ok_or_else(invalid)?,
        _ => return Err(invalid()),
    };
    let ids = table.array_slice().iter().map(|value| match value {
        Val::Num(id) => Ok(*id as u32),
        _ => Err(invalid()),
    });
    ids.collect()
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
    fields("N").map(|[id, continent, x, y, flags, area, name]| NetworkNode {
        id: number(id),
        place: WorldPlace {
            continent: number(continent),
            world: (number(x), number(y)),
            area: number(area),
        },
        flags: number(flags),
        name,
    })
}

fn network_hops() -> impl Iterator<Item = Hop> {
    fields("P").map(|[from, to, cost, length]| Hop {
        from: number(from),
        to: number(to),
        cost: number(cost),
        length: number(length),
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
    let (ui_map, (x, y)) = taxi_map_position(sim, node.place.continent, node.place.world)?;
    Some(PlacedNode {
        ui_map,
        x: f64::from(x),
        y: f64::from(y),
        node,
    })
}

fn taxi_map_nodes(
    placed: &[PlacedNode],
    current: u32,
    unlearned: &HashSet<u32>,
) -> Vec<TaxiMapNode> {
    let slots: HashMap<u32, u32> = (1..)
        .zip(placed)
        .map(|(slot, entry)| (entry.node.id, slot))
        .collect();
    let is_usable = |id: &u32| *id == current || slots.contains_key(id) && !unlearned.contains(id);
    let hops: Vec<_> = network_hops()
        .filter(|hop| is_usable(&hop.from) && is_usable(&hop.to))
        .collect();
    let mut routes = flight_routes(&hops, current);
    let places: HashMap<u32, WorldPlace> = placed
        .iter()
        .map(|entry| (entry.node.id, entry.node.place))
        .collect();
    placed
        .iter()
        .map(|entry| {
            let id = entry.node.id;
            let route = routes.remove(&id);
            TaxiMapNode {
                undiscovered: !is_usable(&id),
                flight: route.as_ref().map(|route| flight_along(route, &places)),
                ..taxi_map_node(entry, &slots, route, id == current)
            }
        })
        .collect()
}

fn flight_along(route: &Route, places: &HashMap<u32, WorldPlace>) -> Flight {
    let stops = route.stops[1..].iter();
    Flight {
        stops: stops
            .map(|(id, yards)| Stop {
                yards: *yards,
                place: places[id],
            })
            .collect(),
    }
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
            .map(|hop| (slots[&hop[0].0], slots[&hop[1].0]))
            .collect(),
        flight: None,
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

/// The route to each node that can be reached from `start`: the direct path, else the
/// shortest route.
fn flight_routes(hops: &[Hop], start: u32) -> HashMap<u32, Route> {
    let mut routes = shortest_routes(hops, start);
    for hop in hops.iter().filter(|hop| hop.from == start) {
        let direct = Route {
            cost: hop.cost,
            stops: vec![(start, 0), (hop.to, hop.length)],
        };
        routes.insert(hop.to, direct);
    }
    routes
}

fn shortest_routes(hops: &[Hop], start: u32) -> HashMap<u32, Route> {
    let mut routes = HashMap::new();
    let mut open = BinaryHeap::from([Reverse((0, vec![(start, 0)], 0))]);
    while let Some(Reverse((length, stops, cost))) = open.pop() {
        let (last, _) = stops[stops.len() - 1];
        if routes.contains_key(&last) {
            continue;
        }
        for hop in hops.iter().filter(|hop| hop.from == last) {
            let mut next = stops.clone();
            let length = length + hop.length;
            next.push((hop.to, length));
            open.push(Reverse((length, next, cost + hop.cost)));
        }
        routes.insert(last, Route { cost, stops });
    }
    routes.remove(&start);
    routes
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn landing_moves_the_player_to_a_map_of_the_zone_of_each_node() {
        for node in network_nodes() {
            let mut sim = SimState::default();
            sim.quest_log_selected_map_id = None;
            let start = player_place(&sim);
            crate::c_api::c_map::move_player(&mut sim, &node.place);
            let zone = crate::areas::place(node.place.area).expect(node.name);
            assert_eq!(sim.world.zone_id, zone.zone_id, "{}", node.name);
            assert_ne!(player_place(&sim), start, "{}", node.name);
        }
    }

    #[cfg(client_map_tables)]
    fn player_place(sim: &SimState) -> (f64, f64) {
        sim.player_world_position.world
    }

    #[cfg(not(client_map_tables))]
    fn player_place(sim: &SimState) -> (f64, f64) {
        sim.player_map_position
    }

    fn hop(from: u32, to: u32, cost: u64, length: u64) -> Hop {
        Hop {
            from,
            to,
            cost,
            length,
        }
    }

    #[test]
    fn route_is_direct_or_the_shortest() {
        let hops = [
            hop(1, 2, 50, 10),
            hop(2, 3, 60, 10),
            hop(1, 3, 200, 90),
            hop(3, 4, 10, 40),
            hop(1, 5, 500, 20),
            hop(5, 4, 5, 20),
            hop(6, 1, 5, 1),
        ];
        let routes = flight_routes(&hops, 1);
        assert_eq!(routes[&3].cost, 200);
        assert_eq!(routes[&3].stops, [(1, 0), (3, 90)]);
        assert_eq!(routes[&4].cost, 505);
        assert_eq!(routes[&4].stops, [(1, 0), (5, 20), (4, 40)]);
        assert!(!routes.contains_key(&6) && !routes.contains_key(&1));
    }
}
