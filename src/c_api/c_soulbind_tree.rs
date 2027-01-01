//! Host-supplied Soulbind tree view and staged conduit transactions (R88h129).
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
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
    can_switch_active_branch: bool,
    activatable_ids: Vec<i32>,
    conduit_collection_count: u32,
    conduits: BTreeMap<i32, Conduit>,
    pending_conduits: BTreeMap<i32, i32>,
    cursor_conduit_id: Option<i32>,
}

#[derive(Clone, Debug, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Tree {
    editable: bool,
    nodes: Vec<Node>,
    #[serde(default)]
    selection_paths: BTreeMap<i32, BTreeMap<i32, i32>>,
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
    #[serde(default)]
    conduit_type: Option<i32>,
    #[serde(default)]
    socket_enhanced: Option<bool>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Conduit {
    rank: i32,
    #[serde(default)]
    quality_by_rank: BTreeMap<i32, i32>,
    spell_ids: BTreeMap<i32, i32>,
    hyperlinks: BTreeMap<i32, String>,
    item_level: u32,
    conduit_type: i32,
    item_id: u32,
    spec_set_id: u32,
    spec_ids: Vec<u32>,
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
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        register_conduits(state)?;
    }
    register_tree(state)?;
    if ACTIVE.shares_retail_12_api() {
        register_selection_and_lookup(state)?;
    }
    Ok(())
}

fn register_tree(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::ACTIVE;
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    // Retail and Forever SoulbindsDocumentation.lua:21–45,71–83,173–179,359–372,404–425.
    let ns = super::ensure_namespace(state, "C_Soulbinds")?;
    for (name, handler) in [
        ("CanActivateSoulbind", can_activate as rilua::RustFn),
        ("CanModifySoulbind", can_modify),
        ("CanResetConduitsInSoulbind", can_reset_conduits),
        ("CloseUI", close_ui),
        ("GetConduitCollectionCount", conduit_count),
        ("GetSpecsAssignedToSoulbind", spec_assignments),
        ("HasAnyPendingConduits", any_pending),
        ("HasPendingConduitsInSoulbind", has_pending),
        ("CommitPendingConduitsInSoulbind", commit_pending),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    table_set_rust_fn_static(state, ns, "GetTree", get_tree)?;
    Ok(())
}

fn register_selection_and_lookup(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_Soulbinds")?;
    // SoulbindsDocumentation.lua:11,62,85,117,133,206,252,267,443,516.
    for (name, handler) in [
        ("ActivateSoulbind", activate_soulbind as rilua::RustFn),
        ("CanSwitchActiveSoulbindTreeBranch", can_switch_branch),
        ("SelectNode", select_node),
        ("FindNodeIDActuallyInstalled", find_actual),
        ("FindNodeIDPendingInstall", find_pending_install),
        ("FindNodeIDPendingUninstall", find_pending_uninstall),
        ("GetConduitIDPendingInstall", pending_install),
        ("IsConduitInstalledInSoulbind", is_installed),
        ("GetConduitCollectionDataByVirtualID", virtual_conduit),
        ("GetConduitQuality", conduit_quality),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

fn activate_soulbind(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let view = &mut sim.soulbind_view;
    if view.active_id == id || !view.activatable_ids.contains(&id) {
        return Ok(0);
    }
    view.active_id = id;
    drop(sim);
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "SOULBIND_ACTIVATED",
        &[Val::Num(f64::from(id))],
    )?;
    Ok(0)
}

fn can_switch_branch(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = borrow_state(state)?.soulbind_view.can_switch_active_branch;
    state.push(Val::Bool(allowed));
    Ok(1)
}

// SoulbindsConstantsDocumentation.lua:74–86.
const UNSELECTED: i32 = 1;
const SELECTABLE: i32 = 2;
const SELECTED: i32 = 3;

impl SoulbindView {
    fn select(&mut self, id: i32) -> Option<bool> {
        let (&soulbind, tree) = self
            .trees
            .iter_mut()
            .find(|(_, tree)| tree.nodes.iter().any(|node| node.id == id))?;
        let node = tree.nodes.iter().find(|node| node.id == id)?;
        let learned = node.state == SELECTABLE && self.can_modify && tree.editable;
        let switched =
            node.state == UNSELECTED && self.can_switch_active_branch && self.active_id == soulbind;
        if !learned && !switched {
            return None;
        }
        let changes = tree.selection_paths.get(&id)?;
        if changes.get(&id) != Some(&SELECTED) {
            return None;
        }
        for node in &mut tree.nodes {
            if let Some(&new_state) = changes.get(&node.id) {
                node.state = new_state;
            }
        }
        Some(learned)
    }
}

fn select_node(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let learned = borrow_state_mut(state)?.soulbind_view.select(id);
    let Some(learned) = learned else { return Ok(0) };
    let (event, args) = if learned {
        ("SOULBIND_NODE_LEARNED", vec![Val::Num(f64::from(id))])
    } else {
        ("SOULBIND_PATH_CHANGED", Vec::new())
    };
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(state, event, &args)?;
    Ok(0)
}

#[derive(Clone, Copy)]
enum SocketLookup {
    Installed,
    PendingInstall,
    PendingUninstall,
}

impl SoulbindView {
    fn find_socket(&self, soulbind: i32, conduit: i32, lookup: SocketLookup) -> i32 {
        if conduit <= 0 {
            return 0;
        }
        let Some(tree) = self.trees.get(&soulbind) else {
            return 0;
        };
        tree.nodes
            .iter()
            .find(|node| self.matches_socket(node, conduit, lookup))
            .map_or(0, |node| node.id)
    }

    fn matches_socket(&self, node: &Node, conduit: i32, lookup: SocketLookup) -> bool {
        match lookup {
            SocketLookup::Installed => node.conduit_id == conduit,
            SocketLookup::PendingInstall => {
                self.pending_conduits.get(&node.id) == Some(&conduit) && node.conduit_id != conduit
            }
            SocketLookup::PendingUninstall => {
                node.conduit_id == conduit && self.displayed(node) != conduit
            }
        }
    }
}

fn lookup_socket(state: &mut LuaState, lookup: SocketLookup) -> LuaResult<i32> {
    let soulbind = i32::from_stack(state, 1)?;
    let conduit = i32::from_stack(state, 2)?;
    Ok(borrow_state(state)?
        .soulbind_view
        .find_socket(soulbind, conduit, lookup))
}

fn find_actual(state: &mut LuaState) -> LuaResult<u32> {
    let id = lookup_socket(state, SocketLookup::Installed)?;
    push_id(state, id)
}

fn find_pending_install(state: &mut LuaState) -> LuaResult<u32> {
    let id = lookup_socket(state, SocketLookup::PendingInstall)?;
    push_id(state, id)
}

fn find_pending_uninstall(state: &mut LuaState) -> LuaResult<u32> {
    let id = lookup_socket(state, SocketLookup::PendingUninstall)?;
    push_id(state, id)
}

fn is_installed(state: &mut LuaState) -> LuaResult<u32> {
    let id = lookup_socket(state, SocketLookup::Installed)?;
    state.push(Val::Bool(id != 0));
    Ok(1)
}

fn pending_install(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let view = &sim.soulbind_view;
    let conduit = view.pending_conduits.get(&id).copied().unwrap_or(0);
    let installed = view.node(id).map_or(0, |node| node.conduit_id);
    let result = if conduit > 0 && conduit != installed {
        conduit
    } else {
        0
    };
    drop(sim);
    push_id(state, result)
}

fn virtual_conduit(state: &mut LuaState) -> LuaResult<u32> {
    let virtual_id = u32::from_stack(state, 1)?;
    let data = borrow_state(state)?
        .soulbind_view
        .conduits
        .iter()
        .find(|(_, conduit)| conduit.item_id == virtual_id)
        .map(|(&id, conduit)| (id, conduit.clone()));
    let Some((id, data)) = data else { return Ok(0) };
    push_collection_data(state, id, &data)
}

fn conduit_quality(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let rank = i32::from_stack(state, 2)?;
    let quality = borrow_state(state)?
        .soulbind_view
        .conduits
        .get(&id)
        .and_then(|data| data.quality_by_rank.get(&rank))
        .copied()
        .ok_or_else(|| {
            rilua::runtime_error(format!("Missing quality for conduit {id} rank {rank}"))
        })?;
    push_id(state, quality)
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
    write_socket_fields(state, table, node);
    let parents = ids_table(state, &node.parent_node_ids);
    table_set_static(state, table, "parentNodeIDs", parents);
    table
}

fn write_socket_fields(state: &mut LuaState, table: Val, node: &Node) {
    if let Some(kind) = node.conduit_type {
        table_set_static(state, table, "conduitType", Val::Num(f64::from(kind)));
    }
    if let Some(enhanced) = node.socket_enhanced {
        table_set_static(state, table, "socketEnhanced", Val::Bool(enhanced));
    }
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

/// INFERRED: conduits are reset where the soulbind can be modified. The text of a refusal is
/// UNKNOWN, so the nilable description is nil.
fn can_reset_conduits(state: &mut LuaState) -> LuaResult<u32> {
    i32::from_stack(state, 1)?;
    can_modify(state)?;
    state.push(Val::Nil);
    Ok(2)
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
    let sim = borrow_state(state)?;
    let view = &sim.soulbind_view;
    let pending = !view.pending_soulbind_ids.is_empty() || !view.pending_conduits.is_empty();
    drop(sim);
    state.push(Val::Bool(pending));
    Ok(1)
}

fn has_pending(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let view = &sim.soulbind_view;
    let pending = view.pending_soulbind_ids.contains(&id)
        || view.trees.get(&id).is_some_and(|tree| {
            tree.nodes
                .iter()
                .any(|node| view.pending_conduits.contains_key(&node.id))
        });
    drop(sim);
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

fn register_conduits(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_Soulbinds")?;
    for (name, handler) in [
        ("GetNode", get_node as rilua::RustFn),
        ("GetConduitDisplayed", get_displayed),
        ("GetInstalledConduitID", get_installed),
        ("GetConduitRank", get_rank),
        ("GetConduitSpellID", get_spell),
        ("GetConduitHyperlink", get_hyperlink),
        ("IsNodePendingModify", is_pending),
        ("ModifyNode", modify),
        ("UnmodifyNode", unmodify),
        ("FindNodeIDAppearingInstalled", find_displayed),
        ("GetConduitCollection", conduit_collection),
        ("GetConduitCollectionData", conduit_data),
        ("IsConduitInstalled", is_installed_in_node),
        ("GetConduitCollectionDataAtCursor", cursor_conduit),
        ("IsUnselectedConduitPendingInSoulbind", unselected_pending),
    ] {
        table_set_rust_fn_static(state, ns, name, handler)?;
    }
    Ok(())
}

impl SoulbindView {
    fn node(&self, id: i32) -> Option<&Node> {
        self.trees
            .values()
            .flat_map(|tree| &tree.nodes)
            .find(|node| node.id == id)
    }

    fn displayed(&self, node: &Node) -> i32 {
        self.pending_conduits
            .get(&node.id)
            .copied()
            .unwrap_or(node.conduit_id)
    }
}

fn get_node(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let node = borrow_state(state)?.soulbind_view.node(id).cloned();
    let Some(node) = node else { return Ok(0) };
    let table = node_table(state, &node);
    state.push(table);
    Ok(1)
}

fn push_id(state: &mut LuaState, id: i32) -> LuaResult<u32> {
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn get_displayed(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let view = &sim.soulbind_view;
    let result = view.node(id).map_or(0, |node| view.displayed(node));
    drop(sim);
    push_id(state, result)
}

fn get_installed(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let result = borrow_state(state)?
        .soulbind_view
        .node(id)
        .map_or(0, |node| node.conduit_id);
    push_id(state, result)
}

fn get_rank(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let result = borrow_state(state)?
        .soulbind_view
        .conduits
        .get(&id)
        .map_or(0, |c| c.rank);
    push_id(state, result)
}

fn get_spell(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let rank = i32::from_stack(state, 2)?;
    let result = borrow_state(state)?
        .soulbind_view
        .conduits
        .get(&id)
        .and_then(|c| c.spell_ids.get(&rank))
        .copied()
        .unwrap_or(0);
    push_id(state, result)
}

fn get_hyperlink(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let rank = i32::from_stack(state, 2)?;
    let link = borrow_state(state)?
        .soulbind_view
        .conduits
        .get(&id)
        .and_then(|c| c.hyperlinks.get(&rank))
        .cloned()
        .unwrap_or_default();
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

fn is_pending(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let pending = borrow_state(state)?
        .soulbind_view
        .pending_conduits
        .contains_key(&id);
    state.push(Val::Bool(pending));
    Ok(1)
}

fn find_displayed(state: &mut LuaState) -> LuaResult<u32> {
    let soulbind = i32::from_stack(state, 1)?;
    let conduit = i32::from_stack(state, 2)?;
    let sim = borrow_state(state)?;
    let view = &sim.soulbind_view;
    let node = view
        .trees
        .get(&soulbind)
        .and_then(|tree| {
            tree.nodes
                .iter()
                .find(|node| conduit > 0 && view.displayed(node) == conduit)
        })
        .map_or(0, |node| node.id);
    drop(sim);
    push_id(state, node)
}

fn modify(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let conduit = i32::from_stack(state, 2)?;
    let transaction = i32::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let view = &mut sim.soulbind_view;
    let Some(node) = view.node(id) else {
        return Ok(0);
    };
    if !view.can_modify || node.conduit_type.is_none() {
        return Ok(0);
    }
    let Some(result) = transaction_result(view, node, conduit, transaction) else {
        return Ok(0);
    };
    if result == node.conduit_id {
        view.pending_conduits.remove(&id);
    } else {
        view.pending_conduits.insert(id, result);
    }
    drop(sim);
    notify_pending(state, id, result)
}

fn transaction_result(
    view: &SoulbindView,
    node: &Node,
    conduit: i32,
    transaction: i32,
) -> Option<i32> {
    // Enum.SoulbindConduitTransactionType: Install=0, Uninstall=1.
    match transaction {
        0 if view
            .conduits
            .get(&conduit)
            .is_some_and(|data| Some(data.conduit_type) == node.conduit_type) =>
        {
            Some(conduit)
        }
        1 if node.conduit_id == conduit && conduit > 0 => Some(0),
        _ => None,
    }
}

fn unmodify(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let view = &mut sim.soulbind_view;
    if !view.can_modify || view.pending_conduits.remove(&id).is_none() {
        return Ok(0);
    }
    let result = view.node(id).map_or(0, |node| node.conduit_id);
    drop(sim);
    notify_pending(state, id, result)
}

fn notify_pending(state: &mut LuaState, node: i32, conduit: i32) -> LuaResult<u32> {
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        "SOULBIND_PENDING_CONDUIT_CHANGED",
        &[Val::Num(f64::from(node)), Val::Num(f64::from(conduit))],
    )?;
    Ok(0)
}

/// The supplied conduits of one type, in the order of their IDs.
fn conduit_collection(state: &mut LuaState) -> LuaResult<u32> {
    let conduit_type = i32::from_stack(state, 1)?;
    let conduits: Vec<(i32, Conduit)> = {
        let sim = borrow_state(state)?;
        let conduits = sim.soulbind_view.conduits.iter();
        let of_type = conduits.filter(|(_, conduit)| conduit.conduit_type == conduit_type);
        of_type.map(|(&id, data)| (id, data.clone())).collect()
    };
    let list = create_table(state);
    for (index, (id, data)) in conduits.iter().enumerate() {
        let row = collection_data(state, *id, data);
        super::helpers::set_table_array(state, list, index as i64 + 1, row);
    }
    state.push(list);
    Ok(1)
}

fn conduit_data(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let data = borrow_state(state)?
        .soulbind_view
        .conduits
        .get(&id)
        .cloned();
    let Some(data) = data else { return Ok(0) };
    push_collection_data(state, id, &data)
}

fn is_installed_in_node(state: &mut LuaState) -> LuaResult<u32> {
    let node = i32::from_stack(state, 1)?;
    let installed =
        (borrow_state(state)?.soulbind_view.node(node)).is_some_and(|node| node.conduit_id != 0);
    state.push(Val::Bool(installed));
    Ok(1)
}

fn cursor_conduit(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let view = &sim.soulbind_view;
    let data = view
        .cursor_conduit_id
        .and_then(|id| view.conduits.get(&id).map(|c| (id, c.clone())));
    drop(sim);
    let Some((id, data)) = data else { return Ok(0) };
    push_collection_data(state, id, &data)
}

fn push_collection_data(state: &mut LuaState, id: i32, data: &Conduit) -> LuaResult<u32> {
    let row = collection_data(state, id, data);
    state.push(row);
    Ok(1)
}

fn collection_data(state: &mut LuaState, id: i32, data: &Conduit) -> Val {
    let row = create_table(state);
    for (key, value) in [
        ("conduitID", f64::from(id)),
        ("conduitRank", f64::from(data.rank)),
        ("conduitItemLevel", f64::from(data.item_level)),
        ("conduitType", f64::from(data.conduit_type)),
        ("conduitSpecSetID", f64::from(data.spec_set_id)),
        ("conduitItemID", f64::from(data.item_id)),
    ] {
        table_set_static(state, row, key, Val::Num(value));
    }
    let specs = ids_table(state, &data.spec_ids);
    table_set_static(state, row, "conduitSpecIDs", specs);
    row
}

fn unselected_pending(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let view = &sim.soulbind_view;
    // Enum.SoulbindNodeState.Unselected = 1.
    let pending = view.trees.get(&id).is_some_and(|tree| {
        tree.nodes
            .iter()
            .any(|node| node.state == 1 && view.pending_conduits.contains_key(&node.id))
    });
    drop(sim);
    state.push(Val::Bool(pending));
    Ok(1)
}

#[derive(Clone, Copy)]
struct CommittedSocket {
    node: i32,
    before: (i32, i32),
    after: (i32, i32),
}

impl SoulbindView {
    fn commit(&mut self, id: i32) -> Vec<CommittedSocket> {
        if !self.can_modify {
            return Vec::new();
        }
        let Some(tree) = self.trees.get_mut(&id).filter(|tree| tree.editable) else {
            return Vec::new();
        };
        let changes = tree
            .nodes
            .iter_mut()
            .filter_map(|node| {
                let conduit = self.pending_conduits.remove(&node.id)?;
                let before = (node.conduit_id, node.conduit_rank);
                let rank = self.conduits.get(&conduit).map_or(0, |data| data.rank);
                node.conduit_id = conduit;
                node.conduit_rank = rank;
                Some(CommittedSocket {
                    node: node.id,
                    before,
                    after: (conduit, rank),
                })
            })
            .collect();
        self.pending_soulbind_ids.retain(|pending| *pending != id);
        changes
    }
}

fn commit_pending(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let changes = borrow_state_mut(state)?.soulbind_view.commit(id);
    for change in changes {
        if change.before.0 != 0 {
            notify_committed(
                state,
                "SOULBIND_CONDUIT_UNINSTALLED",
                change.node,
                change.before,
            )?;
        }
        if change.after.0 != 0 {
            notify_committed(
                state,
                "SOULBIND_CONDUIT_INSTALLED",
                change.node,
                change.after,
            )?;
        }
    }
    Ok(0)
}

fn notify_committed(
    state: &mut LuaState,
    event: &str,
    node: i32,
    conduit: (i32, i32),
) -> LuaResult<()> {
    let data = create_table(state);
    table_set_static(state, data, "conduitID", Val::Num(f64::from(conduit.0)));
    table_set_static(state, data, "conduitRank", Val::Num(f64::from(conduit.1)));
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        state,
        event,
        &[Val::Num(f64::from(node)), data],
    )
}
