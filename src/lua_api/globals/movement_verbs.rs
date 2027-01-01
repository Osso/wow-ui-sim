//! Movement verbs that flip `SimState.player.movement.moving`.
//!
//! Each Start verb sets `movement.moving = true` and fires
//! `PLAYER_STARTED_MOVING`; each Stop verb sets `movement.moving = false`
//! and fires `PLAYER_STOPPED_MOVING`. Rotation verbs (turn and pitch)
//! do not affect `moving` in retail (rotating in place is not movement);
//! they no-op at this layer to satisfy the symbol lookup contract that
//! Blizzard_MovePad's XML KeyValues resolve at template-instantiation
//! time.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::lua_api::client_events;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
#[cfg(modern_retail_api)]
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// Signal at the call, and only when translation started or stopped.
fn notify_translation(state: &mut LuaState, before: bool, after: bool) -> LuaResult<()> {
    if before == after {
        return Ok(());
    }
    let event = if after {
        "PLAYER_STARTED_MOVING"
    } else {
        "PLAYER_STOPPED_MOVING"
    };
    client_events::signal(state, event, &[])
}

fn start_translation(state: &mut LuaState) -> LuaResult<u32> {
    change_translation(state, |movement| movement.manual_moving = true)
}

fn stop_translation(state: &mut LuaState) -> LuaResult<u32> {
    change_translation(state, |movement| movement.manual_moving = false)
}

// INFERRED: preserve independent held/latching movement commands; notify only
// when effective translation starts or stops. Native input precedence is unknown.
fn change_translation(
    state: &mut LuaState,
    change: impl FnOnce(&mut crate::lua_api::state::MovementState),
) -> LuaResult<u32> {
    let (before, after) = {
        let mut sim = borrow_state_mut(state)?;
        let movement = &mut sim.player.movement;
        let before = movement.moving;
        change(movement);
        movement.refresh_translation();
        (before, movement.moving)
    };
    notify_translation(state, before, after)?;
    Ok(0)
}

/// Mouse look without a mouse press (answer 548). Each start holds its own mode, and only a real
/// change signals. INFERRED: from idle this is the turn event, as for the right mouse button. The
/// world has no unit under the cursor here, so a short press and release acts on no unit.
fn change_mouselook(
    state: &mut LuaState,
    change: impl FnOnce(&mut crate::lua_api::state::MovementState),
) -> LuaResult<u32> {
    let (before, after) = {
        let mut sim = borrow_state_mut(state)?;
        let movement = &mut sim.player.movement;
        let before = movement.mouselooking();
        change(movement);
        (before, movement.mouselooking())
    };
    if before != after {
        let event = if after {
            "PLAYER_STARTED_TURNING"
        } else {
            "PLAYER_STOPPED_TURNING"
        };
        client_events::signal(state, event, &[])?;
    }
    Ok(0)
}

fn is_mouselooking(state: &mut LuaState) -> LuaResult<u32> {
    let looking = borrow_state(state)?.player.movement.mouselooking();
    state.push(Val::Bool(looking));
    Ok(1)
}

fn register_mouselook(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "MouselookStart", |state| {
        change_mouselook(state, |movement| movement.mouselook_held = true)
    })?;
    LuaApiMut::register_function(lua, "MouselookStop", |state| {
        change_mouselook(state, |movement| movement.mouselook_held = false)
    })?;
    LuaApiMut::register_function(lua, "TurnOrActionStart", |state| {
        change_mouselook(state, |movement| movement.turn_or_action_held = true)
    })?;
    LuaApiMut::register_function(lua, "TurnOrActionStop", |state| {
        change_mouselook(state, |movement| movement.turn_or_action_held = false)
    })?;
    // The binding TOGGLECAMERA of the WoW Hack file; INFERRED: it changes what Start and Stop set.
    #[cfg(feature = "client-ptr")]
    LuaApiMut::register_function(lua, "TurnOrActionToggle", |state| {
        change_mouselook(state, |movement| {
            movement.turn_or_action_held = !movement.turn_or_action_held
        })
    })?;
    LuaApiMut::register_function(lua, "IsMouselooking", is_mouselooking)
}

/// Every client has these functions: the binding file of each client calls them (MOVEANDSTEER,
/// SITORSTAND, TOGGLEAUTORUN, STARTAUTORUN, STOPAUTORUN, TOGGLERUN).
fn register_movement_commands(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "StartAutoRun", |state| {
        change_translation(state, |movement| movement.auto_running = true)
    })?;
    LuaApiMut::register_function(lua, "StopAutoRun", |state| {
        change_translation(state, |movement| movement.auto_running = false)
    })?;
    LuaApiMut::register_function(lua, "ToggleAutoRun", |state| {
        change_translation(state, |movement| {
            movement.auto_running = !movement.auto_running
        })
    })?;
    LuaApiMut::register_function(lua, "MoveAndSteerStart", |state| {
        change_translation(state, |movement| movement.steering = true)
    })?;
    LuaApiMut::register_function(lua, "MoveAndSteerStop", |state| {
        change_translation(state, |movement| movement.steering = false)
    })?;
    LuaApiMut::register_function(lua, "SitStandOrDescendStart", sit_stand_or_descend)?;
    LuaApiMut::register_function(lua, "ToggleRun", toggle_walk_mode)?;
    LuaApiMut::register_function(lua, "DescendStop", |state| {
        change_translation(state, |movement| movement.descending = false)
    })
}

// VERIFIED (R88h229, Retail 70688): operations 18/17 set/clear the walk bit.
fn toggle_walk_mode(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let movement = &mut sim.player.movement;
    movement.walking = !movement.walking;
    Ok(0)
}

fn sit_stand_or_descend(state: &mut LuaState) -> LuaResult<u32> {
    change_translation(state, |movement| {
        // VERIFIED R88h228: press submits descent input before checking flight for stance.
        movement.descending = true;
        if !movement.flying {
            movement.sitting = !movement.sitting;
        }
    })
}

#[cfg(ptr_forever_api)]
fn toggle_sit(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let present = sim.player.present;
    let movement = &mut sim.player.movement;
    // INFERRED (R88h245): keep an airborne or moving player upright.
    if present && !movement.flying && !movement.moving {
        movement.sitting = !movement.sitting;
    }
    Ok(0)
}

/// No stock file calls these (clean-room answer 651i). Each argument is read by its truth.
#[cfg(modern_retail_api)]
fn register_input_modes(lua: &mut rilua::Lua) -> LuaResult<()> {
    // INFERRED: without the permission no movement command moves the player.
    LuaApiMut::register_function(lua, "SetMoveEnabled", |state| {
        let enabled = stack_val(state, 1).is_truthy();
        change_translation(state, |movement| movement.move_disabled = !enabled)
    })?;
    // The turn commands do nothing here, so their permission has no effect either.
    LuaApiMut::register_function(lua, "SetTurnEnabled", rotate_no_op)?;
    // No gamepad is connected; the client gives false without a cursor mode.
    let no_cursor = crate::c_api::helpers::push_false::<()>;
    LuaApiMut::register_function(lua, "CanGamePadControlCursor", no_cursor)?;
    LuaApiMut::register_function(lua, "SetGamePadFreeLook", |state| {
        let enabled = stack_val(state, 1).is_truthy();
        borrow_state_mut(state)?.player.movement.gamepad_free_look = enabled;
        Ok(0)
    })?;
    LuaApiMut::register_function(lua, "IsGamePadFreelookEnabled", |state| {
        let enabled = borrow_state(state)?.player.movement.gamepad_free_look;
        state.push(Val::Bool(enabled));
        Ok(1)
    })
}

fn rotate_no_op(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

const TRANSLATION_START_VERBS: &[&str] = &[
    "MoveForwardStart",
    "MoveBackwardStart",
    "StrafeLeftStart",
    "StrafeRightStart",
    "JumpOrAscendStart",
];

const TRANSLATION_STOP_VERBS: &[&str] = &[
    "MoveForwardStop",
    "MoveBackwardStop",
    "StrafeLeftStop",
    "StrafeRightStop",
    "AscendStop",
];

const ROTATION_VERBS: &[&str] = &[
    "TurnLeftStart",
    "TurnLeftStop",
    "TurnRightStart",
    "TurnRightStop",
    "PitchUpStart",
    "PitchUpStop",
    "PitchDownStart",
    "PitchDownStop",
];

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    for &verb in TRANSLATION_START_VERBS {
        LuaApiMut::register_function(lua, verb, start_translation)?;
    }
    for &verb in TRANSLATION_STOP_VERBS {
        LuaApiMut::register_function(lua, verb, stop_translation)?;
    }
    for &verb in ROTATION_VERBS {
        LuaApiMut::register_function(lua, verb, rotate_no_op)?;
    }
    register_movement_commands(lua)?;
    register_mouselook(lua)?;
    #[cfg(ptr_forever_api)]
    LuaApiMut::register_function(lua, "ToggleSit", toggle_sit)?;
    #[cfg(modern_retail_api)]
    register_input_modes(lua)?;
    Ok(())
}
