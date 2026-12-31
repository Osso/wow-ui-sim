//! Single functions that only PTR has. See `docs/specs/ptr-functions.md`.

use super::helpers::ensure_namespace;
use crate::event::{Event, EventArg};
use crate::lua_api::globals::group_queries::relationships::is_group_leader;
use crate::lua_api::globals::real::spell_confirmation_prompts;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let functions: [(&'static str, &'static str, RustFn); 6] = [
        ("C_GameRules", "AlreadyShownOnce", already_shown_once),
        ("C_GameRules", "SetAlreadyShownOnce", set_already_shown_once),
        ("C_PartyInfo", "CanPromoteToLeader", can_promote_to_leader),
        (
            "C_CurrencyInfo",
            "GetVcBalanceForTalebound",
            talebound_balance,
        ),
        ("C_LFGInfo", "LeaveInstanceBySpell", leave_instance_by_spell),
        (
            "C_Spell",
            "GetConfirmationPromptHideOnEscape",
            spell_confirmation_prompts::hides_on_escape,
        ),
    ];
    for (namespace, name, function) in functions {
        let namespace = ensure_namespace(state, namespace)?;
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

/// The splash screen of a game mode opens once. INFERRED: once per start of the client.
fn already_shown_once(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)?.game_rules.splash_already_shown;
    state.push(Val::Bool(shown));
    Ok(1)
}

fn set_already_shown_once(state: &mut LuaState) -> LuaResult<u32> {
    let shown = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.game_rules.splash_already_shown = shown;
    Ok(0)
}

/// INFERRED: the leader of a group that the finder did not make.
fn can_promote_to_leader(state: &mut LuaState) -> LuaResult<u32> {
    let can_promote = {
        let sim = borrow_state(state)?;
        is_group_leader(&sim, "player") && !sim.is_party_lfg
    };
    state.push(Val::Bool(can_promote));
    Ok(1)
}

/// The game rule `InstanceExitSpellEnabled` gives the queue eye its Leave button. INFERRED: the server
/// casts the spell only with that rule and in an instance, and the player enters the world again.
fn leave_instance_by_spell(state: &mut LuaState) -> LuaResult<u32> {
    let rule = super::c_game_rules::key_from_name(state, "InstanceExitSpellEnabled");
    {
        let mut sim = borrow_state_mut(state)?;
        if !sim.world.in_instance || !sim.game_rules.rule_is_active(&rule) {
            return Ok(0);
        }
        sim.world.in_instance = false;
        sim.events.push(Event {
            name: "PLAYER_ENTERING_WORLD".to_string(),
            args: vec![EventArg::Boolean(false), EventArg::Boolean(false)],
        });
    }
    super::restricted_actions::follow_instance(state)?;
    Ok(0)
}

/// INFERRED: a client that no shop answered has the balance 0.
fn talebound_balance(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}
