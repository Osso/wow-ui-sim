//! The garrison rows of this client. Retail and PTR have them; the table export of Forever has none.

use crate::client_profile::ACTIVE;
use sim_data::garrison_auto_spell::GARR_AUTO_SPELLS;
use sim_data::garrison_follower_xp::FOLLOWER_LEVEL_XP;
use sim_data::{garrison_buildings, garrison_followers, garrison_missions, garrison_shipments};

/// ID, name, cooldown, duration, school mask, icon, preview mask, tutorial flag, thorns.
type AutoSpell = (u32, &'static str, u32, u32, u32, u32, u32, u32, bool);

pub(super) fn shipments() -> Option<&'static garrison_shipments::Catalogue> {
    ACTIVE
        .uses_retail_model()
        .then(|| &*garrison_shipments::CATALOGUE)
}

pub(super) fn buildings() -> Option<&'static garrison_buildings::Catalogue> {
    ACTIVE
        .uses_retail_model()
        .then(|| &*garrison_buildings::CATALOGUE)
}

pub(super) fn missions() -> Option<&'static garrison_missions::Catalogue> {
    ACTIVE
        .uses_retail_model()
        .then(|| &*garrison_missions::CATALOGUE)
}

pub(super) fn followers() -> Option<&'static garrison_followers::Catalogue> {
    ACTIVE
        .uses_retail_model()
        .then(|| &*garrison_followers::CATALOGUE)
}

/// Follower type, level and experience for the next level.
pub(super) fn follower_level_xp() -> &'static [(i32, i32, i32)] {
    if ACTIVE.uses_retail_model() {
        FOLLOWER_LEVEL_XP
    } else {
        &[]
    }
}

pub(super) fn auto_spells() -> &'static [AutoSpell] {
    if ACTIVE.uses_retail_model() {
        GARR_AUTO_SPELLS
    } else {
        &[]
    }
}

pub(super) fn building(id: u32) -> Option<&'static garrison_buildings::Building> {
    buildings()?.buildings.get(&id)
}

/// The building of the next or an earlier level of the same kind.
pub(super) fn building_of_level(
    of: &garrison_buildings::Building,
    level: u32,
) -> Option<(u32, &'static garrison_buildings::Building)> {
    let wanted = (of.garrison_type, of.building_type, level);
    let mut rows = buildings()?.buildings.iter();
    rows.find(|(_, row)| (row.garrison_type, row.building_type, row.level) == wanted)
        .map(|(id, row)| (*id, row))
}

/// The buildings that fit on a plot of the garrison; `None` for an unknown plot.
pub(super) fn buildings_for_plot(plot_instance_id: u32) -> Option<impl Iterator<Item = u32>> {
    let rows = buildings()?;
    let plot = rows.plot_instances.get(&plot_instance_id)?.plot_id;
    let fitting = rows.plot_buildings.iter();
    Some(
        fitting
            .filter(move |row| row.plot_id == plot)
            .map(|row| row.building_id),
    )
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
