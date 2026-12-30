//! `C_LevelSquish` (VERIFIED on Retail, PTR and Forever: clean-room answer 516).

use super::helpers::register_methods;
use super::number_argument::{NumberKind, read_usage_number};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

const MAX_LEVEL: i32 = 120;
/// The level after the squish for each level from 0 to `MAX_LEVEL`.
#[rustfmt::skip]
const SQUISHED_LEVELS: [i32; MAX_LEVEL as usize + 1] = [
    0, 1, 2, 2, 2, 3, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7, 8, 8, 9, 9,
    10, 10, 10, 11, 11, 11, 12, 12, 12, 13, 13, 13, 14, 14, 14, 15, 15,
    16, 16, 17, 17, 18, 18, 19, 19, 20, 20, 20, 21, 21, 21, 22, 22, 22,
    23, 23, 23, 24, 24, 24, 25, 25, 25, 25, 26, 26, 26, 26, 27, 27, 27,
    27, 28, 28, 28, 28, 29, 29, 29, 29, 30, 30, 31, 31, 32, 32, 33, 33,
    34, 34, 35, 35, 36, 36, 37, 37, 38, 38, 39, 39, 40, 40, 41, 41, 42,
    42, 43, 43, 44, 44, 45, 45, 46, 46, 47, 47, 48, 48, 49, 49, 50,
];
/// A follower keeps at most this distance below the maximum level.
const MAX_FOLLOWER_DISTANCE: i32 = 10;

const PLAYER_USAGE: &str = "Usage: local squishedLevel = C_LevelSquish.ConvertPlayerLevel(level)";
const FOLLOWER_USAGE: &str =
    "Usage: local squishedLevel = C_LevelSquish.ConvertFollowerLevel(level, maxFollowerLevel)";

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_LevelSquish",
        &[
            ("ConvertFollowerLevel", convert_follower_level),
            ("ConvertPlayerLevel", convert_player_level),
        ],
    )
}

fn squished_level(level: i32) -> i32 {
    SQUISHED_LEVELS[level.clamp(0, MAX_LEVEL) as usize]
}

/// The level itself is not capped at the maximum level.
fn squished_follower_level(level: i32, max_level: i32) -> i32 {
    let max_level = max_level.clamp(1, MAX_LEVEL);
    let distance = level.max(max_level - MAX_FOLLOWER_DISTANCE) - max_level;
    squished_level(max_level).wrapping_add(distance)
}

fn read_level(state: &LuaState, index: i32, usage: &str) -> LuaResult<i32> {
    read_usage_number(state, index, NumberKind::Int32, usage).map(|level| level as i32)
}

fn convert_player_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = read_level(state, 1, PLAYER_USAGE)?;
    state.push(Val::Num(squished_level(level).into()));
    Ok(1)
}

fn convert_follower_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = read_level(state, 1, FOLLOWER_USAGE)?;
    let max_level = read_level(state, 2, FOLLOWER_USAGE)?;
    state.push(Val::Num(squished_follower_level(level, max_level).into()));
    Ok(1)
}
