//! Rated PvP observations: personal spec summaries and inspected GUID replies.

use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use serde::Deserialize;
use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct RatingObservations {
    pub inspected: HashMap<String, HashMap<u32, GameRecord>>,
    #[cfg(modern_retail_api)]
    pub shuffle: Option<SpecStats>,
    #[cfg(modern_retail_api)]
    pub blitz: Option<SpecStats>,
}

#[derive(Clone, Copy, Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct GameRecord {
    pub rating: u32,
    pub played: u32,
    pub won: u32,
    pub weekly_played: u32,
    pub weekly_won: u32,
    pub rounds_played: u32,
    pub rounds_won: u32,
}
pub const BG_BLITZ: u32 = 9;

#[cfg(modern_retail_api)]
#[derive(Clone, Copy, Debug)]
pub struct SpecStats {
    pub weekly_spec: u32,
    pub weekly_count: u32,
    pub season_spec: u32,
    pub season_count: u32,
}

pub fn valid_bracket(bracket: u32) -> bool {
    (1..=BG_BLITZ).contains(&bracket)
}

pub fn arena_record(state: &mut LuaState, bracket: u32) -> LuaResult<GameRecord> {
    let sim = borrow_state(state)?;
    #[cfg(not(feature = "client-mists"))]
    let selected = &sim.inspect_honor.selected_guid;
    #[cfg(feature = "client-mists")]
    let selected = &sim.classic_inspect.selected_guid;
    Ok(selected
        .as_ref()
        .and_then(|guid| sim.pvp_ratings.inspected.get(guid))
        .and_then(|ratings| ratings.get(&bracket))
        .copied()
        .unwrap_or_default())
}
