use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::val_to_string;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

const UNKNOWN_CREATURE_GUID: &str = "Creature-0000-00000000";

pub fn unit_identity_is_secret(state: &mut LuaState, unit: &str) -> LuaResult<bool> {
    Ok(unit_identity_is_secret_in_state(
        &*borrow_state(state)?,
        unit,
    ))
}

pub fn identity_output(state: &mut LuaState, text: &str, secret: bool) -> Val {
    if secret {
        return rilua::table_security::wrap_host_secret_string(state, text);
    }
    create_string(state, text)
}

/// Unit identity lookups accept case-insensitive unit tokens (inferred native behavior).
pub fn read_unit_name_token(state: &LuaState) -> LuaResult<String> {
    // A number is accepted as text, as `lua_tolstring` converts it; no unit has such a name.
    let token = match stack_val(state, 1) {
        number @ Val::Num(_) => val_to_string(state, number).unwrap_or_default(),
        _ => Option::<String>::from_stack(state, 1)?.unwrap_or_default(),
    };
    let token = normalize_unit_token(&token);
    let sim = borrow_state(state)?;
    Ok(super::unit_api::resolve_pointer(&sim, &token).to_owned())
}

pub fn normalize_unit_token(unit: &str) -> std::borrow::Cow<'_, str> {
    if unit.bytes().any(|byte| byte.is_ascii_uppercase()) {
        unit.to_ascii_lowercase().into()
    } else {
        unit.into()
    }
}

/// The unit argument of an identity query, or `None` if there is no such unit now.
pub fn read_existing_unit(state: &LuaState) -> LuaResult<Option<String>> {
    let unit = read_unit_name_token(state)?;
    let sim = borrow_state(state)?;
    Ok(super::group_queries::unit_exists_in_state(&sim, &unit).then_some(unit))
}

#[cfg(unit_secrecy_api)]
pub fn unit_identity_is_secret_in_state(sim: &crate::lua_api::state::SimState, unit: &str) -> bool {
    super::real::instanced_identity::identity_is_secret(sim, unit)
}

#[cfg(not(unit_secrecy_api))]
pub fn unit_identity_is_secret_in_state(
    _sim: &crate::lua_api::state::SimState,
    _unit: &str,
) -> bool {
    false
}

pub fn existing_guid_for_unit(sim: &crate::lua_api::state::SimState, unit: &str) -> Option<String> {
    let unit = super::unit_api::resolve_pointer(sim, unit);
    let resolved = if super::group_queries::unit_exists_in_state(sim, unit) {
        let guid = if let Some(base) = unit.strip_suffix("target") {
            sim.unit_target_guids
                .get(base)
                .cloned()
                .unwrap_or_else(|| guid_for_unit(sim, unit))
        } else {
            guid_for_unit(sim, unit)
        };
        (guid != UNKNOWN_CREATURE_GUID && !guid.is_empty()).then_some(guid)
    } else {
        None
    };

    resolved.or_else(|| {
        sim.unit_guid_overrides
            .get(unit)
            .filter(|guid| !guid.is_empty())
            .cloned()
    })
}

pub fn guid_for_unit(sim: &crate::lua_api::state::SimState, unit: &str) -> String {
    let unit = super::unit_api::canonical_unit(sim, unit);
    if let Some(opponent) = sim.arena_opponents.get(unit) {
        return opponent.guid.clone();
    }
    match unit {
        "player" => sim.player.guid.clone(),
        "pet" if sim.pet.is_present() => pet_guid(&sim.pet),
        "npc" => npc_guid(sim.current_npc.as_ref()),
        "questnpc" => npc_guid(sim.quest_npc.as_ref()),
        "target" => target_guid(sim),
        "focus" => focus_guid(sim),
        other => super::unit_api::active_group_member_index(sim, other)
            .or_else(|| super::unit_api::parse_party_index(other))
            .and_then(|index| sim.party_members.get(index))
            .map(|member| member.guid.clone())
            .or_else(|| super::targeting_verbs::listed_enemy_guid(sim, other))
            .unwrap_or_else(|| UNKNOWN_CREATURE_GUID.to_string()),
    }
}

/// The state has no spawn of the pet: pets with different names have different GUIDs, and the
/// creature ID is 0 (not known).
fn pet_guid(pet: &crate::lua_api::state::PetState) -> String {
    use std::hash::{DefaultHasher, Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    pet.name.hash(&mut hasher);
    format!("Pet-0-0-0-0-0-{:010X}", hasher.finish() >> 24)
}

fn npc_guid(npc: Option<&crate::lua_api::state::CurrentNpc>) -> String {
    npc.and_then(|npc| npc.guid.clone())
        .unwrap_or_else(|| UNKNOWN_CREATURE_GUID.to_string())
}

fn target_guid(sim: &crate::lua_api::state::SimState) -> String {
    sim.current_target
        .as_ref()
        .map(|target| target.guid.clone())
        .unwrap_or_else(|| UNKNOWN_CREATURE_GUID.to_string())
}

fn focus_guid(sim: &crate::lua_api::state::SimState) -> String {
    sim.current_focus
        .as_ref()
        .map(|target| target.guid.clone())
        .unwrap_or_else(|| UNKNOWN_CREATURE_GUID.to_string())
}

pub fn party_index_for_guid(sim: &crate::lua_api::state::SimState, guid: &str) -> Option<usize> {
    sim.party_members
        .iter()
        .position(|member| member.guid == guid)
}

fn target_or_focus_token_from_guid(
    sim: &crate::lua_api::state::SimState,
    guid: &str,
) -> Option<&'static str> {
    if sim
        .current_target
        .as_ref()
        .is_some_and(|target| target.guid == guid)
    {
        return Some("target");
    }
    if sim
        .current_focus
        .as_ref()
        .is_some_and(|target| target.guid == guid)
    {
        return Some("focus");
    }
    None
}

fn party_token_from_guid(sim: &crate::lua_api::state::SimState, guid: &str) -> Option<String> {
    if !sim.party_group_active {
        return None;
    }
    #[cfg(unit_secrecy_api)]
    if sim.identity_secret_guids.contains(guid) {
        return None;
    }
    party_index_for_guid(sim, guid).map(|index| format!("party{}", index + 1))
}

pub fn unit_token_for_guid(sim: &crate::lua_api::state::SimState, guid: &str) -> Option<String> {
    if guid == sim.player.guid {
        return Some("player".to_string());
    }
    let is_pet = existing_guid_for_unit(sim, "pet").as_deref() == Some(guid);
    target_or_focus_token_from_guid(sim, guid)
        .or(is_pet.then_some("pet"))
        .map(str::to_string)
        .or_else(|| party_token_from_guid(sim, guid))
}
