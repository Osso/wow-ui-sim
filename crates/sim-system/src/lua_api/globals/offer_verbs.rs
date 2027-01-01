#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::{borrow_state_mut, create_string};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_base::lua_api::globals::offer_verbs::push_event;
use sim_base::lua_api::globals::offer_verbs::revive;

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
