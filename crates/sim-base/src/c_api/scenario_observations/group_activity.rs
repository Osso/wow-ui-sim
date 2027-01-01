use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct GroupActivity {
    pub invitations_allowed: bool,
    pub delve_complete: bool,
    pub delve_in_progress: bool,
    pub abandon_vote_cooldown: Option<VoteCooldown>,
    nearby_creatures: BTreeMap<u32, Vec<CreaturePosition>>,
    #[cfg(modern_retail_api)]
    nearby_game_objects: BTreeMap<u32, Vec<CreaturePosition>>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VoteCooldown {
    pub duration_seconds: f64,
    pub time_left_seconds: f64,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct CreaturePosition {
    x: f64,
    y: f64,
    distance: f64,
}

pub fn closest_creature_position(state: &LuaState, id: u32) -> LuaResult<Option<[f64; 3]>> {
    let sim = super::borrow_state(state)?;
    let closest = closest_position(
        sim.scenario_observations
            .group_activity
            .nearby_creatures
            .get(&id),
    );
    Ok(closest)
}

#[cfg(modern_retail_api)]
pub fn closest_game_object_position(state: &LuaState, id: u32) -> LuaResult<Option<[f64; 3]>> {
    let sim = super::borrow_state(state)?;
    let positions = sim
        .scenario_observations
        .group_activity
        .nearby_game_objects
        .get(&id);
    Ok(closest_position(positions))
}

fn closest_position(positions: Option<&Vec<CreaturePosition>>) -> Option<[f64; 3]> {
    positions.and_then(|positions| {
        positions
            .iter()
            .min_by(|a, b| a.distance.total_cmp(&b.distance))
            .map(|position| [position.x, position.y, position.distance])
    })
}
