//! Video option panels of Wrath (`VideoOptionsPanels.lua`).

use super::{Aliases, Functions, flag};
use crate::c_api::helpers::checked;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub const FUNCTIONS: Functions = &[
    // INFERRED: the client has no own limits for these settings. `OptionsPanelTemplates.lua:338`
    // then takes the limits of the option row.
    ("GetCVarMax", checked::<String>),
    ("GetCVarMin", checked::<String>),
    ("GetCurrentMultisampleFormat", current_multisample_format),
    // The window size is the only resolution of the simulator (`GetScreenResolutions`).
    ("GetCurrentResolution", current_resolution),
    ("GetMultisampleFormats", multisample_formats),
    ("GetRefreshRates", refresh_rates),
    ("GetTerrainMip", terrain_detail),
    ("GetVideoCaps", video_caps),
    ("IsStereoVideoAvailable", is_stereo_available),
    ("SetMultisampleFormat", set_multisample_format),
    ("SetScreenResolution", checked::<i32>),
    ("SetTerrainMip", set_terrain_detail),
];

pub const ALIASES: Aliases = &[];

const SAMPLE_SETTING: &str = "gxMultisample";
/// INFERRED: the formats of a usual card, all with 24 color and 24 depth bits.
const SAMPLE_COUNTS: [u32; 4] = [1, 2, 4, 8];
const BITS: f64 = 24.0;
/// INFERRED: the rates of the simulated monitor. 75 is the default of `gxRefresh`.
const REFRESH_RATES: [f64; 2] = [60.0, 75.0];
const TERRAIN_SETTING: &str = "terrainMipLevel";

fn current_resolution(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(1.0));
    Ok(1)
}

fn is_stereo_available(state: &mut LuaState) -> LuaResult<u32> {
    state.push(flag(false));
    Ok(1)
}

fn refresh_rates(state: &mut LuaState) -> LuaResult<u32> {
    for rate in REFRESH_RATES {
        state.push(Val::Num(rate));
    }
    Ok(REFRESH_RATES.len() as u32)
}

/// Anisotropic filter, pixel shaders, vertex shaders, trilinear filter, triple buffer, highest
/// anisotropy and hardware cursor: the simulated card has all.
fn video_caps(state: &mut LuaState) -> LuaResult<u32> {
    for _ in 0..5 {
        state.push(flag(true));
    }
    state.push(Val::Num(16.0));
    state.push(flag(true));
    Ok(7)
}

/// Color bits, depth bits and sample count of each format.
fn multisample_formats(state: &mut LuaState) -> LuaResult<u32> {
    for count in SAMPLE_COUNTS {
        for value in [BITS, BITS, f64::from(count)] {
            state.push(Val::Num(value));
        }
    }
    Ok(3 * SAMPLE_COUNTS.len() as u32)
}

fn setting(state: &LuaState, name: &str) -> LuaResult<Option<u32>> {
    let value = borrow_state(state)?.cvars.get(name);
    Ok(value.and_then(|value| value.parse().ok()))
}

fn current_multisample_format(state: &mut LuaState) -> LuaResult<u32> {
    let count = setting(state, SAMPLE_SETTING)?;
    let index = SAMPLE_COUNTS
        .iter()
        .position(|&known| Some(known) == count)
        .unwrap_or(0);
    state.push(Val::Num(index as f64 + 1.0));
    Ok(1)
}

fn set_multisample_format(state: &mut LuaState) -> LuaResult<u32> {
    let count = usize::try_from(i32::from_stack(state, 1)?)
        .ok()
        .and_then(|index| SAMPLE_COUNTS.get(index.checked_sub(1)?))
        .ok_or_else(|| plain_usage_error(state, "Usage: SetMultisampleFormat(index)"))?;
    borrow_state(state)?
        .cvars
        .set(SAMPLE_SETTING, &count.to_string());
    Ok(0)
}

/// INFERRED: 1, the right end of the slider, is full detail. The setting counts the mip levels
/// that the client leaves out, so it is the opposite.
fn terrain_detail(state: &mut LuaState) -> LuaResult<u32> {
    let left_out = setting(state, TERRAIN_SETTING)?.unwrap_or(0).min(1);
    state.push(Val::Num(f64::from(1 - left_out)));
    Ok(1)
}

fn set_terrain_detail(state: &mut LuaState) -> LuaResult<u32> {
    let left_out = if f64::from_stack(state, 1)? < 1.0 {
        "1"
    } else {
        "0"
    };
    borrow_state(state)?.cvars.set(TERRAIN_SETTING, left_out);
    Ok(0)
}
