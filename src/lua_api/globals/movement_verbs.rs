//! Movement verbs that flip `SimState.player.movement.moving`.
//!
//! Each Start verb sets `movement.moving = true` and fires
//! `PLAYER_STARTED_MOVING`; each Stop verb sets `movement.moving = false`
//! and fires `PLAYER_STOPPED_MOVING`. Rotation verbs (TurnLeft / TurnRight)
//! do not affect `moving` in retail (rotating in place is not movement);
//! they no-op at this layer to satisfy the symbol lookup contract that
//! Blizzard_MovePad's XML KeyValues resolve at template-instantiation
//! time.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::lua_api::client_events;
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult};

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

fn set_moving(state: &mut LuaState, moving: bool) -> LuaResult<u32> {
    let before = std::mem::replace(&mut borrow_state_mut(state)?.player.movement.moving, moving);
    notify_translation(state, before, moving)?;
    Ok(0)
}

fn start_translation(state: &mut LuaState) -> LuaResult<u32> {
    if cfg!(any(feature = "retail-12-1-5", feature = "client-wrath")) {
        return change_translation(state, |movement| movement.manual_moving = true);
    }
    set_moving(state, true)
}

fn stop_translation(state: &mut LuaState) -> LuaResult<u32> {
    if cfg!(any(feature = "retail-12-1-5", feature = "client-wrath")) {
        return change_translation(state, |movement| movement.manual_moving = false);
    }
    set_moving(state, false)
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

#[cfg(any(feature = "retail-12-1-5", feature = "client-wrath"))]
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
    // VERIFIED Wrath consumer: Bindings.xml (MOVEANDSTEER, SITORSTAND, TOGGLEAUTORUN, TOGGLERUN).
    LuaApiMut::register_function(lua, "MoveAndSteerStart", |state| {
        change_translation(state, |movement| movement.steering = true)
    })?;
    LuaApiMut::register_function(lua, "MoveAndSteerStop", |state| {
        change_translation(state, |movement| movement.steering = false)
    })?;
    LuaApiMut::register_function(lua, "SitStandOrDescendStart", sit_stand_or_descend)?;
    LuaApiMut::register_function(lua, "ToggleRun", toggle_walk_mode)?;
    register_stance_release(lua)
}

// VERIFIED (R88h229, Retail 70688): operations 18/17 set/clear the walk bit.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wrath"))]
fn toggle_walk_mode(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let movement = &mut sim.player.movement;
    movement.walking = !movement.walking;
    Ok(0)
}

#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
fn sit_stand_or_descend(state: &mut LuaState) -> LuaResult<u32> {
    change_translation(state, |movement| {
        // VERIFIED R88h228: press submits descent input before checking flight for stance.
        movement.descending = true;
        if !movement.flying {
            movement.sitting = !movement.sitting;
        }
    })
}

#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
fn register_stance_release(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "DescendStop", |state| {
        change_translation(state, |movement| movement.descending = false)
    })
}

#[cfg(feature = "client-wowforever")]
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
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wrath"))]
    register_movement_commands(lua)?;
    #[cfg(feature = "client-wowforever")]
    {
        LuaApiMut::register_function(lua, "SitStandOrDescendStart", sit_stand_or_descend)?;
        LuaApiMut::register_function(lua, "ToggleSit", toggle_sit)?;
        register_stance_release(lua)?;
    }
    Ok(())
}
