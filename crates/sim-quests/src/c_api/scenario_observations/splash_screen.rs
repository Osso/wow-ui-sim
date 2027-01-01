//! Host-supplied splash content and presentation lifecycle.
use super::{borrow_state, borrow_state_mut, read_input, register_methods};
use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    // SplashScreenDocumentation.lua:11,15,24,34,39 (Retail and Forever).
    register_methods(
        state,
        "C_SplashScreen",
        &[
            ("AcknowledgeSplash", acknowledge),
            ("CanViewSplashScreen", can_view),
            ("RequestLatestSplashScreen", request),
            ("SendSplashScreenActionLaunchedTelem", action_launched),
            ("SendSplashScreenCloseTelem", close),
        ],
    )
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetSplashScreenObservation", supply)?
        .set_function("GetSplashScreenActivity", activity)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let input = read_input(state)?;
    borrow_state_mut(state)?.scenario_observations.splash_screen = input;
    Ok(0)
}

fn can_view(state: &mut LuaState) -> LuaResult<u32> {
    let can_view = borrow_state(state)?
        .scenario_observations
        .splash_screen
        .can_view;
    state.push(Val::Bool(can_view));
    Ok(1)
}

fn request(state: &mut LuaState) -> LuaResult<u32> {
    let from_menu = bool::from_stack(state, 1)?;
    let info = {
        let sim = borrow_state(state)?;
        let splash = &sim.scenario_observations.splash_screen;
        splash.can_view.then(|| splash.info.clone()).flatten()
    };
    let payload = info.map(|mut info| {
        info.game_menu_request = from_menu;
        serde_json::json!(info)
    });
    let value = payload
        .as_ref()
        .map_or(Val::Nil, |data| allocate_lua_value_from_json(state, data));
    dispatch_event_now(state, "OPEN_SPLASH_SCREEN", &[value])?;
    Ok(0)
}

fn acknowledge(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .scenario_observations
        .splash_screen
        .activity
        .acknowledged += 1;
    Ok(0)
}

fn close(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .scenario_observations
        .splash_screen
        .activity
        .closed += 1;
    Ok(0)
}

fn action_launched(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?
        .scenario_observations
        .splash_screen
        .activity
        .action_launched += 1;
    Ok(0)
}

fn activity(state: &mut LuaState) -> LuaResult<u32> {
    let data = serde_json::json!(
        borrow_state(state)?
            .scenario_observations
            .splash_screen
            .activity
    );
    let value = allocate_lua_value_from_json(state, &data);
    state.push(value);
    Ok(1)
}
