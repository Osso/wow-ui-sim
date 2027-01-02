//! Minimal unit helpers still referenced outside the deleted mlua module.

use super::unit_misc::{existing_guid_for_unit, party_index_for_guid};
use crate::lua_api::state::SimState;
use sim_input::TargetInfo;
use std::sync::LazyLock;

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

pub fn is_raid_group(sim: &SimState) -> bool {
    let is_raid = sim.party_is_raid.unwrap_or(sim.party_members.len() >= 6);
    sim.party_group_active && is_raid
}

pub fn active_group_member_index(sim: &SimState, unit: &str) -> Option<usize> {
    if !sim.party_group_active {
        return None;
    }
    let unit = canonical_unit(sim, unit);
    let index = match parse_party_index(unit) {
        Some(index) => index,
        // INFERRED roster order: the player is row 1; modeled peers follow.
        None if is_raid_group(sim) => parse_raid_index(unit)?.checked_sub(1)?,
        None => return None,
    };
    (index < sim.party_members.len()).then_some(index)
}

/// Gap: a pet without a supplied name has the name of the player.
pub fn pet_name(sim: &SimState) -> String {
    sim.pet.name.as_ref().unwrap_or(&sim.player.name).clone()
}

/// The token that the simulator state describes. `mouseover` names the unit of the unit frame
/// under the pointer. The `raidN` of the local player names `player`, in the roster order of
/// GetRaidRosterInfo. `target` and `focus` name `player` or `partyN` while the selected unit is
/// the player or a group member. A named unit gets its lowercase spelling.
pub fn canonical_unit<'a>(sim: &'a SimState, unit: &'a str) -> &'a str {
    let unit = resolve_pointer(sim, unit);
    if is_raid_group(sim) && parse_raid_index(unit) == Some(0) {
        return "player";
    }
    let unit = named_unit(unit).unwrap_or(unit);
    selected_unit(sim, unit)
        .and_then(|selected| own_token(sim, &selected.guid))
        .unwrap_or(unit)
}

/// The stored record of the unit that `target` or `focus` selects. Its values are the current ones
/// only for a unit outside the group.
fn selected_unit<'a>(sim: &'a SimState, token: &str) -> Option<&'a TargetInfo> {
    match token {
        "target" => sim.current_target.as_ref(),
        "focus" => sim.current_focus.as_ref(),
        _ => None,
    }
}

/// `player` or `partyN` for a GUID of the active group.
fn own_token(sim: &SimState, guid: &str) -> Option<&'static str> {
    static PARTY_TOKENS: LazyLock<[String; 40]> =
        LazyLock::new(|| std::array::from_fn(|index| format!("party{}", index + 1)));
    if guid == sim.player.guid {
        return Some("player");
    }
    if !sim.party_group_active {
        return None;
    }
    let index = party_index_for_guid(sim, guid)?;
    PARTY_TOKENS.get(index).map(String::as_str)
}

/// Each token that names the unit now: its own one, in a raid `raidN`, then `target` and `focus`.
/// A change of the unit is an event for each of them.
pub fn tokens_of_unit(sim: &SimState, unit: &str) -> Vec<String> {
    let own = canonical_unit(sim, unit);
    let guid = existing_guid_for_unit(sim, own);
    let selections = ["target", "focus"].into_iter().filter(|token| {
        let selected = selected_unit(sim, token);
        *token != own && selected.is_some_and(|selected| Some(&selected.guid) == guid.as_ref())
    });
    std::iter::once(own.to_owned())
        .chain(raid_token(sim, own))
        .chain(selections.map(str::to_owned))
        .collect()
}

/// `raidN` of the player or a member, when `own` is another token of the unit.
fn raid_token(sim: &SimState, own: &str) -> Option<String> {
    if matches!(own, "pet" | "vehicle") {
        return None;
    }
    let token = format!("raid{}", raid_roster_index(sim, own)?);
    (token != own).then_some(token)
}

/// The client token of a soft unit. A unit that is only in the list of enemies has none.
fn own_soft_token<'a>(sim: &SimState, soft: &'a str) -> Option<&'a str> {
    let Some(guid) = super::targeting_verbs::listed_enemy_guid(sim, soft) else {
        return Some(soft);
    };
    let target = sim.current_target.as_ref();
    target
        .is_some_and(|target| target.guid == guid)
        .then_some("target")
}

pub fn raid_roster_index(sim: &SimState, unit: &str) -> Option<usize> {
    if !is_raid_group(sim) {
        return None;
    }
    if matches!(canonical_unit(sim, unit), "player" | "pet" | "vehicle") {
        return Some(1);
    }
    active_group_member_index(sim, unit).map(|index| index + 2)
}

/// The unit that `mouseover` or a soft token names now. The token stays, as one with no unit, when the
/// pointer or the client selects nothing. Other tokens do not change.
pub fn resolve_pointer<'a>(sim: &'a SimState, unit: &'a str) -> &'a str {
    let pointed = if unit.eq_ignore_ascii_case("mouseover") {
        sim.mouseover.unit()
    } else {
        sim.soft_targets
            .unit(unit)
            .and_then(|soft| own_soft_token(sim, soft))
    };
    pointed.unwrap_or(unit)
}
