//! Container socket selection, driven by supplied owned-item socket rows.
use super::item_tooltip::ItemSocketProjectionRow;
use crate::lua_api::globals::missing_surface::item_socket_info::ensure_socket_state_table;
use crate::lua_api::methods::{
    borrow_state, call_function_state, create_string, create_table, table_get, table_set,
};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return Ok(());
    }
    // Retail and Forever ContainerDocumentation.lua:534–547.
    table_set_rust_fn_static(state, ns, "SocketContainerItem", socket_container_item)
}

fn selected_item(
    state: &LuaState,
    bag: i32,
    slot: i32,
) -> LuaResult<Option<(u32, Vec<ItemSocketProjectionRow>)>> {
    let sim = borrow_state(state)?;
    let Some(item) = sim.bag_items.get(&(bag, slot)) else {
        return Ok(None);
    };
    let Some(rows) = sim.item_tooltip_socket_projections.get(&(bag, slot)) else {
        return Ok(None);
    };
    // INFERRED: only an owned item with supplied, typed sockets is eligible.
    if rows.is_empty() || rows.iter().any(|row| row.socket_type.is_none()) {
        return Ok(None);
    }
    Ok(Some((item.item_id, rows.clone())))
}

fn socket_container_item(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let Some((id, rows)) = selected_item(state, bag, slot)? else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let root = ensure_socket_state_table(state);
    let info = item_info(state, id);
    table_set(state, root, "itemInfo", info);
    publish_socket_rows(state, root, &rows);
    table_set(state, root, "isOpen", Val::Bool(true));
    let show = table_get(state, Val::Table(state.global), "ShowItemSocketingFrame");
    call_function_state(state, show, &[])?;
    state.push(Val::Bool(true));
    Ok(1)
}

fn item_info(state: &mut LuaState, id: u32) -> Val {
    let row = create_table(state);
    table_set(state, row, "itemID", Val::Num(f64::from(id)));
    if let Some(item) = crate::items::get_item(id) {
        let name = create_string(state, item.name);
        table_set(state, row, "name", name);
        table_set(
            state,
            row,
            "icon",
            Val::Num(f64::from(item.icon_file_data_id)),
        );
        table_set(state, row, "quality", Val::Num(f64::from(item.quality)));
    }
    if let Some(link) = super::item_spell::item_link_for_id(id) {
        let link = create_string(state, &link);
        table_set(state, row, "link", link);
    }
    row
}

fn publish_socket_rows(state: &mut LuaState, root: Val, rows: &[ItemSocketProjectionRow]) {
    let types = create_table(state);
    let gems = create_table(state);
    for (index, row) in rows.iter().enumerate() {
        let index = index as i64 + 1;
        if let Some(kind) = &row.socket_type {
            let kind = create_string(state, kind);
            super::helpers::set_table_array(state, types, index, kind);
        }
        if let Some(id) = row.gem_item_id {
            let gem = item_info(state, id);
            super::helpers::set_table_array(state, gems, index, gem);
        }
    }
    table_set(state, root, "numSockets", Val::Num(rows.len() as f64));
    table_set(state, root, "socketTypes", types);
    table_set(state, root, "existingSockets", gems);
    for key in ["newSockets", "clickProposals"] {
        let empty = create_table(state);
        table_set(state, root, key, empty);
    }
    table_set(state, root, "hasBoundGemProposed", Val::Bool(false));
}
