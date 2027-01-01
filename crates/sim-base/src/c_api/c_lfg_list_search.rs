#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::methods::borrow_state_mut;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_bridge::FromStack;
#[cfg(feature = "retail-12-1-5")]
use rilua::LuaResult;
#[cfg(feature = "retail-12-1-5")]
use rilua::vm::state::LuaState;

#[derive(Debug, Clone, Default)]
pub struct SearchMetadata {
    pub has_self: bool,
    pub quest_id: Option<u32>,
    pub scenario_id: Option<u32>,
    pub bnet_friends: Vec<String>,
    pub character_friends: Vec<String>,
    pub guild_mates: Vec<String>,
    pub defeated_encounters: Vec<String>,
    pub overall_dungeon_score: Option<f64>,
    pub best_dungeon_score: Option<DungeonScore>,
    pub dungeon_scores: Vec<DungeonScore>,
    pub pvp_ratings: Vec<PvpRating>,
}

#[derive(Debug, Clone, Copy)]
pub enum SearchTextFilter {
    Activity(u32),
    Quest(u32),
    Scenario(u32),
}

impl SearchTextFilter {
    pub fn matches(self, listing: &crate::lua_api::state_types::PremadeListing) -> bool {
        match self {
            Self::Activity(id) => listing.activity_id == id,
            Self::Quest(id) => listing.metadata.quest_id == Some(id),
            Self::Scenario(id) => listing.metadata.scenario_id == Some(id),
        }
    }
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DungeonScore {
    pub map_score: f64,
    pub map_name: String,
    pub best_run_level: i32,
    pub finished_success: bool,
    pub best_run_duration_ms: f64,
    pub best_level_increment: i32,
}

#[derive(Debug, Clone, Default, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct PvpRating {
    pub bracket: i32,
    pub rating: i32,
    pub activity_name: String,
    pub tier: i32,
}

#[cfg(feature = "retail-12-1-5")]
pub fn set_quest_activity(state: &mut LuaState) -> LuaResult<u32> {
    let quest = i32::from_stack(state, 1)?;
    let activity = Option::<u32>::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(activity) = activity {
        if !sim
            .lfg_activities
            .iter()
            .any(|row| row.activity_id == activity)
        {
            return Err(rilua::runtime_error("unknown quest group activity"));
        }
        sim.quest_log_entries
            .activity_by_quest
            .insert(quest, activity);
    } else {
        sim.quest_log_entries.activity_by_quest.remove(&quest);
    }
    Ok(0)
}
