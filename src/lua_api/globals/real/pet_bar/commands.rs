//! Retail pet commands from R88h191 (70688) and the selected Blizzard consumers.

use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::{PetActionSlot, PetOrder, PetState};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

// VERIFIED: R88h191 cached reaction values and ordinary dismissal delay.
const PASSIVE: u8 = 0;
const ASSIST: u8 = 3;
const DEFENSIVE_ASSIST: u8 = 4;
const DISMISS_DELAY: f64 = 10_000.0;

pub(super) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let functions: &[(&str, fn(&mut LuaState) -> LuaResult<u32>)] = &[
        ("PetAggressiveMode", retired_reaction),
        ("PetDefensiveMode", retired_reaction),
        ("PetDefensiveAssistMode", defensive_assist),
        ("PetPassiveMode", passive),
        ("PetCanBeAbandoned", can_abandon),
        ("PetCanBeDismissed", can_dismiss),
        ("PetHasSpellbook", super::pet_has_action_bar),
        ("PetDismiss", dismiss),
    ];
    for (name, function) in functions {
        LuaApiMut::register_function(lua, *name, *function)?;
    }
    register_orders(lua)
}

/// The orders without a reaction. Wrath calls them in `FrameXML/ChatFrame.lua:1337-1356`.
pub(super) fn register_orders(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "PetAttack", attack)?;
    LuaApiMut::register_function(lua, "PetFollow", follow)?;
    LuaApiMut::register_function(lua, "PetWait", wait)?;
    Ok(())
}

// VERIFIED: both obsolete stance commands share the native zero-value no-op.
fn retired_reaction(_: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn defensive_assist(state: &mut LuaState) -> LuaResult<u32> {
    set_reaction(state, DEFENSIVE_ASSIST)
}

fn passive(state: &mut LuaState) -> LuaResult<u32> {
    set_reaction(state, PASSIVE)
}

fn set_reaction(state: &mut LuaState, reaction: u8) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.pet.icon.is_none() {
            return Ok(0);
        }
        sim.pet.reaction = reaction;
    }
    fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    Ok(0)
}

fn attack(state: &mut LuaState) -> LuaResult<u32> {
    let token = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let token = if token.is_empty() { "target" } else { &token };
    let target = {
        let sim = borrow_state(state)?;
        if sim.pet.icon.is_none() {
            return Ok(0);
        }
        resolve_unit_snapshot(&sim, token).filter(|target| target.is_enemy && target.health > 0)
    };
    // VERIFIED R88h191 (Retail 70688): the cursor reset precedes the
    // final request decision, including a failed per-unit acceptance check.
    super::super::cursor_presentation::reset_cursor(state)?;
    if let Some(target) = target {
        borrow_state_mut(state)?.pet.order = Some(PetOrder::Attack(target.guid));
    }
    Ok(0)
}

fn follow(state: &mut LuaState) -> LuaResult<u32> {
    set_position_order(state, PetOrder::Follow)
}

fn wait(state: &mut LuaState) -> LuaResult<u32> {
    set_position_order(state, PetOrder::Stay)
}

fn set_position_order(state: &mut LuaState, order: PetOrder) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.pet.icon.is_none() {
            return Ok(0);
        }
        sim.pet.order = Some(order);
        sim.pet.move_to_pending = false;
        sim.pet.move_to_screen_click_started = false;
    }
    fire_named_event_state(state, "PET_BAR_UPDATE", &[]);
    super::super::cursor_presentation::reset_cursor(state)
}

pub(super) fn move_to(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    if sim.pet.icon.is_some() {
        sim.pet.move_to_pending = true;
        sim.pet.move_to_screen_click_started = false;
    }
    Ok(0)
}

pub(super) fn project_command_slot(pet: &PetState, slot: &mut PetActionSlot) {
    if !slot.is_token {
        return;
    }
    let token = slot.name.as_deref().unwrap_or_default();
    if let Some(active) = reaction_active(pet, token).or_else(|| order_active(pet, token)) {
        slot.is_active = active;
    }
}

fn reaction_active(pet: &PetState, token: &str) -> Option<bool> {
    match token {
        "PET_MODE_ASSIST" => Some(pet.control_mask & 4 == 0 && pet.reaction == ASSIST),
        "PET_MODE_DEFENSIVEASSIST" => Some(pet.icon.is_some() && pet.reaction == DEFENSIVE_ASSIST),
        "PET_MODE_PASSIVE" => Some(pet.icon.is_some() && pet.reaction == PASSIVE),
        _ => None,
    }
}

fn order_active(pet: &PetState, token: &str) -> Option<bool> {
    let order = pet.order.as_ref()?;
    match token {
        "PET_ACTION_ATTACK" => Some(matches!(order, PetOrder::Attack(_))),
        "PET_ACTION_FOLLOW" => Some(matches!(order, PetOrder::Follow)),
        "PET_ACTION_WAIT" => Some(matches!(order, PetOrder::Stay)),
        _ => None,
    }
}

fn can_abandon(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = {
        let sim = borrow_state(state)?;
        sim.pet.icon.is_some() && sim.pet.can_abandon
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn can_dismiss(state: &mut LuaState) -> LuaResult<u32> {
    let allowed = {
        let sim = borrow_state(state)?;
        sim.pet.icon.is_none() || !sim.pet.dismissal_restricted
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

fn dismiss(state: &mut LuaState) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        if sim.pet.icon.is_none() || sim.pet.dismissal_restricted {
            return Ok(0);
        }
        sim.pet.dismiss_requested = true;
    }
    fire_named_event_state(state, "PET_DISMISS_START", &[Val::Num(DISMISS_DELAY)]);
    Ok(0)
}
