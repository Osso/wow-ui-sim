//! Minimal unit helpers still referenced outside the deleted mlua module.

use crate::lua_api::state::SimState;

pub fn parse_party_index(unit: &str) -> Option<usize> {
    parse_group_index(unit, "party")
}

pub(crate) fn parse_raid_index(unit: &str) -> Option<usize> {
    parse_group_index(unit, "raid")
}

/// Unit tokens have no letter case (clean room answer 217).
fn parse_group_index(unit: &str, kind: &str) -> Option<usize> {
    let (prefix, number) = unit.split_at_checked(kind.len())?;
    if !prefix.eq_ignore_ascii_case(kind) {
        return None;
    }
    number.parse::<usize>().ok()?.checked_sub(1)
}

const NAMED_UNITS: [&str; 9] = [
    "player", "pet", "vehicle", "target", "focus", "npc", "questnpc", "self", "none",
];

/// The lowercase spelling of a unit that has a name and no number.
fn named_unit(unit: &str) -> Option<&'static str> {
    NAMED_UNITS
        .into_iter()
        .find(|name| name.eq_ignore_ascii_case(unit))
}

pub(crate) fn is_raid_group(sim: &SimState) -> bool {
    let is_raid = sim.party_is_raid.unwrap_or(sim.party_members.len() >= 6);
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

/// The token that the simulator state describes. `mouseover` names the unit of the unit frame
/// under the pointer. The `raidN` of the local player names `player`, in the roster order of
/// GetRaidRosterInfo. A named unit gets its lowercase spelling.
pub(crate) fn canonical_unit<'a>(sim: &'a SimState, unit: &'a str) -> &'a str {
    let unit = resolve_mouseover(sim, unit);
    if is_raid_group(sim) && parse_raid_index(unit) == Some(0) {
        "player"
    } else {
        named_unit(unit).unwrap_or(unit)
    }
}

pub(crate) fn raid_roster_index(sim: &SimState, unit: &str) -> Option<usize> {
    if !is_raid_group(sim) {
        return None;
    }
    if matches!(canonical_unit(sim, unit), "player" | "pet" | "vehicle") {
        return Some(1);
    }
    active_group_member_index(sim, unit).map(|index| index + 2)
}

/// The unit that `mouseover` names now. It stays `mouseover`, a token with no unit, when the last
/// scan found no unit under the pointer. Other tokens do not change.
pub(crate) fn resolve_mouseover<'a>(sim: &'a SimState, unit: &'a str) -> &'a str {
    if !unit.eq_ignore_ascii_case("mouseover") {
        return unit;
    }
    sim.mouseover.unit().unwrap_or(unit)
}
