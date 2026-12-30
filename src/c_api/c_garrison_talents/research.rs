//! `C_Garrison.ResearchTalent`. The simulated server answers at once; its rules are INFERRED.

use super::model::{ActiveResearch, Rank, TalentProgress, TalentView};
use super::{catalog, lookup_talent, lookup_tree};
use crate::c_api::c_player_interaction_manager::{
    COVENANT_SANCTUM_INTERACTION, GARRISON_TALENT_INTERACTION,
};
use crate::c_api::garrison_values::pay;
use crate::c_api::number_argument::{NumberKind, read_usage_number};
use crate::lua_api::globals::real::merchant_purchases::Cost;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::state::SimState;
use crate::server_time::server_time_seconds;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The original UI shows the gold cost of a rank with the gold icon.
const COPPER_PER_GOLD: u64 = 10_000;

struct Order {
    garrison_type: i64,
    tree_id: i64,
    talent_id: i64,
    duration: i64,
    copper: u64,
    costs: Vec<Cost>,
}

/// `ResearchTalent(talentID, rank [, flag])`. VERIFIED (answer 523-E): no results. The meaning of
/// the flag is UNKNOWN.
pub(super) fn research_talent(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: C_Garrison.ResearchTalent(garrTalentID, garrTalentRank)";
    let id = read_usage_number(state, 1, NumberKind::Int32, usage)? as i64;
    let rank = read_usage_number(state, 2, NumberKind::Int32, usage)? as i64;
    let order = find_order(&*borrow_state(state)?, id, rank);
    let Some(order) = order else {
        return Ok(0);
    };
    if pay(state, order.copper, &order.costs)? {
        begin(state, &order)?;
    }
    Ok(0)
}

/// The talent NPC or the Sanctum is open, the rank is the next one, the host does not call the
/// talent unavailable, and the tree has no other research.
fn find_order(sim: &SimState, id: i64, rank: i64) -> Option<Order> {
    let open = &sim.active_player_interactions;
    let is_open = [GARRISON_TALENT_INTERACTION, COVENANT_SANCTUM_INTERACTION]
        .iter()
        .any(|kind| open.contains(kind));
    let now = sim.garrison_talents.progress.now(sim.clock_elapsed());
    let talent = lookup_talent(sim, id, now)?;
    let is_next = rank == talent.progress.rank + 1;
    let is_available = talent.progress.availability.unwrap_or(0) == 0;
    let tree_id = talent.row.tree_id;
    if !(is_open && is_next && is_available) || is_researching(sim, tree_id) {
        return None;
    }
    let row = talent.next_rank()?;
    Some(Order {
        garrison_type: catalog(sim).tree(tree_id)?.0.garrison_type,
        tree_id,
        talent_id: id,
        duration: row.duration,
        copper: row.gold_cost as u64 * COPPER_PER_GOLD,
        costs: currency_costs(row),
    })
}

fn currency_costs(row: &Rank) -> Vec<Cost> {
    let costs = row.costs.iter();
    costs
        .map(|cost| Cost::Currency(cost.currency_type as u32, cost.currency_quantity as u32))
        .collect()
}

fn is_researching(sim: &SimState, tree_id: i64) -> bool {
    let talents = lookup_tree(sim, tree_id).map_or_else(Vec::new, |(_, _, talents)| talents);
    talents.iter().any(TalentView::is_being_researched)
}

/// A rank without a research time comes at once.
fn begin(state: &mut LuaState, order: &Order) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        let elapsed = sim.clock_elapsed();
        let snapshot = &mut sim.garrison_talents.progress;
        if snapshot.observed_at == 0 {
            snapshot.observed_at = server_time_seconds() as i64;
            snapshot.clock_elapsed = elapsed;
        }
        let now = snapshot.now(elapsed);
        let progress = snapshot.talents.entry(order.talent_id).or_default();
        progress.finish_own_research(now);
        advance(progress, order.duration, now);
    }
    let number = |value: i64| Val::Num(value as f64);
    let garrison_type = number(order.garrison_type);
    if order.duration == 0 {
        return dispatch_event_now(state, "GARRISON_TALENT_UPDATE", &[garrison_type]);
    }
    let args = [
        garrison_type,
        number(order.tree_id),
        number(order.talent_id),
    ];
    dispatch_event_now(state, "GARRISON_TALENT_RESEARCH_STARTED", &args)
}

fn advance(progress: &mut TalentProgress, duration: i64, now: i64) {
    if duration == 0 {
        progress.rank += 1;
        return;
    }
    progress.active_research = Some(ActiveResearch {
        start_time: now,
        duration,
        gives_rank: true,
    });
}
