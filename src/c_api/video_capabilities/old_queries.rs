//! Old screen globals of Retail, PTR and Forever that no stock file calls (clean-room answer 651k).

use crate::c_api::helpers::{checked, usage_number};
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

const FUNCTIONS: &[(&str, RustFn)] = &[
    // The simulated graphics card has no recommended setting.
    ("AutoChooseCurrentGraphicsSetting", checked::<()>),
    ("GetCurrentScaledResolution", scaled_resolution),
    ("GetMonitorAspectRatio", monitor_aspect_ratio),
    ("GetVideoCaps", video_caps),
    ("SetSelectedScreenResolutionIndex", select_resolution),
];

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    FUNCTIONS.iter().try_for_each(|&(name, function)| {
        table_set_rust_fn_static(state, state.global, name, function)
    })
}

/// The window size times the `RenderScale` setting, at least 1 by 1.
fn scaled_resolution(state: &mut LuaState) -> LuaResult<u32> {
    let sides = {
        let sim = borrow_state(state)?;
        let scale = sim
            .cvars
            .get("RenderScale")
            .and_then(|value| value.parse().ok());
        let scale: f32 = scale.unwrap_or(1.0);
        [sim.physical_screen_width, sim.physical_screen_height].map(|side| side * scale)
    };
    for side in sides {
        state.push(Val::Num(f64::from(side.trunc().max(1.0))));
    }
    Ok(2)
}

/// Every simulated monitor has the size of the window.
fn monitor_aspect_ratio(state: &mut LuaState) -> LuaResult<u32> {
    let ratio = {
        let sim = borrow_state(state)?;
        let (width, height) = (sim.physical_screen_width, sim.physical_screen_height);
        if height == 0.0 { 1.0 } else { width / height }
    };
    state.push(Val::Num(f64::from(ratio)));
    Ok(1)
}

/// VERIFIED: the seven values are fixed.
fn video_caps(state: &mut LuaState) -> LuaResult<u32> {
    for _ in 0..5 {
        state.push(Val::Bool(true));
    }
    state.push(Val::Num(16.0));
    state.push(Val::Bool(true));
    Ok(7)
}

/// VERIFIED: the client reads the index and does nothing with it.
fn select_resolution(state: &mut LuaState) -> LuaResult<u32> {
    usage_number(state, 1, "Usage: SetSelectedScreenResolutionIndex(index)")?;
    Ok(0)
}
