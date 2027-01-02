use crate::artifacts::FIRST_TIER;
use crate::lua_api::globals::missing_surface::tooltip_info::named_color;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_base::c_api::tooltip_power_catalog_data::{ARTIFACT_POWER_RANKS, ARTIFACT_POWERS};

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

/// The maximum for the tier of the viewed artifact; without a view it is the first tier.
pub fn displayed_maximum(state: &LuaState, power: &PowerRecord) -> LuaResult<i64> {
    let sim = borrow_state(state)?;
    let tier = sim
        .viewed_artifact
        .info
        .as_ref()
        .map_or(FIRST_TIER, |info| info.tier);
    Ok(maximum_rank(power, tier))
}

/// `MaxPurchasableRank` plus the tier adjustment and the 255 rank limit. Lua counts the tiers of
/// an artifact from 1, the table of the powers from 0.
pub fn maximum_rank(power: &PowerRecord, artifact_tier: i32) -> i64 {
    if power.flags & FLAG_RANK_LIMIT_UNCAPPED != 0 {
        return RANK_LIMIT_UNCAPPED;
    }
    let mut maximum = i64::from(power.max_purchasable_rank);
    if power.flags & FLAG_TIER_SCALED_MAX != 0 {
        maximum += (i64::from(artifact_tier - FIRST_TIER) - i64::from(power.tier)).max(0);
    }
    maximum.clamp(0, RANK_LIMIT_UNCAPPED)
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

pub fn power_record(power_id: i32) -> Option<PowerRecord> {
    let power_id = u32::try_from(power_id).ok()?;
    let index = ARTIFACT_POWERS
        .binary_search_by_key(&power_id, |&(id, _, _, _, _)| id)
        .ok()?;
    let (_, _artifact_id, max_purchasable_rank, flags, tier) = ARTIFACT_POWERS[index];
    Some(PowerRecord {
        max_purchasable_rank,
        flags,
        tier,
    })
}

pub fn rank_spell(power_id: i32, rank: i32) -> Option<u32> {
    let power_id = u32::try_from(power_id).ok()?;
    let rank_index = u8::try_from(rank.checked_sub(1)?).ok()?;
    let key = (power_id, rank_index);
    ARTIFACT_POWER_RANKS
        .binary_search_by_key(&key, |&(id, index, _)| (id, index))
        .ok()
        .map(|index| ARTIFACT_POWER_RANKS[index].2)
}
