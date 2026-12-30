//! The four requests of the PvP window to the server, and their replies (answer 537, part 3).
//! VERIFIED on Mists and Retail: no Lua values, and a limit for each request. INFERRED: the server
//! answers each request, and the other clients do the same.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::timer_layout::defer_rust_event;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, RustFn, Val};

const BURST_LIMIT: u32 = 5;
const BURST_SECONDS: f64 = 2.0;

/// Counts the calls of one request, also the refused ones.
#[derive(Debug, Clone, Copy)]
struct Burst {
    calls: u32,
    started: f64,
}

/// The first call starts a new burst.
impl Default for Burst {
    fn default() -> Self {
        Self {
            calls: BURST_LIMIT,
            started: f64::NEG_INFINITY,
        }
    }
}

impl Burst {
    fn allows(&mut self, now: f64) -> bool {
        if self.calls >= BURST_LIMIT && now - self.started >= BURST_SECONDS {
            *self = Self {
                calls: 0,
                started: now,
            };
        }
        self.calls += 1;
        self.calls <= BURST_LIMIT
    }
}

#[derive(Debug, Default)]
pub(crate) struct PvpRequestBursts {
    rated_info: Burst,
    rewards: Burst,
    options: Burst,
    random_battleground: Burst,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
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
    let burst = |bursts: &mut PvpRequestBursts| &mut bursts.rated_info;
    request(state, burst, reply_rated_info, "PVP_RATED_STATS_UPDATE")
}

fn reply_rated_info(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "PVP_RATED_STATS_UPDATE", &[])?;
    Ok(0)
}

fn request_rewards(state: &mut LuaState) -> LuaResult<u32> {
    let burst = |bursts: &mut PvpRequestBursts| &mut bursts.rewards;
    request(state, burst, reply_rewards, "PVP_REWARDS_UPDATE")
}

fn reply_rewards(state: &mut LuaState) -> LuaResult<u32> {
    dispatch_event_now(state, "PVP_REWARDS_UPDATE", &[])?;
    Ok(0)
}

fn request_options(state: &mut LuaState) -> LuaResult<u32> {
    let burst = |bursts: &mut PvpRequestBursts| &mut bursts.options;
    request(state, burst, reply_options, "PVP_TYPES_ENABLED")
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
    let burst = |bursts: &mut PvpRequestBursts| &mut bursts.random_battleground;
    request(
        state,
        burst,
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
