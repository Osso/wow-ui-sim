use crate::lua_api::state_types::WorldState;

/// One-based position of a rank name. INFERRED: an unknown name is the lowest rank.
pub fn rank_index_of_name(world: &WorldState, name: &str) -> i32 {
    let position = world.guild_ranks.iter().position(|rank| rank.name == name);
    position.map_or_else(|| lowest_rank_index(world), |index| index as i32 + 1)
}

pub fn lowest_rank_index(world: &WorldState) -> i32 {
    if world.guild_ranks.is_empty() {
        1
    } else {
        world.guild_ranks.len() as i32
    }
}
