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
    LuaApiMut::register_function(lua, "StartDuel", start_duel)?;
    #[cfg(classic_client_api)]
    LuaApiMut::register_function(lua, "GetDuelerInfo", dueler_info)?;
    // `/yield` and `/forfeit` (SlashCommands.lua). INFERRED: the simulator has no fight of a duel,
    // so it ends the request.
    LuaApiMut::register_function(lua, "ForfeitDuel", cancel_duel)
}

/// `guid, level` of the player who asked for the duel (Classic GameDialogDefs.lua, duel to the
/// death). INFERRED: nothing when the client does not know this player.
#[cfg(classic_client_api)]
fn dueler_info(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
    use crate::lua_api::methods::{borrow_state, create_string};
    use rilua::Val;

    let dueler = {
        let sim = borrow_state(state)?;
        sim.pending_duel.as_ref().and_then(|name| {
            let token = find_player_by_name(&sim, name, true)?;
            let level = resolve_unit_snapshot(&sim, &token)?.level;
            Some((other_player_guid(&sim, &token)?, level))
        })
    };
    let Some((guid, level)) = dueler else {
        return Ok(0);
    };
    let guid = create_string(state, &guid);
    state.push(guid);
    state.push(Val::Num(f64::from(level)));
    Ok(2)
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
    other_player_guid(sim, text).or_else(|| {
        let token = find_player_by_name(sim, text, whole_name)?;
        other_player_guid(sim, &token)
    })
}

/// The token of the target, the focus or a connected group member with this name, or with a name that starts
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
    .map(|(token, _)| token.to_string())
    .find(|token| other_player_guid(sim, token).is_some());
    seen.or_else(|| {
        let index = sim
            .party_members
            .iter()
            .position(|member| member.connected && fits(&member.name))?;
        Some(format!("party{}", index + 1))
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
