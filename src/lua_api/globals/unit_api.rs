//! Minimal unit helpers still referenced outside the deleted mlua module.

use crate::lua_api::state::SimState;

pub fn parse_party_index(unit: &str) -> Option<usize> {
    let suffix = unit.strip_prefix("party")?;
    let index: usize = suffix.parse().ok()?;
    index.checked_sub(1)
}

pub(crate) fn parse_raid_index(unit: &str) -> Option<usize> {
    let index: usize = unit.strip_prefix("raid")?.parse().ok()?;
    index.checked_sub(1)
}

pub(crate) fn is_raid_group(sim: &SimState) -> bool {
    #[cfg(any(
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    let is_raid = sim.party_is_raid.unwrap_or(sim.party_members.len() >= 6);
    #[cfg(not(any(
        feature = "client-retail",
        feature = "client-wowforever",
        feature = "client-wrath"
    )))]
    let is_raid = sim.party_members.len() >= 6;
    sim.party_group_active && is_raid
}

pub(crate) fn active_group_member_index(sim: &SimState, unit: &str) -> Option<usize> {
    if !sim.party_group_active {
        return None;
    }
    let index = match parse_party_index(unit) {
        Some(index) => index,
        // INFERRED roster order: the player is row 1; modeled peers follow.
        None if is_raid_group(sim) => parse_raid_index(unit)?.checked_sub(1)?,
        None => return None,
    };
    (index < sim.party_members.len()).then_some(index)
}

/// Gap: a pet without a supplied name has the name of the player.
pub(crate) fn pet_name(sim: &SimState) -> String {
    sim.pet.name.as_ref().unwrap_or(&sim.player.name).clone()
}

/// Resolve the local player's raid alias using the same order as GetRaidRosterInfo.
pub(crate) fn canonical_raid_player<'a>(sim: &SimState, unit: &'a str) -> &'a str {
    if is_raid_group(sim) && parse_raid_index(unit) == Some(0) {
        "player"
    } else {
        unit
    }
}

pub(crate) fn raid_roster_index(sim: &SimState, unit: &str) -> Option<usize> {
    if !is_raid_group(sim) {
        return None;
    }
    if matches!(
        canonical_raid_player(sim, unit),
        "player" | "pet" | "vehicle"
    ) {
        return Some(1);
    }
    active_group_member_index(sim, unit).map(|index| index + 2)
}
