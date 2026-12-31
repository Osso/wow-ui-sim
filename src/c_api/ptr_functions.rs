//! Single functions that only PTR has. See `docs/specs/ptr-functions.md`.

use super::helpers::ensure_namespace;
use crate::event::{Event, EventArg};
use crate::lua_api::SimState;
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

/// The splash screen of a game mode opens once. The flag is only in memory (VERIFIED, answer 646), so
/// it stays over a reload and a logout (INFERRED).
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

/// VERIFIED (answer 646): false only in a party, raid or scenario instance while the game rule is active.
/// The group and its leader are not tested.
fn can_promote_to_leader(state: &mut LuaState) -> LuaResult<u32> {
    let is_restricted = {
        let sim = borrow_state(state)?;
        rule_is_set(&sim, 238, "RestrictPartyLeaderChangeInInstances")
            && sim.world.in_instance
            && matches!(
                sim.world.instance_type.as_str(),
                "party" | "raid" | "scenario"
            )
    };
    state.push(Val::Bool(!is_restricted));
    Ok(1)
}

fn rule_is_set(sim: &SimState, id: i32, name: &str) -> bool {
    sim.game_rules.fixed_rule_value(id, name) != 0
}

/// VERIFIED (answer 646): one request without a test, only while the game rule is active. INFERRED: the
/// server takes the player out of the instance, and the player enters the world again.
fn leave_instance_by_spell(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if !sim.world.in_instance || !rule_is_set(&sim, 235, "InstanceExitSpellEnabled") {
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

/// The answers of the server and of the shop to the requests before this call.
pub(crate) fn deliver_replies(state: &mut LuaState) -> LuaResult<()> {
    super::talebound::deliver_replies(state)?;
    super::c_catalog_shop_products::deliver_balances(state)
}

/// VERIFIED (answer 646): 0 when the client got no balance.
fn talebound_balance(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}
