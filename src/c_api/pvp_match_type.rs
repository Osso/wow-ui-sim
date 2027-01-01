//! Match-type predicates of the current PvP instance (PvpInfoDocumentation,
//! byte-identical Retail/Forever blocks). Original consumers: GroupFrameVisibility
//! (`IsInBrawl`), QueueStatusFrame (`IsInBrawl`/`IsSoloShuffle`), Timer.lua and
//! NamePlateClassificationFrame (`IsPVPMap`) and Blizzard_PVPMatch
//! (`IsMatchFactional`). Arena and battleground presence read the existing
//! `A_Admin.SetBattlefieldArena` / `A_Admin.SetInstanceInfo(…, "pvp", …)` inputs;
//! brawl, solo-shuffle and factional flags come from `A_Admin.SetPvPMatch`.
//! INFERRED (R9-9): a PvP map is an arena or battleground; world PvP zones are unmodeled.

use super::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::real::admin_fields as fields;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};

mod scoreboard;
pub(crate) use scoreboard::Scoreboard;
#[cfg(modern_retail_api)]
pub(crate) use scoreboard::active_match_state;

pub use crate::lua_api::state_types::data::pvp_fields::PvpMatchFlags;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // Wrath 3.3.5 has the score globals and no `C_PvP`.
    if ACTIVE == ClientProfile::Wrath {
        return scoreboard::register_globals(state);
    }
    let namespace = ensure_namespace(state, "C_PvP")?;
    // VERIFIED: every PvpInfoDocumentation declares these; outside a match both brawl
    // predicates return false.
    let queries: &[(&str, rilua::vm::closure::RustFn)] = &[
        ("IsInBrawl", |state| {
            push(state, |sim| on_pvp_map(sim) && sim.pvp_match.brawl)
        }),
        ("IsSoloShuffle", |state| {
            push(state, |sim| is_arena(sim) && sim.pvp_match.solo_shuffle)
        }),
        ("IsPVPMap", |state| push(state, on_pvp_map)),
    ];
    for &(name, query) in queries {
        table_set_rust_fn_static(state, namespace, name, query)?;
    }
    scoreboard::register(state, namespace)?;
    // VERIFIED: Mists, Era and Anniversary do not declare the other members.
    if !ACTIVE.shares_retail_12_api() {
        return Ok(());
    }
    register_extended_predicates(state, namespace)?;
    register_match_projections(state, namespace)
}

fn register_extended_predicates(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    let queries: &[(&str, rilua::vm::closure::RustFn)] = &[
        ("IsArena", |state| push(state, is_arena)),
        ("IsBattleground", |state| push(state, is_battleground)),
        ("IsMatchFactional", |state| {
            push(state, |sim| on_pvp_map(sim) && sim.pvp_match.factional)
        }),
    ];
    for &(name, query) in queries {
        table_set_rust_fn_static(state, namespace, name, query)?;
    }
    Ok(())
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

fn set_pvp_match_flags(state: &mut LuaState) -> LuaResult<u32> {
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
}

/// `A_Admin.SetPvPMatch({brawl=, soloShuffle=, factional=})`.
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    scoreboard::register_admin(builder.set_function("SetPvPMatch", set_pvp_match_flags)?)?
        .set_function("SetBattlefieldWinner", set_battlefield_winner)
}

fn set_battlefield_winner(state: &mut LuaState) -> LuaResult<u32> {
    let winner = Option::<i32>::from_stack(state, 1)?;
    borrow_state_mut(state)?.pvp_match_winner = winner;
    Ok(0)
}

#[cfg(all(test, not(feature = "client-wrath")))]
const PVP_PREDICATE_PROBE: &str = r##"
        assert(C_PvP.IsInBrawl() == false)
        assert(C_PvP.IsSoloShuffle() == false)
        assert(select("#", C_PvP.GetArenaCrowdControlInfo("player")) == 0)
        A_Admin.SetBattlefieldArena(true)
        A_Admin.SetPvPMatch({ brawl = true, soloShuffle = true, factional = false })
        assert(C_PvP.IsInBrawl() == true)
        assert(C_PvP.IsSoloShuffle() == true)
        A_Admin.SetPvPMatch({ brawl = false, soloShuffle = false, factional = false })
        assert(C_PvP.IsInBrawl() == false)
        A_Admin.SetBattlefieldArena(false)
    "##;

#[cfg(not(feature = "client-wrath"))]
#[test]
fn pvp_predicates_are_state_backed_and_arena_cc_returns_zero_values() {
    crate::lua_api::WowLuaEnv::new()
        .unwrap()
        .exec(PVP_PREDICATE_PROBE)
        .unwrap();
}
