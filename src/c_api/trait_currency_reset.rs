//! Retail SharedTraitsDocumentation.lua:640; reset purchased ranks of one currency.
use crate::lua_api::talent_state::TalentState;

pub(crate) fn reset(
    talents: &mut TalentState,
    config: i32,
    tree: u32,
    currency: u32,
) -> Option<Vec<u32>> {
    if !talents.is_active_config(config) {
        return None;
    }
    let nodes: Vec<_> = talents
        .node_ranks
        .keys()
        .copied()
        .filter(|id| {
            talents.node_currency_map.get(id) == Some(&currency)
                && crate::traits::TRAIT_NODE_DB
                    .get(id)
                    .is_some_and(|node| node.tree_id == tree)
        })
        .collect();
    for &node in &nodes {
        talents.set_node_selection(node, None);
        talents.set_node_rank(node, 0);
    }
    Some(nodes)
}
