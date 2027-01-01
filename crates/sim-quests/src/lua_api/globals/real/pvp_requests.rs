//! The four requests of the PvP window to the server, and their replies (answer 537, part 3).
//! VERIFIED on Mists and Retail: no Lua values, and a limit for each request. INFERRED: the server
//! answers each request, and the other clients do the same.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::timer_layout::defer_rust_event;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};
use sim_base::lua_api::globals::real::pvp_requests::Burst;
pub(crate) use sim_base::lua_api::globals::real::pvp_requests::PvpRequestBursts;

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    let requests: [(&str, RustFn); 4] = [
        ("RequestRatedInfo", request_rated_info),
        ("RequestPVPRewards", request_rewards),
        ("RequestPVPOptionsEnabled", request_options),
        (
            "RequestRandomBattlegroundInstanceInfo",
            request_random_battleground,
        ),
    ];
    for (name, request) in requests {
        LuaApiMut::register_function(lua, name, request)?;
    }
    Ok(())
}

fn request(
    state: &mut LuaState,
    burst: fn(&mut PvpRequestBursts) -> &mut Burst,
    reply: RustFn,
    event: &'static str,
) -> LuaResult<u32> {
    let is_allowed = {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_elapsed().as_secs_f64();
        burst(&mut sim.pvp_request_bursts).allows(now)
    };
    if is_allowed {
        defer_rust_event(state, reply, event)?;
    }
    Ok(0)
}

fn request_rated_info(state: &mut LuaState) -> LuaResult<u32> {
    request(
        state,
        |bursts| &mut bursts.rated_info,
        reply_rated_info,
        "PVP_RATED_STATS_UPDATE",
    )
}

fn reply_rated_info(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "PVP_RATED_STATS_UPDATE", &[])?;
    Ok(0)
}

fn request_rewards(state: &mut LuaState) -> LuaResult<u32> {
    request(
        state,
        |bursts| &mut bursts.rewards,
        reply_rewards,
        "PVP_REWARDS_UPDATE",
    )
}

fn reply_rewards(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "PVP_REWARDS_UPDATE", &[])?;
    Ok(0)
}

fn request_options(state: &mut LuaState) -> LuaResult<u32> {
    request(
        state,
        |bursts| &mut bursts.options,
        reply_options,
        "PVP_TYPES_ENABLED",
    )
}

/// War games, rated battlegrounds, rated arenas, Solo Shuffle and Battleground Blitz. INFERRED: the
/// server enables the types that the game version has.
fn reply_options(state: &mut LuaState) -> LuaResult<u32> {
    let is_modern = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);
    let has_rated_battlegrounds = is_modern || ACTIVE == ClientProfile::Mists;
    let has_arenas = has_rated_battlegrounds || ACTIVE == ClientProfile::Anniversary;
    let enabled = [
        has_rated_battlegrounds,
        has_rated_battlegrounds,
        has_arenas,
        is_modern,
        is_modern,
    ];
    dispatch_event_now(state, "PVP_TYPES_ENABLED", &enabled.map(Val::Bool))?;
    Ok(0)
}

fn request_random_battleground(state: &mut LuaState) -> LuaResult<u32> {
    request(
        state,
        |bursts| &mut bursts.random_battleground,
        reply_random_battleground,
        "PVPQUEUE_ANYWHERE_SHOW",
    )
}

/// VERIFIED on Retail: one kind of list reply sends this event, the other one `BATTLEFIELDS_SHOW`.
/// INFERRED: the reply to this request is of the first kind, because the stock windows open and
/// change their list on `BATTLEFIELDS_SHOW`.
fn reply_random_battleground(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "PVPQUEUE_ANYWHERE_SHOW", &[])?;
    Ok(0)
}
