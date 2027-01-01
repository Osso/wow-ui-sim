use crate::c_api::garrison_catalogue;
pub(in crate::c_api) use sim_base::c_api::c_garrison_followers::model::FollowerRow;
pub(in crate::c_api) use sim_base::c_api::c_garrison_followers::model::MissionPlace;
pub(in crate::c_api) use sim_base::c_api::c_garrison_followers::model::OwnedFollower;
pub(in crate::c_api) use sim_base::c_api::c_garrison_followers::model::is_max_level;
use sim_data::garrison_followers::Ability;

pub(in crate::c_api) fn ability(id: u32) -> Option<&'static Ability> {
    garrison_catalogue::followers()?.abilities.get(&id)
}
