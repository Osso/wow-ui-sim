//! Gems in the socket panel of the clients whose item link holds the gems: the Wrath globals
//! (`wrath_item_socketing.rs`) and `C_ItemSocketInfo` of Mists, Era and Anniversary.
//! See `docs/specs/wrath-item-socketing.md`.

use super::container_socketing as panel;
use super::item_spell::{is_gem_item, item_link_for_id, set_link_gem};
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::inventory_verbs::clear_cursor_payload;
use crate::lua_api::globals::missing_surface::item_socket_info::ensure_socket_state_table;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, table_get, table_set};
use crate::lua_api::state::{CursorInfo, CursorItemOrigin, SimState};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn number(state: &mut LuaState, table: Val, key: &str) -> Option<i32> {
    match table_get(state, table, key) {
        Val::Num(value) => Some(value as i32),
        _ => None,
    }
}

fn socket_row(state: &mut LuaState, rows: Val, index: i32) -> Val {
    let Val::Table(rows) = rows else {
        return Val::Nil;
    };
    state.gc.tables.get(rows).map_or(Val::Nil, |rows| {
        rows.get(Val::Num(index.into()), &state.gc.string_arena)
    })
}

/// The bag slot and item of a gem held on the cursor.
fn held_gem(state: &LuaState) -> LuaResult<Option<(u32, i32, i32)>> {
    let sim = borrow_state(state)?;
    let Some(CursorInfo::Item {
        item_id,
        origin: CursorItemOrigin::Bag { bag, slot },
        ..
    }) = sim.cursor_item.as_ref()
    else {
        return Ok(None);
    };
    Ok(is_gem_item(&sim, *item_id).then_some((*item_id, *bag, *slot)))
}

fn is_panel_open(state: &mut LuaState, root: Val) -> bool {
    matches!(table_get(state, root, "isOpen"), Val::Bool(true))
}

/// Propose the held gem for a socket of the open panel. The gem goes back to its bag slot and is
/// used up when the sockets are accepted. False without such a socket or gem.
pub(crate) fn propose_held_gem(state: &mut LuaState, index: i32) -> LuaResult<bool> {
    let root = ensure_socket_state_table(state);
    let count = number(state, root, "numSockets").unwrap_or(0);
    if !is_panel_open(state, root) || !(1..=count).contains(&index) {
        return Ok(false);
    }
    let Some((gem, bag, slot)) = held_gem(state)? else {
        return Ok(false);
    };
    if !super::cursor_return::return_then(state, |state| clear_cursor_payload(state).map(|_| ()))? {
        return Ok(false);
    }
    let proposal = panel::item_info(state, gem)?;
    table_set(state, proposal, "sourceBag", Val::Num(bag.into()));
    table_set(state, proposal, "sourceSlot", Val::Num(slot.into()));
    let proposals = table_get(state, root, "newSockets");
    super::helpers::set_table_array(state, proposals, index.into(), proposal);
    dispatch_event_now(state, "SOCKET_INFO_UPDATE", &[])?;
    Ok(true)
}

/// The item the panel was opened on.
#[derive(Clone, Copy)]
enum Target {
    Equipment(i32),
    Bag(i32, i32),
}

fn target(state: &mut LuaState, root: Val) -> Option<Target> {
    if let Some(slot) = number(state, root, "equipmentSlot") {
        return Some(Target::Equipment(slot));
    }
    let bag = number(state, root, "bag")?;
    let slot = number(state, root, "slot")?;
    Some(Target::Bag(bag, slot))
}

/// Insert the proposed gems into the item of the open panel. False without such an item.
///
/// The later panel disables its sockets on ACCEPT and enables them on SUCCESS
/// (`Blizzard_ItemSocketingUI.lua:209-215`). INFERRED: the order of the events.
pub(crate) fn accept_gems(state: &mut LuaState) -> LuaResult<bool> {
    let root = ensure_socket_state_table(state);
    if !is_panel_open(state, root) {
        return Ok(false);
    }
    let Some(target) = target(state, root) else {
        return Ok(false);
    };
    let has_progress_events = ACTIVE.ships_api_documentation();
    if has_progress_events {
        dispatch_event_now(state, "SOCKET_INFO_ACCEPT", &[])?;
    }
    insert_proposed_gems(state, root, target)?;
    publish_target(state, root, target)?;
    if has_progress_events {
        dispatch_event_now(state, "SOCKET_INFO_SUCCESS", &[])?;
    }
    dispatch_event_now(state, "SOCKET_INFO_UPDATE", &[])?;
    Ok(true)
}

fn insert_proposed_gems(state: &mut LuaState, root: Val, target: Target) -> LuaResult<()> {
    let count = number(state, root, "numSockets").unwrap_or(0);
    let proposals = table_get(state, root, "newSockets");
    for index in 1..=count {
        let proposal = socket_row(state, proposals, index);
        insert_gem(state, target, index, proposal)?;
    }
    Ok(())
}

fn insert_gem(state: &mut LuaState, target: Target, index: i32, proposal: Val) -> LuaResult<()> {
    let (Some(gem), Some(bag), Some(slot)) = (
        number(state, proposal, "itemID"),
        number(state, proposal, "sourceBag"),
        number(state, proposal, "sourceSlot"),
    ) else {
        return Ok(());
    };
    let used = {
        let mut sim = borrow_state_mut(state)?;
        let present = sim
            .bag_items
            .get(&(bag, slot))
            .is_some_and(|item| item.item_id == gem as u32);
        let used = present && set_gem(&mut sim, target, index, gem as u32);
        if used {
            use_up_one(&mut sim, (bag, slot));
        }
        used
    };
    if used {
        dispatch_event_now(state, "BAG_UPDATE", &[Val::Num(bag.into())])?;
    }
    Ok(())
}

fn use_up_one(sim: &mut SimState, slot: (i32, i32)) {
    let Some(item) = sim.bag_items.get_mut(&slot) else {
        return;
    };
    item.stack_count -= 1;
    if item.stack_count <= 0 {
        sim.inventory_mut().remove_bag_item(slot);
    }
}

/// Write the gem into the one-based panel socket of the target item.
fn set_gem(sim: &mut SimState, target: Target, index: i32, gem: u32) -> bool {
    let row = index as usize - 1;
    match target {
        Target::Equipment(slot) => set_equipped_gem(sim, slot, row, gem),
        Target::Bag(bag, slot) => set_bag_gem(sim, (bag, slot), row, gem),
    }
}

/// The link of a bag item holds its gems.
fn set_bag_gem(sim: &mut SimState, slot: (i32, i32), row: usize, gem: u32) -> bool {
    let item_id = sim.bag_items.get(&slot).map(|item| item.item_id);
    let position = item_id.and_then(|item_id| gem_position(sim, item_id, row));
    let catalog = item_id.and_then(|id| item_link_for_id(sim, id));
    let (Some(position), Some(item)) = (position, sim.bag_items.get_mut(&slot)) else {
        return false;
    };
    let link = &mut item.hyperlink;
    set_link_gem(item.item_id, catalog, link, position, gem);
    true
}

/// Panel rows are the item's nonzero socket types in order.
fn gem_position(sim: &SimState, item_id: u32, row: usize) -> Option<usize> {
    let types = sim.item_info(item_id)?.socket_types;
    (0..types.len()).filter(|&at| types[at] != 0).nth(row)
}

fn set_equipped_gem(sim: &mut SimState, slot: i32, row: usize, gem: u32) -> bool {
    let Some(item_id) = sim
        .player
        .equipped_items
        .get(&slot)
        .map(|item| item.item_id)
    else {
        return false;
    };
    let position = gem_position(sim, item_id, row);
    let catalog = item_link_for_id(sim, item_id);
    let equipped = sim.player.equipped_items.get_mut(&slot);
    match (position, equipped) {
        (Some(position), Some(equipped)) => {
            let link = &mut equipped.hyperlink;
            set_link_gem(item_id, catalog, link, position, gem);
            true
        }
        _ => false,
    }
}

/// Republish the rows of the target item and drop the proposals.
fn publish_target(state: &mut LuaState, root: Val, target: Target) -> LuaResult<()> {
    let selected = match target {
        Target::Equipment(slot) => panel::selected_equipped_item(state, slot)?,
        Target::Bag(bag, slot) => panel::selected_item(state, bag, slot)?,
    };
    if let Some((_, rows)) = selected {
        panel::publish_socket_rows(state, root, &rows)?;
    }
    Ok(())
}
