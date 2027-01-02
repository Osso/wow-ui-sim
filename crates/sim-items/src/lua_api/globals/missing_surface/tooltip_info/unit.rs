use super::super::{LINE_TYPE_UNIT_NAME, TOOLTIP_TYPE_UNIT};
use super::builders::{empty_tooltip, push_plain_line, push_tooltip_line, stamp_data_instance};
use super::unit_rows::{append_unit_rows, shown_name, unit_facts};
use crate::lua_api::game_data::CLASS_LABELS;
use crate::lua_api::globals::unit_api::canonical_unit;
use crate::lua_api::methods::{borrow_state, create_string, table_get, table_set};
use crate::lua_api::state::PartyMember;
use crate::lua_api::state::PlayerState;
use crate::lua_api::state::RACE_DATA;
use crate::lua_api::state::SimState;
use crate::lua_api::state::TargetInfo;
use rilua::vm::state::LuaState;
use rilua::{LuaError, LuaResult, Val};
use sim_base::lua_api::globals::group_queries::{existing_unit_level, unit_creature_type};
use sim_base::lua_api::globals::missing_surface::tooltip_info::unit::active_party_member;
pub(crate) use sim_base::lua_api::globals::missing_surface::tooltip_info::unit::unit_guid;
use sim_base::lua_api::globals::unit_api::pet_name;

fn class_color(class_index: i32) -> (f64, f64, f64) {
    match class_index {
        1 => (0.78, 0.61, 0.43),
        2 => (0.96, 0.55, 0.73),
        3 => (0.67, 0.83, 0.45),
        4 => (1.0, 0.96, 0.41),
        5 => (1.0, 1.0, 1.0),
        6 => (0.77, 0.12, 0.23),
        7 => (0.0, 0.44, 0.87),
        8 => (0.25, 0.78, 0.92),
        9 => (0.53, 0.53, 0.93),
        10 => (0.0, 1.0, 0.6),
        11 => (1.0, 0.49, 0.04),
        12 => (0.64, 0.19, 0.79),
        13 => (0.2, 0.58, 0.5),
        _ => (1.0, 1.0, 1.0),
    }
}

pub(super) struct UnitTooltipInfo {
    pub(super) name: String,
    pub(super) level: i32,
    pub(super) race: String,
    pub(super) class_name: String,
    pub(super) color: (f64, f64, f64),
}

fn class_line_for(is_player: bool, class_index: i32) -> String {
    if is_player {
        class_label(class_index)
    } else {
        String::new()
    }
}

fn class_label(class_index: i32) -> String {
    CLASS_LABELS
        .get((class_index - 1).max(0) as usize)
        .copied()
        .unwrap_or("Unknown")
        .to_string()
}

/// A player without a race has no race in the level row.
fn race_name(race_index: Option<usize>) -> String {
    let race = race_index.and_then(|index| RACE_DATA.get(index));
    race.map_or_else(String::new, |race| race.0.to_owned())
}

fn target_tooltip_info(target: &TargetInfo) -> UnitTooltipInfo {
    // R88h269 VERIFIED (70707): the creature path's optional label is the
    // CreatureType itself; only the player-like path looks up ChrClasses.
    // So a non-player target never shows its classIndex as a class name.
    UnitTooltipInfo {
        name: target.name.clone(),
        level: target.level,
        race: if target.is_player {
            race_name(target.race_index)
        } else {
            target.creature_type.clone()
        },
        class_name: class_line_for(target.is_player, target.class_index),
        color: class_color(target.class_index),
    }
}

fn player_tooltip_info(player: &PlayerState) -> UnitTooltipInfo {
    UnitTooltipInfo {
        name: player.name.clone(),
        level: player.level,
        race: race_name(Some(player.race_index)),
        class_name: class_label(player.class_index),
        color: class_color(player.class_index),
    }
}

// INFERRED (R88h272 pending, audit retail-visible-ui-63 rank 2): party
// tooltips print the member race like the player route; members without a
// supplied race fall back to the player's race via `unit_tooltip_info`.
fn party_tooltip_info(member: &PartyMember, fallback_race_index: usize) -> UnitTooltipInfo {
    UnitTooltipInfo {
        name: member.name.clone(),
        level: member.level,
        race: race_name(Some(member.race_index.unwrap_or(fallback_race_index))),
        class_name: class_label(member.class_index),
        color: class_color(member.class_index),
    }
}

/// The pet of the player. Classic clients keep the payload without rows.
fn pet_tooltip_info(sim: &SimState) -> Option<UnitTooltipInfo> {
    let has_rows = crate::client_profile::ACTIVE.shares_retail_12_api() && sim.pet.icon.is_some();
    has_rows.then(|| UnitTooltipInfo {
        name: pet_name(sim),
        level: existing_unit_level(sim, "pet"),
        race: unit_creature_type(sim, "pet").unwrap_or_default(),
        class_name: String::new(),
        color: class_color(0),
    })
}

pub(super) fn unit_tooltip_info(state: &LuaState, unit: &str) -> Option<UnitTooltipInfo> {
    let sim = borrow_state(state).ok()?;
    match canonical_unit(&sim, unit) {
        "target" => sim.current_target.as_ref().map(target_tooltip_info),
        "focus" => sim.current_focus.as_ref().map(target_tooltip_info),
        "player" => Some(player_tooltip_info(&sim.player)),
        "pet" => pet_tooltip_info(&sim),
        other => active_party_member(&sim, other)
            .map(|member| party_tooltip_info(member, sim.player.race_index)),
    }
}

fn push_unit_name(state: &mut LuaState, lines: Val, info: &UnitTooltipInfo) -> Val {
    push_tooltip_line(
        state,
        lines,
        1,
        LINE_TYPE_UNIT_NAME,
        &info.name,
        Some(info.color),
        false,
    )
}

/// The rows of the Classic clients.
fn push_classic_rows(state: &mut LuaState, lines: Val, info: &UnitTooltipInfo) {
    push_unit_name(state, lines, info);
    push_plain_line(state, lines, 2, &format!("Level {}", info.level));
    push_plain_line(state, lines, 3, &info.race);
    if !info.class_name.is_empty() {
        push_plain_line(state, lines, 4, &info.class_name);
    }
}

fn push_modern_rows(
    state: &mut LuaState,
    tooltip: Val,
    unit: &str,
    mut info: UnitTooltipInfo,
) -> LuaResult<()> {
    let facts = {
        let sim = borrow_state(state)?;
        info.name = shown_name(&sim, unit, info.name);
        unit_facts(&sim, unit)
    };
    let lines = table_get(state, tooltip, "lines");
    let name_line = push_unit_name(state, lines, &info);
    // The stock `TooltipDataRules.UnitName` gives the name the reaction color of this unit.
    let token = create_string(state, unit);
    table_set(state, name_line, "unitToken", token);
    append_unit_rows(state, tooltip, &facts, &info.race, &info.class_name)
}

fn set_unit_guid(state: &mut LuaState, tooltip: Val, unit: &str) {
    let Some(guid) = unit_guid(state, unit) else {
        return;
    };
    let guid = create_string(state, &guid);
    table_set(state, tooltip, "guid", guid);
    // The stock `TooltipDataRules.HealthBar` watches this unit. VERIFIED (clean room
    // answer 339): each existing unit has it, dead or alive.
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set(state, tooltip, "healthGUID", guid);
    }
}

/// The result of `GetUnit`. A token without a unit gives no value on Retail, PTR and Forever
/// (VERIFIED for an empty GUID, clean room answer 238).
pub fn tooltip_for_unit(state: &mut LuaState, unit: &str) -> LuaResult<Option<Val>> {
    let is_modern = crate::client_profile::ACTIVE.shares_retail_12_api();
    let info = unit_tooltip_info(state, unit);
    if info.is_none() && is_modern {
        return Ok(None);
    }
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_UNIT);
    state.push(tooltip);
    if let Some(info) = info {
        stamp_data_instance(state, tooltip);
        if is_modern {
            push_modern_rows(state, tooltip, unit, info)?;
        } else {
            let lines = table_get(state, tooltip, "lines");
            push_classic_rows(state, lines, &info);
        }
        set_unit_guid(state, tooltip, unit);
    }
    state.top = saved_top;
    Ok(Some(tooltip))
}

/// The record under the cursor: the record explicitly flagged
/// `under_cursor` that carries a tooltip identity. Any other shape is a miss.
/// No evidence ties cursor selection to a unit token (R88h280 Q1).
pub fn cursor_world_loot_record(
    state: &LuaState,
) -> Result<Option<(String, crate::c_api::world_loot_object::WorldLootObject)>, LuaError> {
    let sim = borrow_state(state)?;
    Ok(sim
        .world_loot_objects
        .objects
        .iter()
        .find(|(_, object)| object.under_cursor)
        .map(|(guid, object)| (guid.clone(), object.clone())))
}
