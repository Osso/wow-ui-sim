//! Mists reforging: part of one secondary stat moves to a stat the item lacks.
//! The stats of an item are supplied; the reforge rows are `ItemReforge`
//! 5.5.4.70268 (`docs/specs/mists-reforging.md`). Clients name a reforge by its
//! 0-based option index; the model stores the row ID.

use std::collections::HashMap;

use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, RustFn, Val, runtime_error};

use super::item_location::ItemSlot;
use super::item_spell::item_equip::{ensure_identity, find_identity_slot};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::global_colors::global_value;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, table_set_num,
};
use crate::lua_api::state::{CursorInfo, CursorItemOrigin, SimState};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};

/// Reforgeable stats and their global name strings, in `ItemReforge` row order.
const STATS: [(u8, &str); 8] = [
    (6, "ITEM_MOD_SPIRIT_SHORT"),
    (13, "ITEM_MOD_DODGE_RATING_SHORT"),
    (14, "ITEM_MOD_PARRY_RATING_SHORT"),
    (31, "ITEM_MOD_HIT_RATING_SHORT"),
    (32, "ITEM_MOD_CRIT_RATING_SHORT"),
    (36, "ITEM_MOD_HASTE_RATING_SHORT"),
    (37, "ITEM_MOD_EXPERTISE_RATING_SHORT"),
    (49, "ITEM_MOD_MASTERY_RATING_SHORT"),
];
/// Rows 113..=168 pair every stat with each of the seven others.
const FIRST_REFORGE_ID: u32 = 113;
const RESTORE_INDEX: i32 = -1;
const UNREFORGED: f64 = -1.0;
/// Copper: 1 gold, and 10 gold for an item without a vendor price.
const MINIMUM_COST: u32 = 10_000;
const COST_WITHOUT_SELL_PRICE: u32 = 100_000;

#[derive(Default)]
pub(crate) struct ReforgeState {
    /// Supplied `(stat, value)` pairs per item ID, in supply order.
    supplied: HashMap<u32, Vec<(u8, u32)>>,
    /// Reforge row per owned item identity.
    applied: HashMap<u64, u32>,
    selected: Option<u64>,
    open: bool,
}

/// The item in the reforge slot.
struct Selection {
    identity: u64,
    item_id: u32,
    stats: Vec<(u8, u32)>,
    reforge: Option<u32>,
}

/// One entry of the stat lists the vendor UI reads.
struct StatRow {
    stat: u8,
    value: u32,
    reforge_id: Option<u32>,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE != ClientProfile::Mists {
        return Ok(());
    }
    let ns = super::ensure_namespace(state, "C_Reforge")?;
    for (name, handler) in [
        ("CloseReforge", close as RustFn),
        ("SetReforgeFromCursorItem", set_from_cursor),
        ("GetReforgeItemInfo", item_info),
        ("GetReforgeItemStats", item_stats),
        ("GetSourceReforgeStats", source_stats),
        ("GetDestinationReforgeStats", destination_stats),
        ("GetReforgeOptionInfo", option_info),
        ("GetNumReforgeOptions", option_count),
        ("ReforgeItem", reforge_item),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if ACTIVE != ClientProfile::Mists {
        return Ok(builder);
    }
    builder
        .set_function("SetReforgeItemStat", supply_stat)?
        .set_function("OpenReforge", open)
}

fn supply_stat(state: &mut LuaState) -> LuaResult<u32> {
    let item_id = u32::from_stack(state, 1)?;
    let stat = u32::from_stack(state, 2)?;
    let value = u32::from_stack(state, 3)?;
    let Some(&(stat, _)) = STATS.iter().find(|row| u32::from(row.0) == stat) else {
        return Err(runtime_error("SetReforgeItemStat: not a reforgeable stat"));
    };
    let mut sim = borrow_state_mut(state)?;
    let stats = sim.reforge.supplied.entry(item_id).or_default();
    match stats.iter_mut().find(|row| row.0 == stat) {
        Some(row) => row.1 = value,
        None => stats.push((stat, value)),
    }
    Ok(0)
}

// Mists `UIParent.lua` loads and shows `Blizzard_ReforgingUI` from this event.
fn open(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.reforge.open = true;
    dispatch_event_now(state, "FORGE_MASTER_OPENED", &[])?;
    Ok(0)
}

fn close(state: &mut LuaState) -> LuaResult<u32> {
    let was_open = {
        let mut sim = borrow_state_mut(state)?;
        sim.reforge.selected = None;
        std::mem::take(&mut sim.reforge.open)
    };
    if was_open {
        dispatch_event_now(state, "FORGE_MASTER_CLOSED", &[])?;
    }
    Ok(0)
}

fn selection(sim: &SimState) -> Option<Selection> {
    let identity = sim.reforge.selected?;
    let item_id = find_identity_slot(sim, identity)?.item_id(sim)?;
    Some(Selection {
        identity,
        item_id,
        stats: sim.reforge.supplied.get(&item_id)?.clone(),
        reforge: sim.reforge.applied.get(&identity).copied(),
    })
}

fn current_selection(state: &LuaState) -> LuaResult<Option<Selection>> {
    Ok(selection(&*borrow_state(state)?))
}

// INFERRED: an empty cursor empties the slot; an item without supplied stats
// stays on the cursor.
fn set_from_cursor(state: &mut LuaState) -> LuaResult<u32> {
    let held = {
        let sim = borrow_state(state)?;
        match sim.cursor_item {
            Some(CursorInfo::Item {
                item_id, origin, ..
            }) => Some((item_id, origin)),
            Some(_) => return Ok(0),
            None => None,
        }
    };
    let Some((item_id, origin)) = held else {
        return empty_slot(state);
    };
    if !borrow_state(state)?.reforge.supplied.contains_key(&item_id) {
        return Ok(0);
    }
    let Some(slot) = return_cursor_item(state, origin)? else {
        return Ok(0);
    };
    {
        let mut sim = borrow_state_mut(state)?;
        let identity = ensure_identity(&mut sim, slot);
        sim.reforge.selected = identity;
    }
    let payload = [Val::Num(f64::from(item_id))];
    dispatch_event_now(state, "FORGE_MASTER_SET_ITEM", &payload)?;
    Ok(0)
}

fn empty_slot(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.reforge.selected = None;
    dispatch_event_now(state, "FORGE_MASTER_SET_ITEM", &[])?;
    Ok(0)
}

/// Put the cursor item back where it was picked up.
fn return_cursor_item(
    state: &mut LuaState,
    origin: CursorItemOrigin,
) -> LuaResult<Option<ItemSlot>> {
    match origin {
        CursorItemOrigin::Bag { bag, slot } => {
            if !super::container_inventory::restore_cursor_to_empty_bag_slot(state, bag, slot)? {
                return Ok(None);
            }
            crate::lua_api::globals::real::cursor_model::clear(state)?;
            Ok(Some(ItemSlot::Bag(bag, slot)))
        }
        CursorItemOrigin::Equipped { slot } => {
            let restored =
                super::container_inventory::restore_cursor_to_equipment_slot(state, slot)?;
            Ok(restored.then_some(ItemSlot::Equipment(slot)))
        }
        _ => Ok(None),
    }
}

// VERIFIED (request 92): the fee is the vendor sell price, at least 1 gold.
fn reforge_cost(sim: &SimState, item_id: u32) -> u32 {
    match sim.item_info(item_id).map_or(0, |item| item.sell_price) {
        0 => COST_WITHOUT_SELL_PRICE,
        price => price.max(MINIMUM_COST),
    }
}

fn item_info(state: &mut LuaState) -> LuaResult<u32> {
    let Some(selected) = current_selection(state)? else {
        return Ok(0);
    };
    let Some(item) = borrow_state(state)?.item_info(selected.item_id) else {
        return Ok(0);
    };
    let name = create_string(state, item.name);
    let current = selected
        .reforge
        .and_then(|id| option_index(&options(&selected), id));
    state.push(Val::Num(current.map_or(UNREFORGED, f64::from)));
    state.push(Val::Num(f64::from(selected.item_id)));
    state.push(name);
    state.push(Val::Num(f64::from(item.quality)));
    state.push(Val::Nil);
    let cost = reforge_cost(&*borrow_state(state)?, selected.item_id);
    state.push(Val::Num(f64::from(cost)));
    Ok(6)
}

fn stat_name(state: &mut LuaState, stat: u8) -> Val {
    match STATS.iter().find(|row| row.0 == stat) {
        Some(&(_, global)) => global_value(state, global),
        None => Val::Nil,
    }
}

fn push_stat_rows(state: &mut LuaState, value_key: &str, rows: &[StatRow]) -> LuaResult<u32> {
    let list = state.gc.alloc_table(Table::new());
    for (index, row) in rows.iter().enumerate() {
        let entry = create_table(state);
        let name = stat_name(state, row.stat);
        table_set(state, entry, "name", name);
        table_set(state, entry, "stat", Val::Num(f64::from(row.stat)));
        table_set(state, entry, value_key, Val::Num(f64::from(row.value)));
        if let Some(id) = row.reforge_id {
            table_set(state, entry, "reforgeID", Val::Num(f64::from(id)));
        }
        table_set_num(state, list, (index + 1) as f64, entry);
    }
    state.push(Val::Table(list));
    Ok(1)
}

/// `floor(40%)` of a stat, the multiplier of every `ItemReforge` row.
fn moved(value: u32) -> u32 {
    (u64::from(value) * 2 / 5) as u32
}

fn item_stats(state: &mut LuaState) -> LuaResult<u32> {
    let Some(selected) = current_selection(state)? else {
        return Ok(0);
    };
    let rows: Vec<StatRow> = selected
        .stats
        .iter()
        .map(|&(stat, value)| StatRow {
            stat,
            value,
            reforge_id: None,
        })
        .collect();
    push_stat_rows(state, "statValue", &rows)
}

/// Stats that can give part of their value; a reforged item offers none.
fn sources(selected: &Selection) -> Vec<StatRow> {
    if selected.reforge.is_some() {
        return Vec::new();
    }
    selected
        .stats
        .iter()
        .filter(|row| moved(row.1) > 0)
        .map(|&(stat, value)| StatRow {
            stat,
            value: moved(value),
            reforge_id: None,
        })
        .collect()
}

fn source_stats(state: &mut LuaState) -> LuaResult<u32> {
    let Some(selected) = current_selection(state)? else {
        return Ok(0);
    };
    push_stat_rows(state, "statReduction", &sources(&selected))
}

fn has_stat(stats: &[(u8, u32)], stat: u8) -> bool {
    stats.iter().any(|row| row.0 == stat)
}

fn row_id(source: usize, destination: usize) -> u32 {
    let column = destination - usize::from(destination > source);
    FIRST_REFORGE_ID + (source * (STATS.len() - 1) + column) as u32
}

fn row_stats(id: u32) -> Option<(u8, u8)> {
    let offset = id.checked_sub(FIRST_REFORGE_ID)? as usize;
    let others = STATS.len() - 1;
    let (source, column) = (offset / others, offset % others);
    let destination = column + usize::from(column >= source);
    Some((STATS.get(source)?.0, STATS.get(destination)?.0))
}

fn destinations(selected: &Selection, stat: u8, value: u32) -> Vec<StatRow> {
    let Some(source) = STATS.iter().position(|row| row.0 == stat) else {
        return Vec::new();
    };
    let options = options(selected);
    STATS
        .iter()
        .enumerate()
        .filter(|(_, row)| !has_stat(&selected.stats, row.0))
        .map(|(destination, row)| StatRow {
            stat: row.0,
            value,
            reforge_id: option_index(&options, row_id(source, destination)),
        })
        .collect()
}

fn destination_stats(state: &mut LuaState) -> LuaResult<u32> {
    let stat = u32::from_stack(state, 1)?;
    let value = u32::from_stack(state, 2)?;
    let rows = match (current_selection(state)?, u8::try_from(stat)) {
        (Some(selected), Ok(stat)) => destinations(&selected, stat, value),
        _ => Vec::new(),
    };
    push_stat_rows(state, "statAddition", &rows)
}

/// Source stat, destination stat and moved amount of a row valid for the item.
fn row_effect(selected: &Selection, id: u32) -> Option<(u8, u8, u32)> {
    let (source, destination) = row_stats(id)?;
    let value = selected.stats.iter().find(|row| row.0 == source)?.1;
    (!has_stat(&selected.stats, destination)).then(|| (source, destination, moved(value)))
}

/// The rows the item can take, in row order. INFERRED: an option index is a
/// position in this list.
fn options(selected: &Selection) -> Vec<u32> {
    let rows = (STATS.len() * (STATS.len() - 1)) as u32;
    (FIRST_REFORGE_ID..FIRST_REFORGE_ID + rows)
        .filter(|&id| row_effect(selected, id).is_some_and(|(_, _, amount)| amount > 0))
        .collect()
}

fn option_index(options: &[u32], id: u32) -> Option<u32> {
    let position = options.iter().position(|&row| row == id)?;
    u32::try_from(position).ok()
}

fn option_row(selected: &Selection, index: u32) -> Option<u32> {
    options(selected).get(index as usize).copied()
}

fn option_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let effect = current_selection(state)?
        .and_then(|selected| row_effect(&selected, option_row(&selected, index)?));
    let Some((source, destination, amount)) = effect else {
        return Ok(0);
    };
    for stat in [source, destination] {
        let name = stat_name(state, stat);
        state.push(name);
        state.push(Val::Num(f64::from(stat)));
        state.push(Val::Num(f64::from(amount)));
    }
    Ok(6)
}

fn option_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = current_selection(state)?.map_or(0, |selected| options(&selected).len());
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// The changed item ID and the fee paid, or `None` when nothing changed.
fn apply(sim: &mut SimState, index: i32) -> Option<(u32, u32)> {
    let selected = selection(sim)?;
    if index == RESTORE_INDEX {
        sim.reforge.applied.remove(&selected.identity)?;
        return Some((selected.item_id, 0));
    }
    let id = option_row(&selected, u32::try_from(index).ok()?)?;
    if selected.reforge.is_some() {
        return None;
    }
    let cost = reforge_cost(sim, selected.item_id);
    if sim.player.money < i64::from(cost) {
        return None;
    }
    sim.player.money -= i64::from(cost);
    sim.reforge.applied.insert(selected.identity, id);
    Some((selected.item_id, cost))
}

fn reforge_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let changed = apply(&mut *borrow_state_mut(state)?, index);
    let Some((item_id, cost)) = changed else {
        return Ok(0);
    };
    if cost > 0 {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
    }
    let payload = [Val::Num(f64::from(item_id))];
    dispatch_event_now(state, "FORGE_MASTER_ITEM_CHANGED", &payload)?;
    Ok(0)
}

/// Where the item in the reforge slot is now.
pub(crate) fn selected_slot(sim: &SimState) -> Option<ItemSlot> {
    find_identity_slot(sim, sim.reforge.selected?)
}
