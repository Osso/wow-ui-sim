use super::super::{LINE_TYPE_UNIT_NAME, TOOLTIP_TYPE_UNIT};
use super::builders::{empty_tooltip, push_plain_line, push_tooltip_line, stamp_data_instance};
use super::spell::tooltip_for_spell_id;
use crate::lua_api::game_data::CLASS_LABELS;
use crate::lua_api::globals::unit_api::{active_group_member_index, canonical_unit};
use crate::lua_api::globals::unit_misc::party_guid_for_index;
use crate::lua_api::methods::{borrow_state, create_string, table_get, table_set};
use crate::lua_api::state::{
    PartyMember, PlayerState, RACE_DATA, SEEDED_LOCAL_CHARACTER_GUID, SimState, TargetInfo,
};
use rilua::vm::state::LuaState;
use rilua::{LuaError, Val};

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

fn target_tooltip_info(target: &TargetInfo) -> UnitTooltipInfo {
    // R88h269 VERIFIED (70707): the creature path's optional label is the
    // CreatureType itself; only the player-like path looks up ChrClasses.
    // So a non-player target never shows its classIndex as a class name.
    UnitTooltipInfo {
        name: target.name.clone(),
        level: target.level,
        race: target.creature_type.clone(),
        class_name: class_line_for(target.is_player, target.class_index),
        color: class_color(target.class_index),
    }
}

fn player_tooltip_info(player: &PlayerState) -> UnitTooltipInfo {
    let race = RACE_DATA
        .get(player.race_index)
        .map(|(name, _, _)| (*name).to_string())
        .unwrap_or_else(|| "Unknown".to_string());
    UnitTooltipInfo {
        name: player.name.clone(),
        level: player.level,
        race,
        class_name: class_label(player.class_index),
        color: class_color(player.class_index),
    }
}

// INFERRED (R88h272 pending, audit retail-visible-ui-63 rank 2): party
// tooltips print the member race like the player route; members without a
// supplied race fall back to the player's race via `unit_tooltip_info`.
fn party_tooltip_info(member: &PartyMember, fallback_race_index: usize) -> UnitTooltipInfo {
    let race_index = member.race_index.unwrap_or(fallback_race_index);
    let race = RACE_DATA
        .get(race_index)
        .map(|(name, _, _)| (*name).to_string())
        .unwrap_or_else(|| "Unknown".to_string());
    UnitTooltipInfo {
        name: member.name.clone(),
        level: member.level,
        race,
        class_name: class_label(member.class_index),
        color: class_color(member.class_index),
    }
}

fn active_party_member<'a>(sim: &'a SimState, unit: &str) -> Option<&'a PartyMember> {
    let idx = active_group_member_index(sim, unit)?;
    sim.party_members.get(idx)
}

pub(super) fn unit_tooltip_info(state: &LuaState, unit: &str) -> Option<UnitTooltipInfo> {
    let sim = borrow_state(state).ok()?;
    match canonical_unit(&sim, unit) {
        "target" => sim.current_target.as_ref().map(target_tooltip_info),
        "focus" => sim.current_focus.as_ref().map(target_tooltip_info),
        "player" => Some(player_tooltip_info(&sim.player)),
        other => active_party_member(&sim, other)
            .map(|member| party_tooltip_info(member, sim.player.race_index)),
    }
}

pub(crate) fn unit_guid(state: &LuaState, unit: &str) -> Option<String> {
    let sim = borrow_state(state).ok()?;
    match canonical_unit(&sim, unit) {
        "player" => Some(SEEDED_LOCAL_CHARACTER_GUID.to_string()),
        "target" => sim
            .current_target
            .as_ref()
            .map(|target| target.guid.clone()),
        "focus" => sim.current_focus.as_ref().map(|target| target.guid.clone()),
        other => active_group_member_index(&sim, other).map(party_guid_for_index),
    }
}

fn push_unit_tooltip_lines(state: &mut LuaState, lines: Val, info: &UnitTooltipInfo) {
    push_tooltip_line(
        state,
        lines,
        1,
        LINE_TYPE_UNIT_NAME,
        &info.name,
        Some(info.color),
        false,
    );
    let level_text = format!("Level {}", info.level);
    push_plain_line(state, lines, 2, &level_text);
    push_plain_line(state, lines, 3, &info.race);
    if !info.class_name.is_empty() {
        push_plain_line(state, lines, 4, &info.class_name);
    }
}

/// The result of `GetUnit`. A token without a unit gives no value on Retail, PTR and Forever
/// (VERIFIED for an empty GUID, clean room answer 238).
pub(super) fn tooltip_for_unit(state: &mut LuaState, unit: &str) -> Option<Val> {
    let info = unit_tooltip_info(state, unit);
    if info.is_none() && crate::client_profile::ACTIVE.shares_retail_12_api() {
        return None;
    }
    let saved_top = state.top;
    let tooltip = empty_tooltip(state, TOOLTIP_TYPE_UNIT);
    state.push(tooltip);
    let lines = table_get(state, tooltip, "lines");
    if let Some(info) = info {
        stamp_data_instance(state, tooltip);
        push_unit_tooltip_lines(state, lines, &info);
        if let Some(guid) = unit_guid(state, unit) {
            let guid = create_string(state, &guid);
            table_set(state, tooltip, "guid", guid);
            // The stock `TooltipDataRules.HealthBar` watches this unit. VERIFIED (clean room
            // answer 339): each existing unit has it, dead or alive.
            if crate::client_profile::ACTIVE.shares_retail_12_api() {
                table_set(state, tooltip, "healthGUID", guid);
            }
        }
    }
    state.top = saved_top;
    Some(tooltip)
}

/// The record under the cursor: the record explicitly flagged
/// `under_cursor` that carries a tooltip identity. Any other shape is a miss.
/// No evidence ties cursor selection to a unit token (R88h280 Q1).
fn cursor_world_loot_record(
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

fn tooltip_for_world_record(
    state: &mut LuaState,
    guid: &str,
    object: &crate::c_api::world_loot_object::WorldLootObject,
) -> Option<Val> {
    let tooltip = match (object.spell_id, object.item_id) {
        (Some(spell_id), _) => tooltip_for_spell_id(state, spell_id),
        (None, Some(item_id)) => super::builders::tooltip_for_item_id(state, item_id),
        (None, None) => return None,
    };
    table_set(
        state,
        tooltip,
        "worldLootObjectInventoryType",
        Val::Num(f64::from(object.inventory_type)),
    );
    let guid_text = create_string(state, guid);
    table_set(state, tooltip, "worldLootObjectGUID", guid_text);
    Some(tooltip)
}

pub(super) fn tooltip_for_world_cursor(state: &mut LuaState) -> Result<Option<Val>, LuaError> {
    match cursor_world_loot_record(state)? {
        Some((guid, object)) => Ok(tooltip_for_world_record(state, &guid, &object)),
        None => Ok(None),
    }
}

pub(super) fn tooltip_for_world_loot(
    state: &mut LuaState,
    unit: &str,
) -> Result<Option<Val>, LuaError> {
    let record = {
        let sim = borrow_state(state)?;
        sim.world_loot_objects
            .objects
            .iter()
            .find(|(_, object)| object.unit_token == unit)
            .map(|(guid, object)| (guid.clone(), object.clone()))
    };
    match record {
        Some((guid, object)) => Ok(tooltip_for_world_record(state, &guid, &object)),
        None => Ok(None),
    }
}
