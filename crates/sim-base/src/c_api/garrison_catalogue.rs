//! The garrison rows of this client. Retail and PTR have them; the table export of Forever has none.

use crate::client_profile::ACTIVE;
use sim_data::garrison_buildings;
use sim_data::garrison_followers;

pub fn buildings() -> Option<&'static garrison_buildings::Catalogue> {
    ACTIVE
        .uses_retail_model()
        .then(|| &*garrison_buildings::CATALOGUE)
}

pub fn followers() -> Option<&'static garrison_followers::Catalogue> {
    ACTIVE
        .uses_retail_model()
        .then(|| &*garrison_followers::CATALOGUE)
}

/// What the spell does to the follower or the mission that it waits for.
pub fn target_spell(id: u32) -> Option<&'static garrison_followers::TargetSpell> {
    followers()?.target_spells.get(&id)
}

pub fn building(id: u32) -> Option<&'static garrison_buildings::Building> {
    buildings()?.buildings.get(&id)
}

/// The follower as the faction of the player sees it. Index 0 is the Horde.
pub fn follower_side(id: u32, horde: bool) -> Option<&'static garrison_followers::FollowerSide> {
    Some(&followers()?.sides.get(&id)?[usize::from(!horde)])
}
