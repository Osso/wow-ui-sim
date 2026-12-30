//! Garrison work orders: the landing page, the work-order NPC and what an order costs.
//!
//! Contract: `docs/specs/garrison-state.md`. The simulated server keeps the placed orders; the
//! landing page shows the copy of its last request, as in the game.

use super::c_player_interaction_manager::{SHIPMENT_CRAFTER_INTERACTION, clear_interaction_type};
use super::garrison_catalogue;
use super::helpers::{ensure_namespace, set_table_array};
use super::item_spell::{ChangedSlots, item_link_for_id, publish_changes};
use super::number_argument::{NumberKind, read_usage_number};
use crate::global_strings::get_global_string;
use crate::lua_api::game_data::is_horde_race;
use crate::lua_api::globals::real::merchant_purchases::{
    Cost, affordable, bag_item_count, pay_costs,
};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, create_table};
use crate::lua_api::state::SimState;
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use crate::server_time::server_time_seconds;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_data::garrison_shipments::{Container, CurrencyCost, Order, Reagent};

#[derive(Clone, Debug, Default)]
pub struct GarrisonShipments {
    /// The orders of the simulated server, in the order in which they were placed.
    placed: Vec<PlacedOrder>,
    /// What the client knows of them since the last landing-page request.
    landing: Vec<LandingRow>,
    npc: Option<ShipmentNpc>,
}

#[derive(Clone, Copy, Debug)]
struct PlacedOrder {
    order_id: u32,
    container_id: u32,
    start: i64,
    seconds: u32,
}

impl PlacedOrder {
    fn end(&self) -> i64 {
        self.start + i64::from(self.seconds)
    }
}

#[derive(Clone, Copy, Debug)]
struct LandingRow {
    /// The order that runs, or the last one when all are ready.
    current: PlacedOrder,
    ready: usize,
    total: usize,
    capacity: u32,
}

#[derive(Clone, Copy, Debug)]
struct ShipmentNpc {
    order_id: u32,
    plot_id: u32,
}

impl GarrisonShipments {
    fn of_container(&self, container_id: u32) -> impl Iterator<Item = &PlacedOrder> {
        self.placed
            .iter()
            .filter(move |order| order.container_id == container_id)
    }

    /// INFERRED: the orders of one container run one after the other.
    fn place(&mut self, order_id: u32, order: &Order, now: i64) {
        let last_end = self.of_container(order.container_id).last();
        let start = last_end.map_or(now, |last| last.end().max(now));
        self.placed.push(PlacedOrder {
            order_id,
            container_id: order.container_id,
            start,
            seconds: order.seconds,
        });
    }

    fn landing_row(&self, container_id: u32, capacity: u32, now: i64) -> Option<LandingRow> {
        let last = *self.of_container(container_id).last()?;
        let running = self
            .of_container(container_id)
            .find(|order| order.end() > now);
        Some(LandingRow {
            current: running.copied().unwrap_or(last),
            ready: self
                .of_container(container_id)
                .filter(|order| order.end() <= now)
                .count(),
            total: self.of_container(container_id).count(),
            capacity,
        })
    }

    fn landing_containers(&self) -> Vec<u32> {
        let mut containers = Vec::new();
        for order in &self.placed {
            if !containers.contains(&order.container_id) {
                containers.push(order.container_id);
            }
        }
        containers
    }
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_Garrison")?;
    for (name, function) in [
        (
            "GetLandingPageShipmentInfo",
            landing_info as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        (
            "GetLandingPageShipmentInfoByContainerID",
            landing_info_by_container,
        ),
        ("GetLandingPageShipmentCount", landing_count),
        ("GetFollowerShipments", follower_shipments),
        ("GetLooseShipments", loose_shipments),
        ("RequestLandingPageShipmentInfo", request_landing_info),
        ("GetNumPendingShipments", pending_count),
        ("GetPendingShipmentInfo", pending_info),
        ("GetShipmentContainerInfo", container_info),
        ("GetShipmentItemInfo", item_info),
        ("GetNumShipmentReagents", reagent_count),
        ("GetShipmentReagentInfo", reagent_info),
        ("GetShipmentReagentItemLink", reagent_link),
        ("GetNumShipmentCurrencies", currency_count),
        ("GetShipmentReagentCurrencyInfo", currency_info),
        ("IsOnShipmentQuestForNPC", is_on_shipment_quest),
        ("RequestShipmentInfo", request_info),
        ("RequestShipmentCreation", request_creation),
        ("CloseTradeskillCrafter", close_crafter),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("OpenGarrisonShipments", open_crafter)?
        .set_function("AddGarrisonShipment", add_shipment)?
        .set_function("CollectGarrisonShipments", collect_shipments)
}

fn now() -> i64 {
    server_time_seconds() as i64
}

fn required_id(state: &LuaState, usage: &str) -> LuaResult<u32> {
    read_usage_number(state, 1, NumberKind::Int32, usage).map(|id| id as u32)
}

/// The entry that a one-based Lua index selects.
fn at_index<T>(mut entries: impl Iterator<Item = T>, index: u32) -> Option<T> {
    entries.nth(index.checked_sub(1)? as usize)
}

// The catalogue. Forever has no rows.

fn find_order(id: u32) -> Option<&'static Order> {
    garrison_catalogue::shipments()?.orders.get(&id)
}

fn find_container(id: u32) -> Option<&'static Container> {
    garrison_catalogue::shipments()?.containers.get(&id)
}

fn reagents(order: &Order) -> impl Iterator<Item = &'static Reagent> {
    let spell = order.spell_id;
    let rows = garrison_catalogue::shipments().map(|rows| rows.reagents.iter());
    rows.into_iter()
        .flatten()
        .filter(move |row| row.spell_id == spell)
}

fn currencies(order: &Order) -> impl Iterator<Item = &'static CurrencyCost> {
    let spell = order.spell_id;
    let rows = garrison_catalogue::shipments().map(|rows| rows.currencies.iter());
    rows.into_iter()
        .flatten()
        .filter(move |row| row.spell_id == spell)
}

fn order_costs(order: &Order) -> Vec<Cost> {
    let items = reagents(order).map(|row| Cost::Item(row.item_id, row.count));
    let currencies = currencies(order).map(|row| Cost::Currency(row.currency_id, row.count));
    items.chain(currencies).collect()
}

/// INFERRED: the number of orders in the building text ("up to 14 work orders") takes the place
/// of the capacity of the container.
fn capacity(sim: &SimState, container: &Container) -> u32 {
    let owned = sim.garrison_landing_page.owned_building_ids();
    let from_buildings = owned
        .filter_map(garrison_catalogue::building)
        .filter(|building| building.building_type == container.building_type)
        .map(|building| building.order_capacity);
    container
        .base_capacity
        .max(from_buildings.max().unwrap_or(0))
}

/// The container of a building type that the faction of the player uses.
fn container_of_building(sim: &SimState, building_type: u32, garrison_type: u32) -> Option<u32> {
    let faction = i32::from(!is_horde_race(sim.player.race_index));
    let of_faction = |wanted: i32| {
        let mut rows = garrison_catalogue::shipments()?.containers.iter();
        rows.find(|(_, row)| {
            (row.building_type, row.garrison_type, row.faction)
                == (building_type, garrison_type, wanted)
        })
        .map(|(id, _)| *id)
    };
    of_faction(faction).or_else(|| of_faction(-1))
}

// What an order gives.

#[derive(Default)]
struct Reward {
    name: Option<String>,
    icon: Option<u32>,
    quality: Option<u32>,
    item_id: Option<u32>,
    follower_id: Option<u32>,
}

fn nonzero(value: u32) -> Option<u32> {
    (value != 0).then_some(value)
}

fn reward(sim: &SimState, order: &Order) -> Reward {
    let ids = Reward {
        item_id: nonzero(order.shown_item_id),
        follower_id: nonzero(order.follower_id),
        ..Reward::default()
    };
    match sim.item_info(order.shown_item_id) {
        Some(item) => Reward {
            name: Some(item.name.to_string()),
            icon: nonzero(item.icon_file_data_id),
            quality: Some(u32::from(item.quality)),
            ..ids
        },
        None => ids,
    }
}

fn push_number(state: &mut LuaState, value: impl Into<f64>) {
    state.push(Val::Num(value.into()));
}

fn push_optional_number(state: &mut LuaState, value: Option<u32>) {
    state.push(value.map_or(Val::Nil, |value| Val::Num(f64::from(value))));
}

fn push_optional_text(state: &mut LuaState, text: Option<&str>) {
    let value = text.map_or(Val::Nil, |text| create_string(state, text));
    state.push(value);
}

fn push_reward(state: &mut LuaState, reward: &Reward) -> u32 {
    push_optional_text(state, reward.name.as_deref());
    push_optional_number(state, reward.icon);
    push_optional_number(state, reward.quality);
    push_optional_number(state, reward.item_id);
    push_optional_number(state, reward.follower_id);
    5
}

/// A duration as the garrison shows it: at most two units, the smaller one only when it counts.
fn duration_text(seconds: i64) -> String {
    let (minutes, hours, days) = (seconds / 60, seconds / 3600, seconds / 86_400);
    let (name, first, second) = match (days, hours % 24, minutes % 60) {
        (0, 0, 0) => ("GARRISON_DURATION_SECONDS", seconds, 0),
        (0, 0, minutes) => ("GARRISON_DURATION_MINUTES", minutes, 0),
        (0, hours, 0) => ("GARRISON_DURATION_HOURS", hours, 0),
        (0, hours, minutes) => ("GARRISON_DURATION_HOURS_MINUTES", hours, minutes),
        (days, 0, _) => ("GARRISON_DURATION_DAYS", days, 0),
        (days, hours, _) => ("GARRISON_DURATION_DAYS_HOURS", days, hours),
    };
    get_global_string(name)
        .unwrap_or_default()
        .replacen("%d", &first.to_string(), 1)
        .replacen("%d", &second.to_string(), 1)
}

// The landing page.

fn request_landing_info(state: &mut LuaState) -> LuaResult<u32> {
    let now = now();
    {
        let mut sim = borrow_state_mut(state)?;
        let shipments = &sim.garrison_shipments;
        let rows = shipments
            .landing_containers()
            .into_iter()
            .filter_map(|id| shipments.landing_row(id, capacity(&sim, find_container(id)?), now));
        let rows = rows.collect();
        sim.garrison_shipments.landing = rows;
    }
    dispatch_event_now(state, "GARRISON_LANDINGPAGE_SHIPMENTS", &[])?;
    Ok(0)
}

fn landing_row_of(sim: &SimState, container_id: u32) -> Option<LandingRow> {
    let rows = &sim.garrison_shipments.landing;
    rows.iter()
        .find(|row| row.current.container_id == container_id)
        .copied()
}

/// Results 4 to 13 of both landing-page reads.
fn push_landing_row(state: &mut LuaState, row: &LandingRow) -> LuaResult<u32> {
    push_number(state, row.ready as f64);
    push_number(state, row.total as f64);
    push_number(state, row.current.start as f64);
    push_number(state, row.current.seconds);
    let left = row.current.end() - now();
    let left = (left > 0).then(|| duration_text(left));
    push_optional_text(state, left.as_deref());
    let Some(order) = find_order(row.current.order_id) else {
        return Ok(5);
    };
    let reward = reward(&*borrow_state(state)?, order);
    Ok(5 + push_reward(state, &reward))
}

fn landing_info(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetLandingPageShipmentInfo(buildingID)";
    let Some(building) = garrison_catalogue::building(required_id(state, usage)?) else {
        return Ok(0);
    };
    let (horde, capacity, row) = {
        let sim = borrow_state(state)?;
        let id = container_of_building(&sim, building.building_type, building.garrison_type);
        let Some((id, container)) = id.and_then(|id| Some((id, find_container(id)?))) else {
            return Ok(0);
        };
        let horde = is_horde_race(sim.player.race_index);
        (horde, capacity(&sim, container), landing_row_of(&sim, id))
    };
    push_optional_text(state, Some(building.name(horde)));
    push_optional_number(state, nonzero(building.icon));
    push_number(state, capacity);
    match row {
        Some(row) => Ok(3 + push_landing_row(state, &row)?),
        None => Ok(3),
    }
}

/// Name, picture and capacity of a row without a building.
fn loose_display(sim: &SimState, row: &LandingRow) -> Option<(String, u32, u32)> {
    let order = find_order(row.current.order_id)?;
    if order.follower_id != 0 {
        let horde = is_horde_race(sim.player.race_index);
        let side = garrison_catalogue::follower_side(order.follower_id, horde)?;
        return Some((side.name.clone(), side.icon, 1));
    }
    let item = sim.item_info(order.shown_item_id)?;
    Some((item.name.to_string(), item.icon_file_data_id, row.capacity))
}

fn landing_info_by_container(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetLandingPageShipmentInfoByContainerID(shipmentContainerID)";
    let container_id = required_id(state, usage)?;
    let found = {
        let sim = borrow_state(state)?;
        landing_row_of(&sim, container_id).and_then(|row| Some((row, loose_display(&sim, &row)?)))
    };
    let Some((row, (name, icon, capacity))) = found else {
        return Ok(0);
    };
    push_optional_text(state, Some(&name));
    push_number(state, icon);
    push_number(state, capacity);
    Ok(3 + push_landing_row(state, &row)?)
}

fn landing_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.garrison_shipments.landing.len();
    push_number(state, count as f64);
    Ok(1)
}

fn follower_shipments(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetFollowerShipments(garrTypeID)";
    let garrison_type = required_id(state, usage)?;
    push_containers(state, garrison_type, |_, order| order.follower_id != 0)
}

fn loose_shipments(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetLooseShipments(garrTypeID)";
    let garrison_type = required_id(state, usage)?;
    push_containers(state, garrison_type, |container, order| {
        container.building_type == 0 && order.follower_id == 0
    })
}

/// The containers of the landing page that `wanted` accepts; no result for an unknown type.
fn push_containers(
    state: &mut LuaState,
    garrison_type: u32,
    wanted: fn(&Container, &Order) -> bool,
) -> LuaResult<u32> {
    if !garrison_catalogue::is_garrison_type(garrison_type) {
        return Ok(0);
    }
    let rows = borrow_state(state)?.garrison_shipments.landing.clone();
    let ids = rows.iter().filter_map(|row| {
        let container = find_container(row.current.container_id)?;
        let order = find_order(row.current.order_id)?;
        let shown = container.garrison_type == garrison_type && wanted(container, order);
        shown.then_some(row.current.container_id)
    });
    let result = create_table(state);
    for (index, id) in ids.enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    state.push(result);
    Ok(1)
}

// The work-order NPC.

fn active_npc(sim: &SimState) -> Option<(ShipmentNpc, &'static Order)> {
    let is_open = sim
        .active_player_interactions
        .contains(&SHIPMENT_CRAFTER_INTERACTION);
    let npc = sim.garrison_shipments.npc.filter(|_| is_open)?;
    Some((npc, find_order(npc.order_id)?))
}

fn current_order(state: &LuaState) -> LuaResult<Option<&'static Order>> {
    Ok(active_npc(&*borrow_state(state)?).map(|(_, order)| order))
}

/// The orders of the open container that the player has not collected.
fn pending(state: &LuaState) -> LuaResult<Option<Vec<PlacedOrder>>> {
    let sim = borrow_state(state)?;
    Ok(active_npc(&sim).map(|(_, order)| {
        sim.garrison_shipments
            .of_container(order.container_id)
            .copied()
            .collect()
    }))
}

fn pending_count(state: &mut LuaState) -> LuaResult<u32> {
    let Some(orders) = pending(state)? else {
        return Ok(0);
    };
    push_number(state, orders.len() as f64);
    Ok(1)
}

fn pending_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = required_id(state, "Usage: C_Garrison.GetPendingShipmentInfo(index)")?;
    let placed = pending(state)?.and_then(|orders| at_index(orders.into_iter(), index));
    let Some(placed) = placed else {
        return Ok(0);
    };
    let Some(order) = find_order(placed.order_id) else {
        return Ok(0);
    };
    let reward = reward(&*borrow_state(state)?, order);
    push_reward(state, &reward);
    // The meaning of this stored number is UNKNOWN (answer 523-D); no stock file reads it.
    push_number(state, 0);
    push_number(state, (placed.end() - now()).max(0) as f64);
    Ok(7)
}

fn container_info(state: &mut LuaState) -> LuaResult<u32> {
    let container = current_order(state)?.and_then(|order| find_container(order.container_id));
    push_optional_text(state, container.map(|row| row.pending_text.as_str()));
    push_optional_text(state, container.map(|row| row.description.as_str()));
    Ok(2)
}

fn item_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(order) = current_order(state)? else {
        return Ok(0);
    };
    let reward = reward(&*borrow_state(state)?, order);
    push_reward(state, &reward);
    push_number(state, order.seconds);
    Ok(6)
}

fn reagent_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = current_order(state)?.map_or(0, |order| reagents(order).count());
    push_number(state, count as f64);
    Ok(1)
}

fn currency_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = current_order(state)?.map_or(0, |order| currencies(order).count());
    push_number(state, count as f64);
    Ok(1)
}

fn reagent_info(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetShipmentReagentInfo(reagentIndex)";
    let index = required_id(state, usage)?;
    let Some(order) = current_order(state)? else {
        return Ok(0);
    };
    let Some(reagent) = at_index(reagents(order), index) else {
        (0..6).for_each(|_| state.push(Val::Nil));
        return Ok(6);
    };
    let (item, quantity) = {
        let sim = borrow_state(state)?;
        let quantity = bag_item_count(&sim, reagent.item_id);
        (sim.item_info(reagent.item_id), quantity)
    };
    push_optional_text(state, item.map(|item| item.name));
    push_optional_number(state, item.and_then(|item| nonzero(item.icon_file_data_id)));
    push_optional_number(state, item.map(|item| u32::from(item.quality)));
    push_number(state, reagent.count);
    push_number(state, quantity as f64);
    push_number(state, reagent.item_id);
    Ok(6)
}

fn reagent_link(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetShipmentReagentItemLink(reagentIndex)";
    let index = required_id(state, usage)?;
    let Some(order) = current_order(state)? else {
        return Ok(0);
    };
    let link = match at_index(reagents(order), index) {
        Some(reagent) => item_link_for_id(&*borrow_state(state)?, reagent.item_id),
        None => None,
    };
    push_optional_text(state, link.as_deref());
    Ok(1)
}

fn currency_info(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.GetShipmentReagentCurrencyInfo(currencyIndex)";
    let index = required_id(state, usage)?;
    let Some(order) = current_order(state)? else {
        return Ok(0);
    };
    let cost = at_index(currencies(order), index);
    push_optional_number(state, cost.map(|cost| cost.currency_id));
    push_optional_number(state, cost.map(|cost| cost.count));
    Ok(2)
}

/// INFERRED: no order of the simulated server belongs to a quest. The native rule is UNKNOWN
/// (answer 523-D), and the client tables name no quest.
fn is_on_shipment_quest(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn close_crafter(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, SHIPMENT_CRAFTER_INTERACTION)?;
    Ok(0)
}

/// Requests of the client. The simulated server answers at once.
fn request_info(state: &mut LuaState) -> LuaResult<u32> {
    let answer = {
        let sim = borrow_state(state)?;
        active_npc(&sim).map(|(npc, order)| {
            let count = sim.garrison_shipments.of_container(order.container_id);
            let limit = order_limit(&sim, order);
            (
                count.count() as f64,
                f64::from(limit),
                f64::from(npc.plot_id),
            )
        })
    };
    if let Some((count, limit, plot)) = answer {
        // Success, orders, limit, followers that the player owns already (INFERRED: none), plot.
        let args = [1.0, count, limit, 0.0, plot].map(Val::Num);
        dispatch_event_now(state, "SHIPMENT_CRAFTER_INFO", &args)?;
    }
    Ok(0)
}

fn order_limit(sim: &SimState, order: &Order) -> u32 {
    let capacity = find_container(order.container_id).map_or(0, |row| capacity(sim, row));
    match order.max_orders {
        0 => capacity,
        most => capacity.min(most),
    }
}

fn request_creation(state: &mut LuaState) -> LuaResult<u32> {
    let count = Option::<f64>::from_stack(state, 1).ok().flatten();
    let count = count.unwrap_or(1.0) as u32;
    let active = active_npc(&*borrow_state(state)?);
    let Some((npc, order)) = active.filter(|_| count > 0) else {
        return Ok(0);
    };
    let costs = order_costs(order);
    let Some(changed) = place_orders(state, npc, order, &costs, count)? else {
        return Ok(0);
    };
    if costs.iter().any(|cost| matches!(cost, Cost::Currency(..))) {
        dispatch_event_now(state, "CURRENCY_DISPLAY_UPDATE", &[])?;
    }
    publish_changes(state, changed)?;
    let has_follower = Val::Bool(order.follower_id != 0);
    dispatch_event_now(state, "SHIPMENT_UPDATE", &[Val::Bool(true), has_follower])?;
    Ok(0)
}

/// Pays for `count` orders and places them, or changes nothing. Returns the changed bags.
fn place_orders(
    state: &mut LuaState,
    npc: ShipmentNpc,
    order: &Order,
    costs: &[Cost],
    count: u32,
) -> LuaResult<Option<ChangedSlots>> {
    let now = now();
    let mut sim = borrow_state_mut(state)?;
    let shipments = &sim.garrison_shipments;
    let placed = shipments.of_container(order.container_id).count() as u32;
    let free = order_limit(&sim, order).saturating_sub(placed);
    if count > free || !affordable(&sim, 0, costs, u64::from(count)) {
        return Ok(None);
    }
    let bags = pay_costs(&mut sim, costs, count);
    for _ in 0..count {
        sim.garrison_shipments.place(npc.order_id, order, now);
    }
    Ok(Some(ChangedSlots {
        bags,
        ..ChangedSlots::default()
    }))
}

// The simulated server.

fn admin_order(state: &LuaState) -> LuaResult<(u32, &'static Order)> {
    let id = u32::from_stack(state, 1)?;
    let order = find_order(id);
    order
        .map(|order| (id, order))
        .ok_or_else(|| runtime_error(format!("no work order {id}")))
}

/// `A_Admin.OpenGarrisonShipments(orderID, plotInstanceID)`
fn open_crafter(state: &mut LuaState) -> LuaResult<u32> {
    let (order_id, order) = admin_order(state)?;
    let plot_id = u32::from_stack(state, 2)?;
    {
        let mut sim = borrow_state_mut(state)?;
        sim.garrison_shipments.npc = Some(ShipmentNpc { order_id, plot_id });
        sim.active_player_interactions
            .insert(SHIPMENT_CRAFTER_INTERACTION);
    }
    let container = Val::Num(f64::from(order.container_id));
    dispatch_event_now(state, "SHIPMENT_CRAFTER_OPENED", &[container])?;
    request_info(state)
}

/// `A_Admin.AddGarrisonShipment(orderID [, startTime])`
fn add_shipment(state: &mut LuaState) -> LuaResult<u32> {
    let (order_id, order) = admin_order(state)?;
    let start = Option::<f64>::from_stack(state, 2)?.map_or_else(now, |time| time as i64);
    let mut sim = borrow_state_mut(state)?;
    sim.garrison_shipments.place(order_id, order, start);
    Ok(0)
}

/// `A_Admin.CollectGarrisonShipments(containerID)`: the player takes the orders that are ready.
fn collect_shipments(state: &mut LuaState) -> LuaResult<u32> {
    let container_id = u32::from_stack(state, 1)?;
    let now = now();
    borrow_state_mut(state)?
        .garrison_shipments
        .placed
        .retain(|order| order.container_id != container_id || order.end() > now);
    dispatch_event_now(state, "GARRISON_SHIPMENT_RECEIVED", &[])?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::duration_text;

    #[test]
    fn a_duration_has_at_most_two_units() {
        let texts = [59, 60, 3_600, 5_400, 86_400, 90_000].map(duration_text);
        let day = "1 |4day:days;";
        let expected = ["59 sec", "1 min", "1 hr", "1 hr 30 min", day];
        assert_eq!(texts[..5], expected);
        assert_eq!(texts[5], format!("{day} 1 hr"));
    }
}
