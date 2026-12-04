//! Match-type predicates of the current PvP instance (PvpInfoDocumentation,
//! byte-identical Retail/Forever blocks). Original consumers: GroupFrameVisibility
//! (`IsInBrawl`), QueueStatusFrame (`IsInBrawl`/`IsSoloShuffle`), Timer.lua and
//! NamePlateClassificationFrame (`IsPVPMap`) and Blizzard_PVPMatch
//! (`IsMatchFactional`). Arena and battleground presence read the existing
//! `A_Admin.SetBattlefieldArena` / `A_Admin.SetInstanceInfo(…, "pvp", …)` inputs;
//! brawl, solo-shuffle and factional flags come from `A_Admin.SetPvPMatch`.
//! INFERRED (R9-9): a PvP map is an arena or battleground; world PvP zones are unmodeled.

use super::helpers::ensure_namespace;
use crate::lua_api::SimState;
use crate::lua_api::globals::real::admin_fields as fields;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

mod scoreboard;
pub(crate) use scoreboard::{Scoreboard, active_match_state};

#[derive(Debug, Default, Clone, Copy)]
pub struct PvpMatchFlags {
    pub brawl: bool,
    pub solo_shuffle: bool,
    pub factional: bool,
}

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_PvP")?;
    let queries: &[(&str, rilua::vm::closure::RustFn)] = &[
        ("IsArena", |state| push(state, is_arena)),
        ("IsBattleground", |state| push(state, is_battleground)),
        ("IsPVPMap", |state| push(state, on_pvp_map)),
        ("IsInBrawl", |state| {
            push(state, |sim| on_pvp_map(sim) && sim.pvp_match.brawl)
        }),
        ("IsSoloShuffle", |state| {
            push(state, |sim| is_arena(sim) && sim.pvp_match.solo_shuffle)
        }),
        ("IsMatchFactional", |state| {
            push(state, |sim| on_pvp_map(sim) && sim.pvp_match.factional)
        }),
    ];
    for &(name, query) in queries {
        table_set_rust_fn_static(state, namespace, name, query)?;
    }
    register_match_projections(state, namespace)?;
    scoreboard::register(state, namespace)
}

fn register_match_projections(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // VERIFIED: Retail and Forever PvpInfoDocumentation.lua:145,969.
    table_set_rust_fn_static(
        state,
        namespace,
        "GetActiveMatchWinner",
        active_match_winner,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "IsInRatedMatchWithDeserterPenalty",
        deserter_penalty,
    )
}

fn deserter_penalty(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED (R88h174): the native query reads the stored flag, not match stage.
    push(state, |sim| sim.scoreboard.rated_deserter_penalty)
}

fn active_match_winner(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let winner = sim
        .scoreboard
        .is_complete()
        .then_some(sim.pvp_match_winner)
        .flatten();
    drop(sim);
    state.push(winner.map_or(Val::Nil, |winner| Val::Num(winner.into())));
    Ok(1)
}

fn push(state: &mut LuaState, read: fn(&SimState) -> bool) -> LuaResult<u32> {
    let value = read(&*borrow_state(state)?);
    state.push(Val::Bool(value));
    Ok(1)
}

fn is_arena(sim: &SimState) -> bool {
    sim.world.battlefield_arena
}

fn is_battleground(sim: &SimState) -> bool {
    sim.world.in_instance && sim.world.instance_type == "pvp"
}

fn on_pvp_map(sim: &SimState) -> bool {
    is_arena(sim) || is_battleground(sim)
}

/// `A_Admin.SetPvPMatch({brawl=, soloShuffle=, factional=})`.
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    let builder = scoreboard::register_admin(builder)?;
    builder
        .set_function("SetBattlefieldWinner", set_battlefield_winner)?
        .set_function("SetPvPMatch", |state| {
            const API: &str = "A_Admin.SetPvPMatch";
            let table = match stack_val(state, 1) {
                table @ Val::Table(_) => table,
                _ => return Err(runtime_error(format!("{API} expects an info table"))),
            };
            let flags = PvpMatchFlags {
                brawl: fields::boolean(state, table, API, "brawl")?,
                solo_shuffle: fields::boolean(state, table, API, "soloShuffle")?,
                factional: fields::boolean(state, table, API, "factional")?,
            };
            borrow_state_mut(state)?.pvp_match = flags;
            Ok(0)
        })
}

fn set_battlefield_winner(state: &mut LuaState) -> LuaResult<u32> {
    let winner = Option::<i32>::from_stack(state, 1)?;
    borrow_state_mut(state)?.pvp_match_winner = winner;
    Ok(0)
}
