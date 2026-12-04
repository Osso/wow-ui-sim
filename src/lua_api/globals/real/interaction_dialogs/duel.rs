//! Incoming duel offers and outgoing duel requests use independent state.
//!
//! Declaration: `DuelInfoDocumentation.lua` `DUEL_REQUESTED(playerName)`.
//! Consumer: `Blizzard_Game/Shared/EventImplementation.lua` shows the
//! `DUEL_REQUESTED` popup, whose Decline button calls `CancelDuel`
//! (`Blizzard_StaticPopup_Game/GameDialogDefs.lua`); `DUEL_FINISHED` hides it.
//! The request shares `SimState::pending_duel` with the existing `AcceptDuel`.
//! INFERRED (R-ag10-4): declining ends the request with one `DUEL_FINISHED`.

use super::{Arg, fire};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, runtime_error};

fn request_duel(state: &mut LuaState) -> LuaResult<u32> {
    let challenger = String::from_stack(state, 1)?;
    if challenger.is_empty() {
        return Err(runtime_error("Usage: A_Admin.RequestDuel(challengerName)"));
    }
    borrow_state_mut(state)?.pending_duel = Some(challenger.clone());
    fire(state, "DUEL_REQUESTED", vec![Arg::Str(challenger)])?;
    Ok(0)
}

fn cancel_duel(state: &mut LuaState) -> LuaResult<u32> {
    let declined = borrow_state_mut(state)?.pending_duel.take().is_some();
    if declined {
        fire(state, "DUEL_FINISHED", Vec::new())?;
    }
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(super) fn register_outgoing(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Original Retail/Forever Blizzard_ChatFrameBase/Shared/SlashCommands.lua.
    LuaApiMut::register_function(lua, "StartDuel", start_duel)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn start_duel(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state;

    let name = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let candidate = find_duel_opponent(&*borrow_state(state)?, name.trim());
    let Some(guid) = candidate else { return Ok(0) };
    borrow_state_mut(state)?
        .interaction_dialogs
        .outgoing_duel_guids
        .push(guid);
    notify_duel_requested(state)?;
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn find_duel_opponent(sim: &crate::lua_api::state::SimState, name: &str) -> Option<String> {
    use crate::lua_api::globals::unit_misc::guid_for_unit;

    let player_guid = guid_for_unit(sim, "player");
    if let Some(target) = sim.current_target.as_ref() {
        let matches_name = name.is_empty() || target.name.eq_ignore_ascii_case(name);
        if matches_name && target.is_player && target.guid != player_guid {
            return Some(target.guid.clone());
        }
    }
    if !sim.party_group_active || name.is_empty() {
        return None;
    }
    let index = sim
        .party_members
        .iter()
        .position(|member| member.connected && member.name.eq_ignore_ascii_case(name))?;
    Some(guid_for_unit(sim, &format!("party{}", index + 1)))
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn notify_duel_requested(state: &mut LuaState) -> LuaResult<()> {
    use crate::c_api::global_val;
    use crate::lua_api::globals::state_backed_queries::dispatch_event_now;

    let message_type = global_val(state, "LE_GAME_ERR_DUEL_REQUESTED");
    let text = global_val(state, "ERR_DUEL_REQUESTED");
    dispatch_event_now(state, "UI_INFO_MESSAGE", &[message_type, text])
}

pub(super) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "CancelDuel", cancel_duel)
}

pub(super) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("RequestDuel", request_duel)
}
