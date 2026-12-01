//! Read-only, host-supplied Soulbind tree view (R88h129).
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_set_static};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct SoulbindView {
    trees: BTreeMap<i32, Tree>,
    active_id: i32,
    spec_assignments: BTreeMap<i32, Vec<u32>>,
    pending_soulbind_ids: Vec<i32>,
    can_modify: bool,
    activatable_ids: Vec<i32>,
    conduit_collection_count: u32,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Tree {
    editable: bool,
    nodes: Vec<Node>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Node {
    #[serde(rename = "ID")]
    id: i32,
    row: i32,
    column: i32,
    #[serde(rename = "spellID")]
    spell_id: i32,
    icon: u32,
    state: i32,
    #[serde(rename = "conduitID")]
    conduit_id: i32,
    conduit_rank: i32,
    #[serde(rename = "parentNodeIDs")]
    parent_node_ids: Vec<u32>,
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSoulbindView", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let input = String::from_stack(state, 1)?;
    let view = serde_json::from_str(&input)
        .map_err(|e| rilua::runtime_error(format!("Invalid Soulbind view: {e}")))?;
    borrow_state_mut(state)?.soulbind_view = view;
    Ok(0)
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Retail {
        return Ok(());
    }
    // SoulbindsDocumentation.lua:21–45,71,173–179,359–386,404–425.
    let ns = super::ensure_namespace(state, "C_Soulbinds")?;
    for (name, handler) in [
        ("CanActivateSoulbind", can_activate as rilua::RustFn),
        ("CanModifySoulbind", can_modify),
        ("CloseUI", close_ui),
        ("GetConduitCollectionCount", conduit_count),
        ("GetSpecsAssignedToSoulbind", spec_assignments),
        ("GetTree", get_tree),
        ("HasAnyPendingConduits", any_pending),
        ("HasPendingConduitsInSoulbind", has_pending),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

pub(crate) fn active_id(state: &LuaState) -> LuaResult<i32> {
    Ok(borrow_state(state)?.soulbind_view.active_id)
}

pub(crate) fn project_tree(state: &mut LuaState, id: i32) -> LuaResult<Val> {
    let tree = borrow_state(state)?
        .soulbind_view
        .trees
        .get(&id)
        .cloned()
        .unwrap_or_default();
    let table = create_table(state);
    table_set_static(state, table, "editable", Val::Bool(tree.editable));
    let nodes = create_table(state);
    for (i, node) in tree.nodes.iter().enumerate() {
        let value = node_table(state, node);
        super::helpers::set_table_array(state, nodes, i as i64 + 1, value);
    }
    table_set_static(state, table, "nodes", nodes);
    Ok(table)
}

fn node_table(state: &mut LuaState, node: &Node) -> Val {
    let table = create_table(state);
    for (key, n) in [
        ("ID", node.id),
        ("row", node.row),
        ("column", node.column),
        ("spellID", node.spell_id),
        ("state", node.state),
        ("conduitID", node.conduit_id),
        ("conduitRank", node.conduit_rank),
    ] {
        table_set_static(state, table, key, Val::Num(f64::from(n)));
    }
    table_set_static(state, table, "icon", Val::Num(f64::from(node.icon)));
    let parents = ids_table(state, &node.parent_node_ids);
    table_set_static(state, table, "parentNodeIDs", parents);
    table
}

fn ids_table(state: &mut LuaState, ids: &[u32]) -> Val {
    let table = create_table(state);
    for (i, id) in ids.iter().enumerate() {
        super::helpers::set_table_array(state, table, i as i64 + 1, Val::Num(f64::from(*id)));
    }
    table
}

fn get_tree(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let tree = project_tree(state, id)?;
    state.push(tree);
    Ok(1)
}

fn spec_assignments(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let specs = borrow_state(state)?
        .soulbind_view
        .spec_assignments
        .get(&id)
        .cloned()
        .unwrap_or_default();
    let table = ids_table(state, &specs);
    state.push(table);
    Ok(1)
}

fn can_modify(state: &mut LuaState) -> LuaResult<u32> {
    let can = borrow_state(state)?.soulbind_view.can_modify;
    state.push(Val::Bool(can));
    Ok(1)
}

fn can_activate(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let can = borrow_state(state)?
        .soulbind_view
        .activatable_ids
        .contains(&id);
    state.push(Val::Bool(can));
    state.push(Val::Nil);
    Ok(2)
}

fn any_pending(state: &mut LuaState) -> LuaResult<u32> {
    let pending = !borrow_state(state)?
        .soulbind_view
        .pending_soulbind_ids
        .is_empty();
    state.push(Val::Bool(pending));
    Ok(1)
}

fn has_pending(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let pending = borrow_state(state)?
        .soulbind_view
        .pending_soulbind_ids
        .contains(&id);
    state.push(Val::Bool(pending));
    Ok(1)
}

fn conduit_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.soulbind_view.conduit_collection_count;
    state.push(Val::Num(f64::from(count)));
    Ok(1)
}

fn close_ui(state: &mut LuaState) -> LuaResult<u32> {
    super::c_player_interaction_manager::clear_interaction_type(state, 50)?;
    Ok(0)
}
