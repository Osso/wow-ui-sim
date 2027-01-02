//! `IsGraphicsSettingValueSupported`: the options of the graphics settings on a normal desktop.
//!
//! VERIFIED (clean room request 108) on Mists 5.5.4.70631, Retail 12.1.5.70688 and Forever
//! 1.60.1.70707. INFERRED: PTR uses the Retail settings. UNKNOWN: Era and Anniversary; their
//! `Graphics.lua` is the same file as on Mists, thus they use the Mists settings.
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::frame::methods::methods_helpers::numeric_f64;
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

const USAGE: &str = "Usage: IsGraphicsSettingValueSupported(cvar, optionIndex [, isRaid])";
const SUPPORTED: u8 = 0;
const OUT_OF_RANGE: u8 = 1;
const UNKNOWN_SETTING: u8 = 42;

/// A setting name without its `graphics` or `raidGraphics` prefix, and its number of options.
type SettingOptions = (&'static str, i32);

const MISTS_SETTINGS: &[SettingOptions] = &[
    ("TextureResolution", 2),
    ("ProjectedTextures", 2),
    ("GroundClutter", 10),
    ("EnvironmentDetail", 10),
    ("ShadowQuality", 6),
    ("LiquidDetail", 4),
    ("ParticleDensity", 6),
    ("SSAO", 5),
    ("Sunshafts", 3),
];
/// Mists has this setting only for raids. The client has 9 options, but options 4 to 8 are
/// above its maximum far clip and give the same code as an index out of range.
const MISTS_RAID_VIEW_DISTANCE: SettingOptions = ("ViewDistance", 4);

const RETAIL_SETTINGS: &[SettingOptions] = &[
    ("TextureResolution", 3),
    ("SpellDensity", 3),
    ("ProjectedTextures", 2),
    ("ViewDistance", 10),
    ("GroundClutter", 10),
    ("EnvironmentDetail", 10),
    ("ShadowQuality", 6),
    ("LiquidDetail", 4),
    ("ParticleDensity", 6),
    ("SSAO", 5),
    ("DepthEffects", 4),
    ("ComputeEffects", 5),
    ("OutlineMode", 3),
];

const FOREVER_SETTINGS: &[SettingOptions] = &[
    ("TextureResolution", 3),
    ("SpellDensity", 3),
    ("ProjectedTextures", 2),
    ("ViewDistance", 10),
    ("GroundClutter", 10),
    ("EnvironmentDetail", 10),
    ("ShadowQuality", 6),
    ("LiquidDetail", 4),
    ("ParticleDensity", 5),
    ("SSAO", 5),
    ("DepthEffects", 4),
    ("ComputeEffects", 5),
    ("OutlineMode", 3),
    ("LightMode", 4),
    ("PBRLiquidDetail", 3),
];

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        state.global,
        "IsGraphicsSettingValueSupported",
        is_setting_value_supported,
    )
}

/// The result is an error code; 0 is supported (INFERRED).
fn is_setting_value_supported(state: &mut LuaState) -> LuaResult<u32> {
    let name = read_setting_name(state)?;
    let index =
        numeric_f64(state, stack_val(state, 2)).ok_or_else(|| plain_usage_error(state, USAGE))?;
    let is_raid = bool::from_stack(state, 3)?;
    let index = (index as i32).max(0);
    let code = match option_count(&name, is_raid) {
        None => UNKNOWN_SETTING,
        Some(count) if index >= count => OUT_OF_RANGE,
        Some(_) => supplied_option_code(state, &name, index)?.unwrap_or(SUPPORTED),
    };
    state.push(Val::Num(f64::from(code)));
    Ok(1)
}

/// A number also passes the native type test; no setting has a number as its name.
fn read_setting_name(state: &LuaState) -> LuaResult<String> {
    match stack_val(state, 1) {
        Val::Num(number) => Ok(number.to_string()),
        value => val_to_string(state, value).ok_or_else(|| plain_usage_error(state, USAGE)),
    }
}

fn option_count(name: &str, is_raid: bool) -> Option<i32> {
    let prefix = if is_raid { "raidGraphics" } else { "graphics" };
    let setting = name.strip_prefix(prefix)?;
    let settings = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => RETAIL_SETTINGS,
        ClientProfile::WowForever => FOREVER_SETTINGS,
        _ => MISTS_SETTINGS,
    };
    let has_raid_view_distance = is_raid && !ACTIVE.shares_retail_12_api();
    settings
        .iter()
        .chain(has_raid_view_distance.then_some(&MISTS_RAID_VIEW_DISTANCE))
        .find(|(known, _)| *known == setting)
        .map(|&(_, count)| count)
}

/// The code of other hardware, for example without compute support.
fn supplied_option_code(state: &LuaState, name: &str, index: i32) -> LuaResult<Option<u8>> {
    let key = (name.to_ascii_lowercase(), index);
    Ok(borrow_state(state)?
        .video_capability_bytes
        .graphics
        .quality_option_codes
        .get(&key)
        .copied())
}
