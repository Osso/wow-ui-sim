//! Ready-check / resurrect / duel verbs that consume pending-offer
//! slots on SimState and dispatch the matching WoW events.
//!
//! Migrates 6 entries off `GLOBAL_NIL_STUBS`:
//!
//! - `AcceptDuel()`           — consume `pending_duel`, fire `DUEL_FINISHED`.
//! - `CancelDuel()`           — (classic clients only) same as AcceptDuel
//!                                for sim purposes.
//! - `AcceptResurrect()`      — consume `pending_resurrect`, revive the
//!                                player (clear `dead_since`), fire
//!                                `PLAYER_ALIVE`.
//! - `DeclineResurrect()`     — clear `pending_resurrect` silently.
//! - `RetrieveCorpse()`       — when `corpse_available`, clear the flag,
//!                                revive the player, fire `PLAYER_ALIVE`
//!                                + `CORPSE_OUT_OF_RANGE`.
//! - `ResurrectGetOfferer()`  — return `pending_resurrect` or nil.
//!
//! Admin tests seed the pending slots directly on SimState and push the
//! matching *_REQUESTED event; these verbs handle the outbound side.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::event::Event;
use crate::lua_api::globals::real::death_release::leave_ghost_form;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn push_event(state: &mut LuaState, name: &str) -> LuaResult<()> {
    borrow_state_mut(state)?.events.push(Event {
        name: name.to_string(),
        args: Vec::new(),
    });
    Ok(())
}

/// A ghost returning to life raises PLAYER_UNGHOST; a corpse revived before
/// release raises PLAYER_ALIVE.
fn push_revival_event(state: &mut LuaState, was_ghost: bool) -> LuaResult<()> {
    push_event(
        state,
        if was_ghost {
            "PLAYER_UNGHOST"
        } else {
            "PLAYER_ALIVE"
        },
    )
}

/// Every revival gives full health and ends ghost form.
pub fn revive(state: &mut LuaState) -> LuaResult<()> {
    let (was_dead, was_ghost) = {
        let mut st = borrow_state_mut(state)?;
        let was_dead = st.player.health <= 0;
        st.player.health = st.player.health_max;
        (was_dead, leave_ghost_form(&mut st))
    };
    crate::lua_api::frame::methods::widgets::update_health_bars(state, "player")?;
    if was_dead {
        crate::c_api::item_spell::item_equip::release_pickup_locks(state)?;
    }
    push_revival_event(state, was_ghost)
}

/// A revival that is not at the corpse also ends the offer to recover it.
pub(crate) fn revive_away_from_corpse(state: &mut LuaState) -> LuaResult<()> {
    let had_corpse = std::mem::take(&mut borrow_state_mut(state)?.corpse_available);
    revive(state)?;
    if had_corpse {
        push_event(state, "CORPSE_OUT_OF_RANGE")?;
    }
    Ok(())
}
