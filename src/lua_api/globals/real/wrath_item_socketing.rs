//! Wrath item socketing globals over the `C_ItemSocketInfo` panel state.
//!
//! The reads are the `C_ItemSocketInfo` functions. Placing a gem, accepting and
//! closing also move the items the panel was opened on.

use crate::c_api::container_socketing as panel;
use crate::lua_api::globals::missing_surface::item_socket_info::ensure_socket_state_table;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, table_get, table_set, table_set_static,
};
use crate::lua_api::state::{CursorInfo, CursorItemOrigin};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// Globals that take and return what the `C_ItemSocketInfo` member does.
const SHARED_MEMBERS: [&str; 10] = [
    "GetNumSockets",
    "GetSocketTypes",
    "GetExistingSocketInfo",
    "GetExistingSocketLink",
    "GetNewSocketInfo",
    "GetNewSocketLink",
    "GetSocketItemInfo",
    "GetSocketItemRefundable",
    "GetSocketItemBoundTradeable",
    "HasBoundGemProposed",
];

type Function = fn(&mut LuaState) -> LuaResult<u32>;

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    publish_shared_members(lua.state_mut());
    let actions: [(&str, Function); 5] = [
        ("SocketInventoryItem", panel::socket_inventory_item),
        ("SocketContainerItem", panel::socket_container_item),
        ("ClickSocketButton", click_socket_button),
        ("AcceptSockets", accept_sockets),
        ("CloseSocketInfo", close_socket_info),
    ];
    for (name, function) in actions {
        LuaApiMut::register_function(lua, name, function)?;
    }
    Ok(())
}

fn publish_shared_members(state: &mut LuaState) {
    let globals = Val::Table(state.global);
    let namespace = table_get(state, globals, "C_ItemSocketInfo");
    for name in SHARED_MEMBERS {
        let function = table_get(state, namespace, name);
        table_set_static(state, globals, name, function);
    }
}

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
    let listed = sim_data::gem_items::GEMS
        .binary_search_by_key(item_id, |gem| gem.0)
        .is_ok();
    let is_gem = listed
        || sim
            .item_info(*item_id)
            .is_some_and(|item| item.gem_properties != 0);
    Ok(is_gem.then_some((*item_id, *bag, *slot)))
}

/// Propose the held gem for a socket. The gem goes back to its bag slot and is
/// used up when the sockets are accepted.
fn click_socket_button(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let root = ensure_socket_state_table(state);
    let open = matches!(table_get(state, root, "isOpen"), Val::Bool(true));
    let count = number(state, root, "numSockets").unwrap_or(0);
    if !open || !(1..=count).contains(&index) {
        return Ok(0);
    }
    let Some((gem, bag, slot)) = held_gem(state)? else {
        return Ok(0);
    };
    if !crate::c_api::container_inventory::restore_cursor_to_empty_bag_slot(state, bag, slot)? {
        return Ok(0);
    }
    let proposal = panel::item_info(state, gem);
    table_set(state, proposal, "sourceBag", Val::Num(bag.into()));
    table_set(state, proposal, "sourceSlot", Val::Num(slot.into()));
    let proposals = table_get(state, root, "newSockets");
    if let Val::Table(proposals) = proposals {
        crate::c_api::helpers::set_table_array(
            state,
            Val::Table(proposals),
            index.into(),
            proposal,
        );
    }
    dispatch_event_now(state, "SOCKET_INFO_UPDATE", &[])?;
    Ok(0)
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

fn accept_sockets(state: &mut LuaState) -> LuaResult<u32> {
    let root = ensure_socket_state_table(state);
    if !matches!(table_get(state, root, "isOpen"), Val::Bool(true)) {
        return Ok(0);
    }
    let Some(target) = target(state, root) else {
        return Ok(0);
    };
    let count = number(state, root, "numSockets").unwrap_or(0);
    let proposals = table_get(state, root, "newSockets");
    for index in 1..=count {
        let proposal = socket_row(state, proposals, index);
        insert_gem(state, target, index, proposal)?;
    }
    publish_target(state, root, target)?;
    dispatch_event_now(state, "SOCKET_INFO_UPDATE", &[])?;
    Ok(0)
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

fn use_up_one(sim: &mut crate::lua_api::state::SimState, slot: (i32, i32)) {
    let Some(item) = sim.bag_items.get_mut(&slot) else {
        return;
    };
    item.stack_count -= 1;
    if item.stack_count <= 0 {
        sim.inventory_mut().remove_bag_item(slot);
    }
}

/// Write the gem into the one-based panel socket of the target item.
fn set_gem(
    sim: &mut crate::lua_api::state::SimState,
    target: Target,
    index: i32,
    gem: u32,
) -> bool {
    let row = index as usize - 1;
    match target {
        Target::Equipment(slot) => set_equipped_gem(sim, slot, row, gem),
        Target::Bag(bag, slot) => set_bag_gem(sim, (bag, slot), row, gem),
    }
}

/// The panel reads the socket rows; the link keeps the gem when the item is worn.
fn set_bag_gem(
    sim: &mut crate::lua_api::state::SimState,
    slot: (i32, i32),
    row: usize,
    gem: u32,
) -> bool {
    let Some(item) = sim.bag_items.get(&slot) else {
        return false;
    };
    let (item_id, identity) = (item.item_id, item.owned_identity);
    let rows = identity.and_then(|id| sim.item_tooltip_socket_projections.get_mut(&id));
    let Some(socket) = rows.and_then(|rows| rows.get_mut(row)) else {
        return false;
    };
    socket.gem_item_id = Some(gem);
    let position = gem_position(sim, item_id, row);
    if let (Some(position), Some(item)) = (position, sim.bag_items.get_mut(&slot)) {
        crate::c_api::item_spell::set_bag_item_gem(item, position, gem);
    }
    true
}

/// Panel rows are the item's nonzero socket types in order.
fn gem_position(sim: &crate::lua_api::state::SimState, item_id: u32, row: usize) -> Option<usize> {
    let types = sim.item_info(item_id)?.socket_types;
    (0..types.len()).filter(|&at| types[at] != 0).nth(row)
}

fn set_equipped_gem(
    sim: &mut crate::lua_api::state::SimState,
    slot: i32,
    row: usize,
    gem: u32,
) -> bool {
    let Some(item_id) = sim
        .player
        .equipped_items
        .get(&slot)
        .map(|item| item.item_id)
    else {
        return false;
    };
    let position = gem_position(sim, item_id, row);
    let equipped = sim.player.equipped_items.get_mut(&slot);
    match (position, equipped) {
        (Some(position), Some(equipped)) => {
            equipped.gem_ids[position] = gem;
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
        panel::publish_socket_rows(state, root, &rows);
    }
    Ok(())
}

fn close_socket_info(state: &mut LuaState) -> LuaResult<u32> {
    let root = ensure_socket_state_table(state);
    if !matches!(table_get(state, root, "isOpen"), Val::Bool(true)) {
        return Ok(0);
    }
    table_set(state, root, "isOpen", Val::Bool(false));
    let proposals = crate::lua_api::methods::create_table(state);
    table_set(state, root, "newSockets", proposals);
    dispatch_event_now(state, "SOCKET_INFO_CLOSE", &[])?;
    Ok(0)
}
