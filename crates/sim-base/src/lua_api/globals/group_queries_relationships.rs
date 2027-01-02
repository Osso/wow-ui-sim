use super::super::unit_api::active_group_member_index;
use super::super::unit_api::canonical_unit;
use super::super::unit_reaction::relation_to_player;
use super::visible_party_member;
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// The combat lockdown closes a range check only for a unit that exists and has the relation
/// that the client asks for (VERIFIED, clean room 554). INFERRED: the relation is "friendly".
pub fn range_refused(state: &mut LuaState, function: &str, unit: &str) -> LuaResult<bool> {
    let relation = relation_to_player(&*borrow_state(state)?, unit);
    let is_friend = relation.is_some_and(|relation| relation.is_friend());
    Ok(is_friend && refused_inside(state, function)?)
}

pub fn is_group_leader(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    let active = st.party_group_active && !st.party_members.is_empty();
    if !active {
        false
    } else if matches!(canonical_unit(st, unit), "player" | "pet" | "vehicle") {
        st.party_leader_index.is_none()
    } else if let Some(idx) = active_group_member_index(st, canonical_unit(st, unit)) {
        st.party_leader_index == Some(idx)
    } else {
        false
    }
}

#[cfg(feature = "retail-12-0-7")]
pub fn is_group_assistant(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    crate::c_api::c_party_info::roles_1207::is_assistant(st, unit)
}

#[cfg(feature = "client-wrath")]
pub fn is_group_assistant(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    let name = if matches!(canonical_unit(st, unit), "player" | "pet" | "vehicle") {
        Some(st.player.name.as_str())
    } else {
        visible_party_member(st, unit).map(|member| member.name.as_str())
    };
    name.is_some_and(|name| st.everyone_assistant || st.party_assistants.contains(name))
}

#[cfg(not(any(feature = "retail-12-0-7", feature = "client-wrath")))]
pub fn is_group_assistant(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    st.everyone_assistant
        && (matches!(canonical_unit(st, unit), "player" | "pet" | "vehicle")
            || visible_party_member(st, unit).is_some())
}

pub fn is_unit_dead(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    match canonical_unit(st, unit) {
        "player" | "pet" | "vehicle" => st.player.health <= 0,
        "target" => st.current_target.as_ref().is_some_and(|t| t.health <= 0),
        "focus" => st.current_focus.as_ref().is_some_and(|t| t.health <= 0),
        other => visible_party_member(st, other).is_some_and(|m| m.health <= 0),
    }
}

/// `UnitIsConnected(unit)` — party tokens read modeled connection state;
/// other known unit tokens retain their existing presence-based behavior.
pub fn unit_is_connected_in_state(st: &SimState, unit: &str) -> bool {
    match canonical_unit(st, unit) {
        "player" | "pet" | "vehicle" => true,
        "target" => st.current_target.is_some(),
        "focus" => st.current_focus.is_some(),
        other if crate::lua_api::globals::unit_api::parse_party_index(other).is_some() => {
            visible_party_member(st, other).is_some_and(|member| member.connected)
        }
        other => visible_party_member(st, other).is_some(),
    }
}

fn opposing_faction_name(faction: &str) -> &'static str {
    if faction == "Horde" {
        "Alliance"
    } else {
        "Horde"
    }
}

fn target_faction<'a>(is_enemy: bool, player_faction: &'a str) -> &'a str {
    if is_enemy {
        opposing_faction_name(player_faction)
    } else {
        player_faction
    }
}

pub fn faction_group_for_unit(st: &SimState, unit: &str, player_faction: &str) -> Option<String> {
    match canonical_unit(st, unit) {
        "player" | "pet" | "vehicle" => Some(player_faction.to_owned()),
        "target" => st
            .current_target
            .as_ref()
            .map(|target| target_faction(target.is_enemy, player_faction).to_owned()),
        "focus" => st
            .current_focus
            .as_ref()
            .map(|target| target_faction(target.is_enemy, player_faction).to_owned()),
        #[cfg(feature = "retail-12-1-5")]
        other => visible_party_member(st, other).map(|member| {
            member
                .faction_group
                .clone()
                .unwrap_or_else(|| player_faction.to_owned())
        }),
        #[cfg(not(feature = "retail-12-1-5"))]
        other if visible_party_member(st, other).is_some() => Some(player_faction.to_owned()),
        #[cfg(not(feature = "retail-12-1-5"))]
        _ => None,
    }
}
