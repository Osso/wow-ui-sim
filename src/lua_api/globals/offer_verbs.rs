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
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn push_event(state: &mut LuaState, name: &str) -> LuaResult<()> {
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
fn revive(state: &mut LuaState) -> LuaResult<()> {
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

/// `AcceptDuel()` — clear the pending offer, fire `DUEL_FINISHED`.
/// Silent no-op when no offer pending.
fn accept_duel(state: &mut LuaState) -> LuaResult<u32> {
    let had_offer = borrow_state_mut(state)?.pending_duel.take().is_some();
    if had_offer {
        push_event(state, "DUEL_FINISHED")?;
    }
    Ok(0)
}

/// `CancelDuel()` — same shape as `AcceptDuel` for the sim.
fn cancel_duel(state: &mut LuaState) -> LuaResult<u32> {
    let had_offer = borrow_state_mut(state)?.pending_duel.take().is_some();
    if had_offer {
        push_event(state, "DUEL_FINISHED")?;
    }
    Ok(0)
}

/// `AcceptResurrect()` — consume the offer, revive the player, fire
/// `PLAYER_ALIVE`.
fn accept_resurrect(state: &mut LuaState) -> LuaResult<u32> {
    let accepted = borrow_state_mut(state)?.pending_resurrect.take().is_some();
    if accepted {
        revive(state)?;
    }
    Ok(0)
}

/// `HearthAndResurrectFromArea()`: the "Leave" row of the queue menu. INFERRED: a call that
/// `CanHearthAndResurrectFromArea` does not allow does nothing. The simulator does not move the
/// player: it has no bind location.
#[cfg(not(feature = "client-wrath"))]
fn hearth_and_resurrect(state: &mut LuaState) -> LuaResult<u32> {
    if super::missing_surface::hearth_and_resurrect_allowed(&*borrow_state(state)?) {
        accept_resurrect(state)?;
    }
    Ok(0)
}

/// `DeclineResurrect()` — clear the offer silently.
fn decline_resurrect(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.pending_resurrect = None;
    Ok(0)
}

/// `RetrieveCorpse()` — when a corpse is available, clear the flag,
/// revive the player, fire `PLAYER_ALIVE` + `CORPSE_OUT_OF_RANGE`, whose
/// handler hides the recover-corpse popup.
fn retrieve_corpse(state: &mut LuaState) -> LuaResult<u32> {
    let retrieved = std::mem::take(&mut borrow_state_mut(state)?.corpse_available);
    if retrieved {
        revive(state)?;
        push_event(state, "CORPSE_OUT_OF_RANGE")?;
    }
    Ok(0)
}

/// `ResurrectGetOfferer()` — return the pending offerer name or nil.
fn resurrect_get_offerer(state: &mut LuaState) -> LuaResult<u32> {
    let name = borrow_state_mut(state)?.pending_resurrect.clone();
    match name {
        Some(n) => {
            let val = create_string(state, &n);
            state.push(val);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "AcceptDuel", accept_duel)?;
    if crate::client_profile::ACTIVE.is_classic() {
        // The Decline button of the duel popup. Retail, PTR and Forever: `interaction_dialogs::duel`.
        LuaApiMut::register_function(lua, "CancelDuel", cancel_duel)?;
    }
    LuaApiMut::register_function(lua, "AcceptResurrect", accept_resurrect)?;
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(lua, "HearthAndResurrectFromArea", hearth_and_resurrect)?;
    LuaApiMut::register_function(lua, "DeclineResurrect", decline_resurrect)?;
    LuaApiMut::register_function(lua, "RetrieveCorpse", retrieve_corpse)?;
    LuaApiMut::register_function(lua, "ResurrectGetOfferer", resurrect_get_offerer)?;
    Ok(())
}
