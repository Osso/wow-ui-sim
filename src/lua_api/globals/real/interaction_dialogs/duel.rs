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
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::state::SimState;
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

#[cfg(not(feature = "client-wrath"))]
pub(super) fn register_outgoing(lua: &mut rilua::Lua) -> LuaResult<()> {
    // `/duel NAME` (SlashCommands.lua) and the unit menu, which passes a unit token.
    LuaApiMut::register_function(lua, "StartDuel", start_duel)
}

/// `StartDuel([text [, wholeName]])`: a unit token, or a player name, or the present target
/// without a text. It gives no message and no error (`/duel`, clean-room answer 530).
#[cfg(not(feature = "client-wrath"))]
fn start_duel(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::borrow_state;

    let text = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let whole_name = crate::lua_bridge::stack_val(state, 2).is_truthy();
    let opponent = find_duel_opponent(&*borrow_state(state)?, text.trim(), whole_name);
    if let Some(guid) = opponent {
        borrow_state_mut(state)?
            .interaction_dialogs
            .outgoing_duel_guids
            .push(guid);
    }
    Ok(0)
}

#[cfg(not(feature = "client-wrath"))]
fn find_duel_opponent(sim: &SimState, text: &str, whole_name: bool) -> Option<String> {
    if text.is_empty() {
        return other_player_guid(sim, "target");
    }
    other_player_guid(sim, text).or_else(|| find_player_by_name(sim, text, whole_name))
}

/// The target, the focus or a connected group member with this name, or with a name that starts
/// with it.
#[cfg(not(feature = "client-wrath"))]
fn find_player_by_name(sim: &SimState, text: &str, whole_name: bool) -> Option<String> {
    let wanted = text.to_lowercase();
    let fits = |name: &str| {
        let name = name.to_lowercase();
        name == wanted || !whole_name && name.starts_with(&wanted)
    };
    let seen = [
        ("target", &sim.current_target),
        ("focus", &sim.current_focus),
    ]
    .into_iter()
    .filter(|(_, unit)| unit.as_ref().is_some_and(|unit| fits(&unit.name)))
    .find_map(|(token, _)| other_player_guid(sim, token));
    seen.or_else(|| {
        let index = sim
            .party_members
            .iter()
            .position(|member| member.connected && fits(&member.name))?;
        other_player_guid(sim, &format!("party{}", index + 1))
    })
}

/// The GUID of the unit if it is a player other than the local one.
#[cfg(not(feature = "client-wrath"))]
fn other_player_guid(sim: &SimState, unit: &str) -> Option<String> {
    use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
    use crate::lua_api::globals::unit_misc::guid_for_unit;

    let is_player = resolve_unit_snapshot(sim, unit)?.is_player;
    let guid = guid_for_unit(sim, unit);
    (is_player && guid != guid_for_unit(sim, "player")).then_some(guid)
}

pub(super) fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "CancelDuel", cancel_duel)
}

pub(super) fn register_admin(b: TableBuilder) -> LuaResult<TableBuilder> {
    b.set_function("RequestDuel", request_duel)
}
