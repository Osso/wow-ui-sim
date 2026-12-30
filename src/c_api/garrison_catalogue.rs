//! The garrison rows of this client. Retail and PTR have them; the table export of Forever has none.

use crate::client_profile::ACTIVE;
use sim_data::{garrison_buildings, garrison_followers, garrison_shipments};

pub(super) fn shipments() -> Option<&'static garrison_shipments::Catalogue> {
    ACTIVE
        .uses_retail_model()
        .then(|| &*garrison_shipments::CATALOGUE)
}

fn buildings() -> Option<&'static garrison_buildings::Catalogue> {
    ACTIVE
        .uses_retail_model()
        .then(|| &*garrison_buildings::CATALOGUE)
}

fn followers() -> Option<&'static garrison_followers::Catalogue> {
    ACTIVE
        .uses_retail_model()
        .then(|| &*garrison_followers::CATALOGUE)
}

pub(super) fn building(id: u32) -> Option<&'static garrison_buildings::Building> {
    buildings()?.buildings.get(&id)
}

pub(super) fn is_garrison_type(id: u32) -> bool {
    buildings().is_some_and(|rows| rows.garrison_types.contains_key(&id))
}

/// The follower as the faction of the player sees it. Index 0 is the Horde.
pub(super) fn follower_side(
    id: u32,
    horde: bool,
) -> Option<&'static garrison_followers::FollowerSide> {
    Some(&followers()?.sides.get(&id)?[usize::from(!horde)])
}
