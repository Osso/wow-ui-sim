use crate::lua_api::globals::missing_surface::tooltip_info::named_color;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// EMULATED: WM94/WM108 leave the published data type UNKNOWN.
pub const TOOLTIP_TYPE_ARTIFACT_POWER: f64 = 1.0;
pub const LINE_TYPE_SPELL_NAME: f64 = 13.0;
pub const LINE_TYPE_PLAIN: f64 = 0.0;
pub const LINE_TYPE_BLANK: f64 = 1.0;
pub const LINE_TYPE_SPELL_DESCRIPTION: f64 = 34.0;
pub const BLANK_TEXT: &str = " ";
/// WM108 §A1 masks read by this tooltip path.
pub const FLAG_RANK_ONE: u32 = 0x40;
pub const FLAG_END_GAME_UNLINKED: u32 = 0x4;
const FLAG_RANK_LIMIT_UNCAPPED: u32 = 0x8;
const FLAG_BONUS_ADJUST: u32 = 0x10;
const FLAG_TIER_SCALED_MAX: u32 = 0x20;
/// WM108 §A1: the rank-limit helper substitutes 255.
const RANK_LIMIT_UNCAPPED: i64 = 255;
pub const USAGE: &str = "Usage: local data = C_TooltipInfo.GetArtifactPowerByID(powerID)";

pub struct PowerRecord {
    pub max_purchasable_rank: u32,
    pub flags: u32,
    pub tier: u32,
}

/// The stored totals for one power. Missing state supplies zero counts, which is
/// not an unconditional rejection (WM94 §5).
pub fn stored_power(
    state: &LuaState,
    power_id: i32,
) -> LuaResult<crate::lua_api::state::ArtifactPowerInfo> {
    let sim = borrow_state(state)?;
    Ok(sim
        .viewed_artifact
        .powers
        .get(&power_id)
        .cloned()
        .unwrap_or_default())
}

pub fn selected_rank(flags: u32, stored_rank: i32) -> i32 {
    if flags & FLAG_RANK_ONE != 0 || stored_rank == 0 {
        1
    } else {
        stored_rank
    }
}

/// `MaxPurchasableRank` plus the tier adjustment and the 255 rank limit.
pub fn displayed_maximum(state: &LuaState, power: &PowerRecord) -> LuaResult<i64> {
    let sim = borrow_state(state)?;
    let artifact_tier = sim
        .viewed_artifact
        .info
        .as_ref()
        .map_or(0, |info| i64::from(info.tier));
    let mut maximum = i64::from(power.max_purchasable_rank);
    if power.flags & FLAG_TIER_SCALED_MAX != 0 {
        maximum += artifact_tier - i64::from(power.tier);
    }
    if power.flags & FLAG_RANK_LIMIT_UNCAPPED != 0 {
        maximum = RANK_LIMIT_UNCAPPED;
    }
    Ok(maximum.clamp(0, RANK_LIMIT_UNCAPPED))
}

/// `INCREASE_STAT_COLOR` for a nonzero displayed bonus, else `HIGHLIGHT_FONT_COLOR`.
pub fn rank_row_color(
    state: &mut LuaState,
    flags: u32,
    stored_bonus: i32,
) -> Option<(f64, f64, f64)> {
    let bonus = if flags & FLAG_BONUS_ADJUST != 0 && stored_bonus > 0 {
        stored_bonus - 1
    } else {
        stored_bonus
    };
    if bonus != 0 {
        named_color(state, "INCREASE_STAT_COLOR")
    } else {
        named_color(state, "HIGHLIGHT_FONT_COLOR")
    }
}
