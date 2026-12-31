//! The dungeon lock requests. VERIFIED on Mists and Retail (clean room answer 645), INFERRED on the other
//! clients: the world entry requests the player locks itself, and the two functions return whether the call
//! passed the throttle. INFERRED: the requests before one timer tick share one reply, which shows the
//! current lock state of the host. See `docs/specs/default-scenario.md`.
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use std::time::{Duration, Instant};

#[derive(Debug, Default)]
pub struct LfdLockRequestState {
    player_throttle: Throttle,
    party_throttle: Throttle,
    pub connection_present: bool,
    pub reply_pending: bool,
    /// The sent requests: true for the player, false for the party.
    pub submitted_player_flags: Vec<bool>,
}

impl LfdLockRequestState {
    /// Without a connection the client sends nothing.
    fn send(&mut self, player: bool) {
        if self.connection_present {
            self.submitted_player_flags.push(player);
            self.reply_pending = true;
        }
    }

    /// The request of the client at each world entry. It does not count for the throttle.
    pub(crate) fn enter_world(&mut self) {
        self.send(true);
    }
}

/// One call in a second and two in ten seconds. The unit is INFERRED.
#[derive(Debug, Default)]
struct Throttle {
    short: FixedWindow,
    long: FixedWindow,
}

impl Throttle {
    /// A call that only the long window refuses still uses up the short one.
    fn admits(&mut self, now: Instant) -> bool {
        self.short.admits(now, Duration::from_secs(1), 1)
            && self.long.admits(now, Duration::from_secs(10), 2)
    }
}

/// INFERRED: a window starts with the first call after the end of the last one.
#[derive(Debug, Default)]
struct FixedWindow {
    start: Option<Instant>,
    calls: u32,
}

impl FixedWindow {
    fn admits(&mut self, now: Instant, length: Duration, limit: u32) -> bool {
        let running = self
            .start
            .filter(|&start| now.saturating_duration_since(start) < length);
        if running.is_none() {
            *self = Self {
                start: Some(now),
                calls: 0,
            };
        }
        let admitted = self.calls < limit;
        self.calls += u32::from(admitted);
        admitted
    }
}

/// The functions do not read their arguments (VERIFIED).
fn request(state: &mut LuaState, player: bool) -> LuaResult<u32> {
    let admitted = {
        let mut sim = borrow_state_mut(state)?;
        let now = sim.clock_now();
        let requests = &mut sim.lfd_lock_requests;
        let throttle = if player {
            &mut requests.player_throttle
        } else {
            &mut requests.party_throttle
        };
        let admitted = throttle.admits(now);
        if admitted {
            requests.send(player);
        }
        admitted
    };
    state.push(Val::Bool(admitted));
    Ok(1)
}

fn player(state: &mut LuaState) -> LuaResult<u32> {
    request(state, true)
}

fn party(state: &mut LuaState) -> LuaResult<u32> {
    request(state, false)
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "RequestLFDPlayerLockInfo", player)?;
    LuaApiMut::register_function(lua, "RequestLFDPartyLockInfo", party)?;
    Ok(())
}
