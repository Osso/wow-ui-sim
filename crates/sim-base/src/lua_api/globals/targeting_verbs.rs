//! SimState-backed implementations of WoW player targeting globals.
//!
//! Migrated off `GLOBAL_NIL_STUBS` in `stubs/global_stubs.rs`. Each function
//! reads and writes `SimState::current_target`, `current_focus`,
//! `previous_target`, and `enemy_pool` then queues the matching WoW event.
//!
//! | Global               | Event fired                |
//! |----------------------|----------------------------|
//! | `TargetUnit`         | `PLAYER_TARGET_CHANGED`    |
//! | `FocusUnit`          | `PLAYER_FOCUS_CHANGED`     |
//! | `AssistUnit`         | `PLAYER_TARGET_CHANGED`    |
//! | `ClearTarget`        | `PLAYER_TARGET_CHANGED`    |
//! | `ClearFocus`         | `PLAYER_FOCUS_CHANGED`     |
//! | `IsTargetLoose`      | none (query only)          |
//! | `CanBeRaidTarget`    | none (query only)          |
//! | `GetRaidTargetIndex` | none (query only)          |
//! | `SetRaidTarget`      | `RAID_TARGET_UPDATE`       |
//! | `SetRaidTargetIcon`  | `RAID_TARGET_UPDATE`       |
//! | `TargetLastTarget`   | `PLAYER_TARGET_CHANGED`    |
//! | `TargetNearestEnemy` | `PLAYER_TARGET_CHANGED`    |
//! | `TargetNearestFriend`| `PLAYER_TARGET_CHANGED`    |
//!
//! `TargetUnit` resolves the supplied unit token against the current sim
//! state using the same token set as `UnitExists` / `UnitName`. Unrecognised
//! tokens are a silent no-op (matches real WoW: targeting an invalid unit
//! does nothing).
//!
//! Retail world observations drive spatial nearest selection. Order-only
//! enemy and party input remains separate; empty candidate sets leave selection unchanged.

use crate::lua_api::game_data::PartyMember;
use crate::lua_api::state::SimState;
use sim_input::TargetInfo;
use std::borrow::Cow;

pub fn resolve_unit_snapshot(
    st: &crate::lua_api::state::SimState,
    token: &str,
) -> Option<TargetInfo> {
    unit_record(st, token).map(Cow::into_owned)
}

/// The unit of the token, without a copy if the state holds its record.
pub fn unit_record<'a>(
    st: &'a crate::lua_api::state::SimState,
    token: &str,
) -> Option<Cow<'a, TargetInfo>> {
    let token = token.to_ascii_lowercase();
    match super::unit_api::canonical_unit(st, &token) {
        "player" | "self" => Some(Cow::Owned(player_target_info(st))),
        "target" => st.current_target.as_ref().map(Cow::Borrowed),
        "focus" => st.current_focus.as_ref().map(Cow::Borrowed),
        other => resolve_party_token(st, other)
            .map(Cow::Owned)
            .or_else(|| resolve_enemy_token(st, other)),
    }
}

fn primary_power_token(player: &crate::lua_api::state::PlayerState) -> &'static str {
    i8::try_from(player.power_type)
        .ok()
        .and_then(crate::spell_power::power_type_token)
        .unwrap_or("MANA")
}

pub fn player_target_info(st: &crate::lua_api::state::SimState) -> TargetInfo {
    TargetInfo {
        unit_id: "player".to_string(),
        name: st.player.name.clone(),
        class_index: st.player.class_index,
        level: st.player.level,
        health: st.player.health,
        health_max: st.player.health_max,
        power: st.player.power,
        power_max: st.player.power_max,
        power_type: st.player.power_type,
        power_type_name: primary_power_token(&st.player).to_string(),
        is_player: true,
        is_enemy: false,
        guid: super::unit_misc::guid_for_unit(st, "player"),
        has_vehicle_ui: st.player.has_vehicle_ui,
        interaction: Default::default(),
        classification: "normal".to_string(),
        creature_type: "Humanoid".to_string(),
        race_index: Some(st.player.race_index),
        reaction: 5,
    }
}

pub fn resolve_party_token(
    st: &crate::lua_api::state::SimState,
    token: &str,
) -> Option<TargetInfo> {
    let idx = super::unit_api::active_group_member_index(st, token)?;
    st.party_members.get(idx).map(|member| {
        let guid = super::unit_misc::guid_for_unit(st, token);
        let race_index = member.race_index.unwrap_or(st.player.race_index);
        party_member_to_target_info(member, guid, race_index)
    })
}

fn resolve_enemy_token<'a>(
    st: &'a crate::lua_api::state::SimState,
    token: &str,
) -> Option<Cow<'a, TargetInfo>> {
    let listed = st.soft_targets.unit(token).unwrap_or(token);
    let idx = listed
        .strip_prefix("enemy")
        .and_then(|rest| rest.parse::<usize>().ok())
        .and_then(|n| n.checked_sub(1))?;
    if let Some(enemy) = st.enemy_pool.get(idx) {
        return Some(Cow::Borrowed(enemy));
    }
    (idx == 0).then(|| Cow::Owned(default_enemy_target_info()))
}

/// The GUID of `enemyN`, or of a soft unit that is only in the list of enemies.
pub fn listed_enemy_guid(st: &crate::lua_api::state::SimState, token: &str) -> Option<String> {
    resolve_enemy_token(st, token).map(|enemy| enemy.guid.clone())
}

fn default_enemy_target_info() -> TargetInfo {
    TargetInfo {
        unit_id: "target".to_string(),
        name: "Hogger".to_string(),
        class_index: 1,
        level: 11,
        health: 85_000,
        health_max: 85_000,
        power: 0,
        power_max: 100,
        power_type: 1,
        power_type_name: "RAGE".to_string(),
        is_player: false,
        is_enemy: true,
        guid: "Creature-0-0-0-0-448-000001".to_string(),
        has_vehicle_ui: false,
        interaction: Default::default(),
        classification: "normal".to_string(),
        creature_type: "Humanoid".to_string(),
        race_index: None,
        reaction: 2,
    }
}

fn party_member_to_target_info(m: &PartyMember, guid: String, race_index: usize) -> TargetInfo {
    TargetInfo {
        unit_id: "target".to_string(),
        name: m.name.clone(),
        class_index: m.class_index,
        level: m.level,
        health: m.health,
        health_max: m.health_max,
        power: m.power,
        power_max: m.power_max,
        power_type: m.power_type,
        power_type_name: m.power_type_name.clone(),
        is_player: true,
        is_enemy: false,
        guid,
        has_vehicle_ui: false,
        interaction: Default::default(),
        classification: "normal".to_string(),
        creature_type: "Humanoid".to_string(),
        race_index: Some(race_index),
        reaction: 5,
    }
}

pub fn target_snapshot_for_guid(sim: &SimState, guid: &str) -> Option<TargetInfo> {
    let player = player_target_info(sim);
    if player.guid == guid {
        return Some(player);
    }
    if let Some(member) = group_member_record(sim, guid) {
        return Some(member);
    }
    sim.current_target
        .iter()
        .chain(sim.current_focus.iter())
        .chain(sim.enemy_pool.iter())
        .find(|unit| unit.guid == guid)
        .cloned()
}

fn group_member_record(sim: &SimState, guid: &str) -> Option<TargetInfo> {
    let index = super::unit_misc::party_index_for_guid(sim, guid)?;
    resolve_party_token(sim, &format!("party{}", index + 1))
}

/// Before members leave the group: a selected one stays selected with its last values.
/// UNKNOWN: whether the native client keeps the selection.
pub fn keep_selected_members(sim: &mut SimState) {
    let guids = [
        &sim.current_target,
        &sim.current_focus,
        &sim.previous_target,
    ]
    .map(|unit| unit.as_ref().map(|unit| unit.guid.clone()));
    let [target, focus, previous] =
        guids.map(|guid| guid.and_then(|guid| group_member_record(sim, &guid)));
    for (selection, member) in [
        (&mut sim.current_target, target),
        (&mut sim.current_focus, focus),
        (&mut sim.previous_target, previous),
    ] {
        if member.is_some() {
            *selection = member;
        }
    }
}

/// VERIFIED R88h260 (70688): Start records flags, a deadline and the
/// selected GUID. The deadline value and visuals remain native-UNKNOWN.
#[derive(Debug, Default, PartialEq)]
pub struct PriorityHighlightRequest {
    pub active: bool,
    pub use_start_delay: bool,
    pub deadline: Option<f64>,
    pub saved_guid: Option<String>,
}
