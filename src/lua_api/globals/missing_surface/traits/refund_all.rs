//! `C_Traits.RefundAllRanks`; the classic clients do not have it.
use super::c_traits::change_trait_nodes;
use super::ranks::ConfigRanks;
use super::refund::{RankChange, refund_checked};
use crate::lua_api::SimState;
use crate::traits::TRAIT_NODE_DB;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn c_traits_refund_all_ranks(state: &mut LuaState) -> LuaResult<u32> {
    change_trait_nodes(state, refund_all_ranks)
}

/// Rank by rank until the first refusal.
fn refund_all_ranks(sim: &mut SimState, node: u32) -> RankChange {
    let node = TRAIT_NODE_DB.get(&node);
    let ranks = node.map_or(0, |node| ConfigRanks::active(sim).purchased(node));
    refund_checked(sim, node, ranks)
}
