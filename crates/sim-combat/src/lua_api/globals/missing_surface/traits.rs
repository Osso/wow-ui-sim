#[cfg(modern_retail_api)]
use super::ensure_namespace;
use super::set_table_array;
use crate::c_api::forever_talents::{currency_budget, legacy_tree};
use crate::c_api::inspect_talents;
use crate::lua_api::globals::hero_talents;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, create_table_with_capacity,
    table_set,
};
use crate::lua_api::talent_state;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::traits::{
    TRAIT_COND_DB, TRAIT_CURRENCY_DB, TRAIT_DEFINITION_DB, TRAIT_ENTRY_DB, TRAIT_NODE_DB,
    TRAIT_SUBTREE_DB, TRAIT_TREE_DB, TraitEdgeInfo,
};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::missing_surface::traits::MUTUALLY_EXCLUSIVE;
use sim_base::lua_api::globals::missing_surface::traits::REQUIRED_FOR_AVAILABILITY;
use sim_base::lua_api::globals::missing_surface::traits::SUFFICIENT_FOR_AVAILABILITY;
use sim_base::lua_api::globals::missing_surface::traits::class_talent_tree_for_spec;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::lua_api::globals::missing_surface::traits::committed_overrides;
use sim_base::lua_api::globals::missing_surface::traits::config_loadout;
#[cfg(modern_retail_api)]
use sim_base::lua_api::globals::missing_surface::traits::current_spec_id_from_sim;
#[cfg(any(
    feature = "base-spell-relationships",
    modern_retail_api,
    not(feature = "client-wrath")
))]
pub(crate) use sim_base::lua_api::globals::missing_surface::traits::player_spec_id;
use sim_base::lua_api::globals::missing_surface::traits::{
    DELVES_COMPANION_CONFIG_ID, edit_config,
};
use std::collections::HashMap;
use std::sync::LazyLock;

pub mod c_traits;
#[cfg(modern_retail_api)]
pub mod class_talents;
pub mod conditions;
pub mod configs;
mod gates;
mod notices;
pub mod purchase;
pub mod ranks;
pub mod refund;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub mod refund_all;
use configs::{GENERIC_CONFIG_ID, GENERIC_TRAIT_TREE_ID, VIEW_CONFIG_ID};
use ranks::{ConfigRanks, entry_max_ranks};

pub type LuaTableRef = rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>;
const ACTIVE_ENTRY_HASH_FIELDS: usize = 2;
const VISIBLE_EDGE_HASH_FIELDS: usize = 4;
const NODE_INFO_HASH_FIELDS: usize = 29;

fn push_u32_array(state: &mut LuaState, values: impl IntoIterator<Item = u32>) -> Val {
    let table = create_table(state);
    for (index, value) in values.into_iter().enumerate() {
        set_table_array(state, table, index as i64 + 1, Val::Num(value as f64));
    }
    table
}

#[cfg(any(modern_retail_api, feature = "client-mists"))]
fn push_i32_array(state: &mut LuaState, values: impl IntoIterator<Item = i32>) -> Val {
    let table = create_table(state);
    for (index, value) in values.into_iter().enumerate() {
        set_table_array(state, table, index as i64 + 1, Val::Num(value as f64));
    }
    table
}

const TREE_HASH_VALUE_MIXER: u32 = 0x9E37_79B9;
const TREE_HASH_LANE_MIXER: u32 = 0x85EB_CA6B;
const TREE_HASH_INITIAL_LANES: [u32; 4] = [0xC2B2_AE35, 0x27D4_EB2F, 0x1656_67B1, 0x85EB_CA77];

fn mix_tree_hash_lane(lane: &mut u32, value: u32) {
    *lane ^= value.wrapping_mul(TREE_HASH_VALUE_MIXER);
    *lane = lane.rotate_left(7).wrapping_mul(TREE_HASH_LANE_MIXER);
}

fn trait_tree_hash_bytes(tree: &crate::traits::TraitTreeInfo) -> [u8; 16] {
    let mut lanes = TREE_HASH_INITIAL_LANES;
    mix_tree_hash_lane(&mut lanes[0], tree.id);
    mix_tree_hash_lane(&mut lanes[1], tree.first_node_id);
    mix_tree_hash_lane(&mut lanes[2], tree.flags);
    mix_tree_hash_lane(&mut lanes[3], tree.node_ids.len() as u32);
    mix_tree_hash_lane(&mut lanes[0], tree.currency_ids.len() as u32);

    let lane_count = lanes.len();
    for (index, &node_id) in tree.node_ids.iter().enumerate() {
        mix_tree_hash_lane(&mut lanes[index % lane_count], node_id);
    }
    for (index, &currency_id) in tree.currency_ids.iter().enumerate() {
        mix_tree_hash_lane(&mut lanes[(index + 1) % lane_count], currency_id);
    }

    let mut bytes = [0u8; 16];
    for (index, lane) in lanes.into_iter().enumerate() {
        bytes[index * 4..index * 4 + 4].copy_from_slice(&lane.to_le_bytes());
    }
    bytes
}

fn check_edge_requirements(node: &crate::traits::TraitNodeInfo, ranks: ConfigRanks) -> bool {
    edge_requirements_met(node.edges.iter().map(|edge| {
        let start = TRAIT_NODE_DB.get(&edge.source_node_id);
        let is_active = start.is_some_and(|start| ranks.is_edge_active(edge.edge_type, start));
        (edge.edge_type, is_active)
    }))
}

/// The rule for the incoming edges of a node, each as (type, is active).
fn edge_requirements_met(incoming: impl Iterator<Item = (u32, bool)>) -> bool {
    let mut has_sufficient = false;
    let mut any_sufficient_active = false;
    for (edge_type, is_active) in incoming {
        match edge_type {
            REQUIRED_FOR_AVAILABILITY if !is_active => return false,
            MUTUALLY_EXCLUSIVE if is_active => return false,
            SUFFICIENT_FOR_AVAILABILITY => {
                has_sufficient = true;
                any_sufficient_active |= is_active;
            }
            _ => {}
        }
    }
    !has_sufficient || any_sufficient_active
}

fn max_points_for_currency(currency_id: u32) -> u32 {
    let Some(currency) = TRAIT_CURRENCY_DB.get(&currency_id) else {
        return 0;
    };
    match currency.flags {
        4 => 31,
        8 => 30,
        _ => 0,
    }
}

const HERO_TALENT_POINT_BUDGET: u32 = 11;

fn check_has_currency(node_id: u32, state: &crate::lua_api::SimState) -> bool {
    let Some(&currency_id) = state.talents.node_currency_map.get(&node_id) else {
        return true;
    };
    let spent = state.talents.spent_for_currency(currency_id);
    if let Some(budget) = currency_budget(state, currency_id) {
        return spent < budget;
    }
    let max_points = max_points_for_currency(currency_id);
    max_points == 0 || spent < max_points
}

/// The rank counts of `GetNodeInfo`.
#[derive(Clone, Copy, Default)]
struct RankCounts {
    purchased: u32,
    /// Purchased and granted.
    owned: u32,
    /// The owned ranks within `maxRanks`.
    active: u32,
}

fn rank_counts_for_config(state: &LuaState, config: i32, node: Option<u32>) -> RankCounts {
    let node = node.and_then(|id| TRAIT_NODE_DB.get(&id));
    let (Some(node), Ok(sim)) = (node, borrow_state(state)) else {
        return RankCounts::default();
    };
    let ranks = ConfigRanks::of_config(&sim, config);
    let owned = ranks.owned(node);
    RankCounts {
        purchased: ranks.purchased(node),
        owned,
        active: owned.min(ranks.max_ranks(node)),
    }
}

fn config_hero_subtree(sim: &crate::lua_api::SimState, config: i32) -> Option<u32> {
    ConfigRanks::of_config(sim, config).hero_subtree()
}

fn push_node_active_entry(
    state: &mut LuaState,
    info: Val,
    lookup_node_id: Option<u32>,
    config: i32,
) {
    let entry_id = active_entry_for_config(state, lookup_node_id, config);
    let Some(entry_id) = entry_id else {
        table_set(state, info, "activeEntry", Val::Nil);
        return;
    };

    let rank = rank_counts_for_config(state, config, lookup_node_id).active;
    let preview_rank = if cfg!(feature = "retail-12-1-5") {
        rank.max(1)
    } else {
        rank
    };
    push_entry_rank(state, info, "activeEntry", entry_id, preview_rank);
    if cfg!(feature = "retail-12-1-5") {
        push_next_entry_rank(state, info, lookup_node_id, entry_id, rank);
    }
}

fn active_entry_for_config(
    state: &LuaState,
    lookup_node_id: Option<u32>,
    config: i32,
) -> Option<u32> {
    borrow_state(state).ok().and_then(|sim| {
        let selections = config_loadout(&sim, config)
            .map_or(&sim.talents.node_selections, |loadout| {
                &loadout.node_selections
            });
        lookup_node_id
            .and_then(|id| selections.get(&id).copied())
            .or_else(|| {
                lookup_node_id
                    .and_then(|id| TRAIT_NODE_DB.get(&id))
                    .and_then(|node| matches!(node.node_type, 0 | 1).then_some(node.entry_ids[0]))
            })
    })
}

fn push_entry_rank(state: &mut LuaState, info: Val, key: &str, entry_id: u32, rank: u32) {
    let entry = create_table_with_capacity(state, ACTIVE_ENTRY_HASH_FIELDS);
    table_set(state, entry, "entryID", Val::Num(entry_id as f64));
    table_set(state, entry, "rank", Val::Num(rank as f64));
    table_set(state, info, key, entry);
}

fn push_next_entry_rank(
    state: &mut LuaState,
    info: Val,
    node_id: Option<u32>,
    entry_id: u32,
    rank: u32,
) {
    let Some(node) = node_id.and_then(|id| TRAIT_NODE_DB.get(&id)) else {
        return;
    };
    if rank > 0 && node.entry_ids.len() == 1 && rank < entry_max_ranks(entry_id) {
        push_entry_rank(state, info, "nextEntry", entry_id, rank + 1);
    }
}

fn push_node_rank_fields(
    state: &mut LuaState,
    info: Val,
    lookup_node_id: Option<u32>,
    config: i32,
) {
    let counts = rank_counts_for_config(state, config, lookup_node_id);
    let rank_val = Val::Num(f64::from(counts.purchased));
    table_set(state, info, "ranksPurchased", rank_val);
    let current = Val::Num(f64::from(counts.owned));
    table_set(state, info, "currentRank", current);
    let active = Val::Num(f64::from(counts.active));
    table_set(state, info, "activeRank", active);
    let increased = if cfg!(feature = "retail-12-1-5") {
        Val::Num(0.0)
    } else {
        rank_val
    };
    table_set(state, info, "ranksIncreased", increased);
    let entry_ranks_increased = create_table(state);
    table_set(
        state,
        info,
        "entryIDToRanksIncreased",
        entry_ranks_increased,
    );
}

fn push_node_array_fields(state: &mut LuaState, info: Val, node: &crate::traits::TraitNodeInfo) {
    let entry_ids = push_u32_array(state, node.entry_ids.iter().copied());
    table_set(state, info, "entryIDs", entry_ids);

    let condition_ids = push_u32_array(state, node.cond_ids.iter().copied());
    table_set(state, info, "conditionIDs", condition_ids);

    let group_ids = push_u32_array(state, node.group_ids.iter().copied());
    table_set(state, info, "groupIDs", group_ids);
}

/// An edge that starts at a node: the child node, and the row that the child holds.
type OutEdge = (u32, &'static TraitEdgeInfo);

/// The edges by start node, ordered by child node. The rows list them at the child.
/// Native keeps the row order of `TraitEdge` (INFERRED); our rows do not hold the edge ID.
static OUT_EDGES: LazyLock<HashMap<u32, Vec<OutEdge>>> = LazyLock::new(|| {
    let mut out_edges: HashMap<u32, Vec<OutEdge>> = HashMap::new();
    for node in TRAIT_NODE_DB.values() {
        for edge in node.edges {
            let edges = out_edges.entry(edge.source_node_id).or_default();
            edges.push((node.id, edge));
        }
    }
    for edges in out_edges.values_mut() {
        edges.sort_by_key(|&(child, _)| child);
    }
    out_edges
});

/// A `TraitOutEdgeInfo` row.
struct VisibleEdge {
    target: u32,
    row: &'static TraitEdgeInfo,
    is_active: bool,
}

/// The edges to the visible talents that this node unlocks; none when the node is not visible.
fn visible_edges(node: &crate::traits::TraitNodeInfo, ranks: ConfigRanks) -> Vec<VisibleEdge> {
    if !ranks.character.sees(node) {
        return Vec::new();
    }
    let out_edges = OUT_EDGES.get(&node.id).map_or(&[][..], Vec::as_slice);
    out_edges
        .iter()
        .filter(|(child, _)| {
            let child = TRAIT_NODE_DB.get(child);
            child.is_some_and(|child| ranks.character.sees(child))
        })
        .map(|&(target, row)| VisibleEdge {
            target,
            row,
            is_active: ranks.is_edge_active(row.edge_type, node),
        })
        .collect()
}

fn push_node_visible_edges(state: &mut LuaState, info: Val, edges: &[VisibleEdge]) {
    let visible_edges = create_table(state);
    for (index, edge) in edges.iter().enumerate() {
        let edge_info = create_table_with_capacity(state, VISIBLE_EDGE_HASH_FIELDS);
        for (key, value) in [
            ("targetNode", edge.target),
            ("type", edge.row.edge_type),
            ("visualStyle", edge.row.visual_style),
        ] {
            table_set(state, edge_info, key, Val::Num(f64::from(value)));
        }
        table_set(state, edge_info, "isActive", Val::Bool(edge.is_active));
        set_table_array(state, visible_edges, index as i64 + 1, edge_info);
    }
    table_set(state, info, "visibleEdges", visible_edges);
}

#[derive(Default)]
struct NodeDbRuntimeFields {
    has_free_rank: bool,
    can_refund_rank: bool,
    max_ranks: u32,
    total_max_ranks: u32,
    ranked_entries: Vec<u32>,
    active_hero_subtree: Option<u32>,
    is_visible: bool,
    is_available: bool,
    meets_edge_requirements: bool,
    has_currency: bool,
    visible_edges: Vec<VisibleEdge>,
}

fn node_db_runtime_fields(
    state: &LuaState,
    lookup_node_id: Option<u32>,
    node: &crate::traits::TraitNodeInfo,
    config_id: i32,
) -> NodeDbRuntimeFields {
    let Ok(sim) = borrow_state(state) else {
        return NodeDbRuntimeFields {
            is_visible: true,
            has_currency: true,
            ..Default::default()
        };
    };
    if inspect_talents::loadout_for_config(&sim, config_id).is_some() {
        return inspect_node_runtime_fields(&sim, config_id, node);
    }
    let ranks = ConfigRanks::of_config(&sim, config_id);
    NodeDbRuntimeFields {
        has_free_rank: ranks.has_free_rank(node),
        can_refund_rank: ranks.can_refund(node),
        max_ranks: ranks.max_ranks(node),
        total_max_ranks: ranks.total_max_ranks(node),
        ranked_entries: ranks.ranked_entries(node),
        active_hero_subtree: ranks.hero_subtree(),
        is_visible: ranks.character.sees(node),
        is_available: ranks.character.is_available(node),
        meets_edge_requirements: check_edge_requirements(node, ranks),
        has_currency: lookup_node_id.is_none_or(|id| check_has_currency(id, &sim)),
        visible_edges: visible_edges(node, ranks),
    }
}

fn inspect_node_runtime_fields(
    sim: &crate::lua_api::SimState,
    config: i32,
    node: &crate::traits::TraitNodeInfo,
) -> NodeDbRuntimeFields {
    let ranks = ConfigRanks::of_config(sim, config);
    NodeDbRuntimeFields {
        has_free_rank: ranks.has_free_rank(node),
        can_refund_rank: ranks.can_refund(node),
        max_ranks: ranks.max_ranks(node),
        total_max_ranks: ranks.total_max_ranks(node),
        ranked_entries: ranks.ranked_entries(node),
        active_hero_subtree: ranks.hero_subtree(),
        is_visible: ranks.character.sees(node),
        meets_edge_requirements: check_edge_requirements(node, ranks),
        visible_edges: visible_edges(node, ranks),
        ..Default::default()
    }
}

fn push_node_db_fields(
    state: &mut LuaState,
    info: Val,
    config_id: i32,
    lookup_node_id: Option<u32>,
) {
    let Some(node) = lookup_node_id.and_then(|id| TRAIT_NODE_DB.get(&id)) else {
        push_missing_node_db_fields(state, info);
        return;
    };

    let runtime = node_db_runtime_fields(state, lookup_node_id, node, config_id);
    push_existing_node_db_fields(state, info, node, runtime);
}

fn push_existing_node_db_fields(
    state: &mut LuaState,
    info: Val,
    node: &crate::traits::TraitNodeInfo,
    runtime: NodeDbRuntimeFields,
) {
    let can_purchase_rank = runtime.has_free_rank
        && runtime.is_visible
        && runtime.is_available
        && runtime.meets_edge_requirements
        && runtime.has_currency;

    table_set(state, info, "posX", Val::Num(node.pos_x as f64));
    table_set(state, info, "posY", Val::Num(node.pos_y as f64));
    table_set(state, info, "type", Val::Num(node.node_type as f64));
    table_set(state, info, "flags", Val::Num(node.flags as f64));
    push_node_array_fields(state, info, node);
    push_committed_rank_entry_ids(state, info, &runtime);
    for (key, ranks) in [
        ("maxRanks", runtime.max_ranks),
        ("totalMaxRanks", runtime.total_max_ranks),
    ] {
        table_set(state, info, key, Val::Num(f64::from(ranks)));
    }
    push_node_availability_fields(state, info, can_purchase_rank, &runtime);
    push_node_subtree_fields(state, info, node.sub_tree_id, runtime.active_hero_subtree);
    push_node_visible_edges(state, info, &runtime.visible_edges);
}

fn push_committed_rank_entry_ids(state: &mut LuaState, info: Val, runtime: &NodeDbRuntimeFields) {
    let entry_ids = push_u32_array(state, runtime.ranked_entries.iter().copied());
    table_set(state, info, "entryIDsWithCommittedRanks", entry_ids);
}

fn push_node_availability_fields(
    state: &mut LuaState,
    info: Val,
    can_purchase_rank: bool,
    runtime: &NodeDbRuntimeFields,
) {
    table_set(state, info, "isVisible", Val::Bool(runtime.is_visible));
    table_set(state, info, "isAvailable", Val::Bool(runtime.is_available));
    table_set(state, info, "isDisplayError", Val::Bool(false));
    table_set(state, info, "canPurchaseRank", Val::Bool(can_purchase_rank));
    table_set(
        state,
        info,
        "canRefundRank",
        Val::Bool(runtime.can_refund_rank),
    );
    table_set(
        state,
        info,
        "meetsEdgeRequirements",
        Val::Bool(runtime.is_visible && runtime.meets_edge_requirements),
    );
    table_set(state, info, "isCascadeRepurchasable", Val::Bool(false));
    table_set(state, info, "cascadeRepurchaseEntryID", Val::Nil);
}

fn push_node_subtree_fields(
    state: &mut LuaState,
    info: Val,
    sub_tree_id: u32,
    active_hero_subtree: Option<u32>,
) {
    if sub_tree_id == 0 {
        table_set(state, info, "subTreeID", Val::Nil);
        table_set(state, info, "subTreeActive", Val::Nil);
        return;
    }

    table_set(state, info, "subTreeID", Val::Num(sub_tree_id as f64));
    let sub_tree_active = active_hero_subtree == Some(sub_tree_id);
    table_set(state, info, "subTreeActive", Val::Bool(sub_tree_active));
}

fn push_missing_node_db_fields(state: &mut LuaState, info: Val) {
    table_set(state, info, "posX", Val::Num(0.0));
    table_set(state, info, "posY", Val::Num(0.0));
    table_set(state, info, "type", Val::Num(0.0));
    table_set(state, info, "flags", Val::Num(0.0));
    push_empty_node_id_arrays(state, info);
    table_set(state, info, "maxRanks", Val::Num(0.0));
    table_set(state, info, "totalMaxRanks", Val::Num(0.0));
    push_missing_node_status_fields(state, info);
    table_set(state, info, "subTreeID", Val::Nil);
    table_set(state, info, "subTreeActive", Val::Nil);
}

fn push_empty_node_id_arrays(state: &mut LuaState, info: Val) {
    let entry_ids = create_table(state);
    table_set(state, info, "entryIDs", entry_ids);
    let entry_ids_with_committed_ranks = create_table(state);
    table_set(
        state,
        info,
        "entryIDsWithCommittedRanks",
        entry_ids_with_committed_ranks,
    );
    let condition_ids = create_table(state);
    table_set(state, info, "conditionIDs", condition_ids);
    let group_ids = create_table(state);
    table_set(state, info, "groupIDs", group_ids);
    let visible_edges = create_table(state);
    table_set(state, info, "visibleEdges", visible_edges);
}

fn push_missing_node_status_fields(state: &mut LuaState, info: Val) {
    table_set(state, info, "isVisible", Val::Bool(false));
    table_set(state, info, "isAvailable", Val::Bool(false));
    table_set(state, info, "isDisplayError", Val::Bool(false));
    table_set(state, info, "canPurchaseRank", Val::Bool(false));
    table_set(state, info, "canRefundRank", Val::Bool(false));
    table_set(state, info, "meetsEdgeRequirements", Val::Bool(false));
    table_set(state, info, "isCascadeRepurchasable", Val::Bool(false));
    table_set(state, info, "cascadeRepurchaseEntryID", Val::Nil);
}

fn push_node_info(state: &mut LuaState, config_id: i32, node_id: i32) -> Val {
    let info = create_table_with_capacity(state, NODE_INFO_HASH_FIELDS);
    table_set(state, info, "ID", Val::Num(node_id as f64));
    table_set(state, info, "id", Val::Num(node_id as f64));
    let lookup_node_id = u32::try_from(node_id).ok();
    push_node_active_entry(state, info, lookup_node_id, config_id);
    push_node_rank_fields(state, info, lookup_node_id, config_id);
    push_node_db_fields(state, info, config_id, lookup_node_id);
    info
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn trait_tree_id_for_saved(state: &LuaState, config_id: i32) -> Option<u32> {
    trait_tree_id_for_config(state, config_id)
}

fn trait_tree_id_for_config(state: &LuaState, config_id: i32) -> Option<u32> {
    if legacy_tree(config_id as u32) {
        return Some(config_id as u32);
    }
    if config_id == DELVES_COMPANION_CONFIG_ID {
        let sim = borrow_state(state).ok()?;
        let catalog = &sim.scenario_observations.interaction_catalog;
        let row = catalog
            .current_companion_id
            .and_then(sim_base::friendships::companion);
        return row.map(|row| row.trait_tree);
    }

    if config_id == GENERIC_CONFIG_ID {
        return Some(GENERIC_TRAIT_TREE_ID);
    }

    let sim = borrow_state(state).ok()?;
    if config_id == VIEW_CONFIG_ID {
        return sim
            .talents
            .view_spec_id
            .and_then(class_talent_tree_for_spec);
    }
    talent_state::seeded_config_spec_id(config_id)
        .and_then(class_talent_tree_for_spec)
        .or_else(|| {
            configs::is_loaded_combat_config(&sim, config_id)
                .then(|| class_talent_tree_for_spec(sim.talents.active_spec_id))
                .flatten()
        })
}

fn trait_system_flags_for_config(state: &LuaState, config_id: i32) -> u32 {
    trait_tree_id_for_config(state, config_id)
        .and_then(|tree_id| TRAIT_TREE_DB.get(&tree_id))
        .map(|tree| tree.flags)
        .unwrap_or(0)
}

#[cfg(test)]
mod edge_tests;
