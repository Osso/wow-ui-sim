//! Forever 70707 PlayerInteractionManagerDocumentation.lua:93; PlayerScriptDocumentation.lua:434.
use super::*;
use crate::lua_bridge::TableBuilder;
use rilua::Val;
use rilua::vm::{gc::arena::GcRef, table::Table};

#[derive(Debug, Default)]
pub struct ShardTransfer {
    pending: Option<(String, f64)>,
    pub confirmed: Option<String>,
}

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "ShardTransferConfirm", confirm)?;
    table_set_rust_fn_static(state, state.global, "GetEvictionTimeRemaining", remaining)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetShardTransferOffer", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let destination = String::from_stack(state, 1)?;
    let seconds = f64::from_stack(state, 2)?;
    if destination.is_empty() || !seconds.is_finite() || seconds < 0.0 {
        return Err(rilua::runtime_error("invalid shard offer"));
    }
    let mut sim = borrow_state_mut(state)?;
    let deadline = sim.clock_elapsed().as_secs_f64() + seconds;
    sim.shard_transfer.pending = Some((destination, deadline));
    Ok(0)
}

fn remaining(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let now = sim.clock_elapsed().as_secs_f64();
    let seconds = sim
        .shard_transfer
        .pending
        .as_ref()
        .map_or(0.0, |(_, deadline)| (deadline - now).max(0.0));
    drop(sim);
    state.push(Val::Num(seconds));
    Ok(1)
}

fn confirm(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    // INFERRED: pending destination is consumed once; no remote realm settlement.
    if !sim.player.in_combat
        && let Some((destination, _)) = sim.shard_transfer.pending.take()
    {
        sim.shard_transfer.confirmed = Some(destination);
    }
    Ok(0)
}
