//! Minimal unit helpers still referenced outside the deleted mlua module.

use crate::lua_api::globals::group_queries::unit_exists_in_state;
use crate::lua_api::state::SimState;
use crate::widget::{AttributeValue, Frame};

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
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    let is_raid = sim.party_is_raid.unwrap_or(sim.party_members.len() >= 6);
    #[cfg(not(any(
        feature = "retail-12-1-5",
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

/// The token that the simulator state describes. `mouseover` names the unit of the unit frame
/// under the pointer. The `raidN` of the local player names `player`, in the roster order of
/// GetRaidRosterInfo.
pub(crate) fn canonical_unit<'a>(sim: &'a SimState, unit: &'a str) -> &'a str {
    let unit = resolve_mouseover(sim, unit);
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
    if matches!(canonical_unit(sim, unit), "player" | "pet" | "vehicle") {
        return Some(1);
    }
    active_group_member_index(sim, unit).map(|index| index + 2)
}

/// The unit that `mouseover` names now. It stays `mouseover`, a token with no unit, when no unit
/// frame is under the pointer. Other tokens do not change.
pub(crate) fn resolve_mouseover<'a>(sim: &'a SimState, unit: &'a str) -> &'a str {
    if !unit.eq_ignore_ascii_case("mouseover") {
        return unit;
    }
    mouseover_frame_unit(sim).unwrap_or(unit)
}

/// The `unit` attribute of the unit frame under the pointer. Nothing is stored: the pointer focus,
/// the visibility and the attributes are read at each call.
fn mouseover_frame_unit(sim: &SimState) -> Option<&str> {
    let mut id = sim.hovered_frame?;
    if !sim.widgets.is_ancestor_visible(id) {
        return None;
    }
    loop {
        let frame = sim.widgets.get(id)?;
        if let Some(AttributeValue::String(unit)) = frame.attributes.get("unit") {
            return Some(unit);
        }
        if !uses_parent_unit(frame) {
            return None;
        }
        id = frame.parent_id?;
    }
}

/// The rule of vendor `SecureButton_GetModifiedAttribute` for a frame without its own `unit`.
/// The health and power bars of the vendor unit frames use it.
fn uses_parent_unit(frame: &Frame) -> bool {
    ["useparent-unit", "useparent*"].iter().any(|name| {
        !matches!(
            frame.attributes.get(*name),
            None | Some(AttributeValue::Nil | AttributeValue::Boolean(false))
        )
    })
}

impl SimState {
    /// Move the pointer focus. True when the unit under the pointer is another one than before:
    /// the caller then sends `UPDATE_MOUSEOVER_UNIT` (INFERRED).
    pub fn set_hovered_frame(&mut self, frame: Option<u64>) -> bool {
        let before = present_mouseover_unit(self).map(str::to_owned);
        self.hovered_frame = frame;
        present_mouseover_unit(self) != before.as_deref()
    }
}

/// The unit under the pointer for which `UnitExists` is true.
fn present_mouseover_unit(sim: &SimState) -> Option<&str> {
    mouseover_frame_unit(sim).filter(|unit| unit_exists_in_state(sim, unit))
}
