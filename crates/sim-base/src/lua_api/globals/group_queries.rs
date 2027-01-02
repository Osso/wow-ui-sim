//! Group / unit-query globals backed by `SimState`.
//!
//! Mirrors `unit_api_extra.rs`'s mlua implementations so that
//! `A_Admin.SetPartySize(N)` actually makes `UnitExists("party1")`,
//! `IsInGroup()`, `GetNumGroupMembers()`, `UnitName("party1")`,
//! `UnitClass("party1")`, and `UnitLevel("party1")` report real
//! simulated state. Without these overrides the env_init.rs stubs keep
//! returning the player/default values, and PartyFrame never leaves its
//! XML placeholder path.
//!
//! Called once from `admin::register_all` after the A_Admin table
//! is installed, so the globals are in place before any addon script runs.
//!
//! Registering these here keeps the admin module focused on the
//! A_Admin RustFn table; group/unit queries have different semantics and
//! share no code with it.

#[path = "group_queries_relationships.rs"]
pub mod relationships;
use super::unit_api::active_group_member_index;
use super::unit_api::canonical_unit;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn active_party_count(state: &mut LuaState) -> LuaResult<usize> {
    let st = borrow_state(state)?;
    Ok(if st.party_group_active {
        st.party_members.len()
    } else {
        0
    })
}

pub fn unit_exists_in_state(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    if st.soft_targets.unit(unit).is_some() {
        let is_interact = unit.eq_ignore_ascii_case("softinteract");
        return super::targeting_verbs::unit_record(st, unit)
            .is_some_and(|found| !(is_interact && found.interaction.is_game_object));
    }
    let unit = canonical_unit(st, unit);
    if let Some(base) = unit.strip_suffix("target") {
        let supported = matches!(base, "target" | "focus")
            || crate::lua_api::globals::unit_api::parse_party_index(base).is_some();
        if supported {
            return unit_exists_in_state(st, base) && st.unit_target_guids.contains_key(base);
        }
    }
    match unit {
        "" => false,
        "player" => true,
        "pet" => st.pet.icon.is_some(),
        "vehicle" => st.player.in_vehicle,
        "questnpc" => st.quest_npc.is_some(),
        "npc" => st.current_npc.is_some(),
        "target" => st.current_target.is_some(),
        "focus" => st.current_focus.is_some(),
        other => {
            if st.arena_opponents.contains_key(other) {
                return true;
            }
            active_group_member_index(st, other).is_some()
        }
    }
}

/// The record of a soft unit that is only in the list of enemies.
fn listed_enemy<'a>(
    st: &'a crate::lua_api::state::SimState,
    unit: &str,
) -> Option<std::borrow::Cow<'a, sim_input::TargetInfo>> {
    st.soft_targets.unit(unit)?;
    super::targeting_verbs::unit_record(st, unit).filter(|found| found.is_enemy)
}

/// The name of a unit, or `None` if there is no such unit now. A unit without a known name is
/// "Unknown".
pub fn unit_name_for(state: &LuaState, unit: &str) -> LuaResult<Option<String>> {
    let st = borrow_state(state)?;
    if !unit_exists_in_state(&st, unit) {
        return Ok(None);
    }
    let name = match canonical_unit(&st, unit) {
        "player" | "vehicle" => Some(st.player.name.clone()),
        "pet" => Some(super::unit_api::pet_name(&st)),
        "npc" => st.current_npc.as_ref().map(|npc| npc.name.clone()),
        "questnpc" => st.quest_npc.as_ref().map(|npc| npc.name.clone()),
        "target" => st.current_target.as_ref().map(|target| target.name.clone()),
        "focus" => st.current_focus.as_ref().map(|target| target.name.clone()),
        other => visible_party_member(&st, other)
            .map(|member| member.name.clone())
            .or_else(|| listed_enemy(&st, unit).map(|enemy| enemy.name.clone())),
    };
    Ok(Some(name.unwrap_or_else(|| "Unknown".to_string())))
}

/// The name of the player with the title inside. INFERRED R88h261: without a separate PvP rank.
pub fn titled_player_name(st: &crate::lua_api::state::SimState) -> String {
    let name = &st.player.name;
    match st.title_display_formats.get(&st.current_title) {
        Some(format) => format.replace("%s", name),
        None => name.clone(),
    }
}

/// On Retail and PTR the pet has the level of its owner. INFERRED: on the other clients a pet
/// gains its own levels, so the supplied level counts.
pub fn pet_level(st: &crate::lua_api::state::SimState) -> i32 {
    let own = st.pet.vitals.as_ref().map(|pet| pet.level);
    own.filter(|_| !crate::client_profile::ACTIVE.uses_retail_model())
        .unwrap_or(st.player.level)
}

/// The creature type of a unit that exists. INFERRED: each player is a humanoid. The pet has the
/// supplied type, if the host knows one.
pub fn unit_creature_type(st: &crate::lua_api::state::SimState, unit: &str) -> Option<String> {
    if !unit_exists_in_state(st, unit) {
        return None;
    }
    if canonical_unit(st, unit) == "pet" {
        let found = st.pet.creature_type_id;
        let found = found.and_then(crate::c_api::creature_type::by_id)?;
        return Some(found.name.to_string());
    }
    let record = super::targeting_verbs::unit_record(st, unit);
    Some(record.map_or_else(
        || "Humanoid".to_string(),
        |record| record.creature_type.clone(),
    ))
}

pub fn existing_unit_level(st: &crate::lua_api::state::SimState, unit: &str) -> i32 {
    let level = match canonical_unit(st, unit) {
        "pet" => Some(pet_level(st)),
        "player" | "vehicle" => Some(st.player.level),
        "target" => st.current_target.as_ref().map(|target| target.level),
        "focus" => st.current_focus.as_ref().map(|target| target.level),
        other => visible_party_member(st, other).map(|member| member.level),
    };
    level.unwrap_or(1)
}

/// The class of a unit that exists. A unit without a known class is a paladin.
pub fn unit_class_index(st: &crate::lua_api::state::SimState, unit: &str) -> i32 {
    let class_index = match canonical_unit(st, unit) {
        "player" | "pet" | "vehicle" => Some(st.player.class_index),
        "target" => st.current_target.as_ref().map(|target| target.class_index),
        "focus" => st.current_focus.as_ref().map(|target| target.class_index),
        other => match st.arena_opponents.get(other) {
            Some(opponent) => Some(opponent.class_index),
            None => visible_party_member(st, other).map(|member| member.class_index),
        },
    };
    class_index.unwrap_or(2)
}

/// Whether the unit is open to player combat. Only Retail and PTR can supply it for a group member.
pub fn is_pvp_unit(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    let is_pvp_player = canonical_unit(st, unit) == "player" && st.player.pvp_actual;
    #[cfg(feature = "retail-12-1-5")]
    let is_pvp_member =
        visible_party_member(st, unit).is_some_and(|member| member.pvp == Some(true));
    #[cfg(not(feature = "retail-12-1-5"))]
    let is_pvp_member = false;
    is_pvp_player || is_pvp_member
}

pub fn visible_party_member<'a>(
    st: &'a crate::lua_api::state::SimState,
    unit: &str,
) -> Option<&'a crate::lua_api::state::PartyMember> {
    active_group_member_index(st, unit).map(|index| &st.party_members[index])
}

pub fn is_friendly_unit(state: &mut LuaState, unit: &str) -> LuaResult<bool> {
    let st = borrow_state(state)?;
    Ok(match canonical_unit(&st, unit) {
        "player" | "pet" | "vehicle" => true,
        "target" => st
            .current_target
            .as_ref()
            .map(|target| !target.is_enemy || target.reaction >= 4)
            .unwrap_or(true),
        "focus" => st
            .current_focus
            .as_ref()
            .map(|target| !target.is_enemy || target.reaction >= 4)
            .unwrap_or(true),
        other => visible_party_member(&st, other).is_some(),
    })
}

pub fn is_attackable_unit(state: &mut LuaState, unit: &str) -> LuaResult<bool> {
    let st = borrow_state(state)?;
    Ok(match unit {
        "target" => st
            .current_target
            .as_ref()
            .map(|target| target.is_enemy || target.reaction < 4)
            .unwrap_or(false),
        "focus" => st
            .current_focus
            .as_ref()
            .map(|target| target.is_enemy || target.reaction < 4)
            .unwrap_or(false),
        other => listed_enemy(&st, other).is_some(),
    })
}
