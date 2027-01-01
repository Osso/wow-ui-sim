//! Misc unit globals that do not fit the core group-query bucket.

use crate::lua_api::globals::unit_api::canonical_unit;
use crate::lua_api::methods::{
    borrow_state, create_string, create_string_static, create_table, val_to_string,
};
use crate::lua_api::state_types::DEFAULT_REALM_NAME;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const UNKNOWN_CREATURE_GUID: &str = "Creature-0000-00000000";

pub(crate) fn unit_identity_is_secret(state: &mut LuaState, unit: &str) -> LuaResult<bool> {
    Ok(unit_identity_is_secret_in_state(
        &*borrow_state(state)?,
        unit,
    ))
}

pub(crate) fn identity_output(state: &mut LuaState, text: &str, secret: bool) -> Val {
    if secret {
        return rilua::table_security::wrap_host_secret_string(state, text);
    }
    create_string(state, text)
}

/// Unit identity lookups accept case-insensitive unit tokens (inferred native behavior).
pub(crate) fn read_unit_name_token(state: &LuaState) -> LuaResult<String> {
    // A number is accepted as text, as `lua_tolstring` converts it; no unit has such a name.
    let token = match stack_val(state, 1) {
        number @ Val::Num(_) => val_to_string(state, number).unwrap_or_default(),
        _ => Option::<String>::from_stack(state, 1)?.unwrap_or_default(),
    };
    let token = normalize_unit_token(&token);
    let sim = borrow_state(state)?;
    Ok(super::unit_api::resolve_mouseover(&sim, &token).to_owned())
}

pub(crate) fn normalize_unit_token(unit: &str) -> std::borrow::Cow<'_, str> {
    if unit.bytes().any(|byte| byte.is_ascii_uppercase()) {
        unit.to_ascii_lowercase().into()
    } else {
        unit.into()
    }
}

/// The unit argument of an identity query, or `None` if there is no such unit now.
pub(crate) fn read_existing_unit(state: &LuaState) -> LuaResult<Option<String>> {
    let unit = read_unit_name_token(state)?;
    let sim = borrow_state(state)?;
    Ok(super::group_queries::unit_exists_in_state(&sim, &unit).then_some(unit))
}

fn unit_pvp_name(state: &mut LuaState) -> LuaResult<u32> {
    let unit = read_unit_name_token(state)?;
    let Some(mut name) = super::group_queries::unit_name_for(state, &unit)? else {
        let empty = create_string_static(state, "");
        state.push(empty);
        return Ok(1);
    };
    if canonical_unit(&*borrow_state(state)?, &unit) == "player" {
        let sim = borrow_state(state)?;
        if let Some(format) = sim.title_display_formats.get(&sim.current_title) {
            // INFERRED R88h261: ordinary display without separate PvP rank.
            name = format.replace("%s", &name);
        }
    }
    let secret = unit_identity_is_secret(state, &unit)?;
    let name = identity_output(state, &name, secret);
    state.push(name);
    Ok(1)
}

fn unit_full_name(state: &mut LuaState) -> LuaResult<u32> {
    let unit = read_unit_name_token(state)?;
    let forever = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever;
    let Some(name) = super::group_queries::unit_name_for(state, &unit)? else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(2);
    };
    let is_player = canonical_unit(&*borrow_state(state)?, &unit) == "player";
    let second = if is_player {
        let sim = borrow_state(state)?;
        if forever {
            sim.player
                .surname
                .clone()
                .or_else(|| sim.player.realm_name.clone())
        } else {
            sim.player.realm_name.clone()
        }
    } else {
        None
    };
    let secret = unit_identity_is_secret(state, &unit)?;
    let name = identity_output(state, &name, secret);
    state.push(name);
    let second = match second.as_deref() {
        Some(value) => identity_output(state, value, secret),
        None if forever && is_player => identity_output(state, "", secret),
        None if forever => unresolved_forever_non_player_full_name_second(),
        None => identity_output(state, DEFAULT_REALM_NAME, secret),
    };
    state.push(second);
    Ok(2)
}

// WM91 leaves the same-realm party payload UNKNOWN. Preserve the existing
// absence until native evidence establishes which resolver branch supplies it.
fn unresolved_forever_non_player_full_name_second() -> Val {
    Val::Nil
}

fn unit_class_base(state: &mut LuaState) -> LuaResult<u32> {
    let Some(unit) = read_existing_unit(state)? else {
        return Ok(0);
    };
    let class_index = super::group_queries::unit_class_index(&*borrow_state(state)?, &unit);
    let (_, class_file, _) = crate::lua_api::game_data::class_info_by_index(class_index);
    let class_file = create_string_static(state, class_file);
    state.push(class_file);
    super::real::unit_secret_predicates::finish_identity_restricted(state, &[&unit], 1)
}

/// `UnitOwnerGUID(unit)`: the GUID of the player whose pet the unit is.
/// INFERRED: nil for a unit without an owner.
fn unit_owner_guid(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let guid = pet_owner(&unit).and_then(|owner| {
        let sim = borrow_state(state).ok()?;
        existing_guid_for_unit(&sim, &unit)?;
        existing_guid_for_unit(&sim, &owner)
    });
    let owner_guid = guid.map_or(Val::Nil, |guid| create_string(state, &guid));
    state.push(owner_guid);
    super::real::unit_secret_predicates::finish_identity_restricted(state, &[&unit], 1)
}

fn pet_owner(unit: &str) -> Option<String> {
    if unit == "pet" {
        return Some("player".to_owned());
    }
    let (group, index) = unit.split_once("pet")?;
    (matches!(group, "party" | "raid") && index.parse::<u8>().is_ok())
        .then(|| format!("{group}{index}"))
}

fn unit_guid(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "retail-12-0-7")]
    let unit = crate::lua_api::unsupported_unit_inputs::authenticate_unit_arguments(state)?;
    #[cfg(not(feature = "retail-12-0-7"))]
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    #[cfg(feature = "retail-12-0-7")]
    if crate::lua_api::unsupported_unit_inputs::is_unsupported(state, &unit)? {
        state.push(Val::Nil);
        return Ok(1);
    }
    let guid = {
        let Ok(sim) = borrow_state(state) else {
            return Ok(0);
        };
        existing_guid_for_unit(&sim, &unit)
    };
    let secret = unit_identity_is_secret(state, &unit)?;
    let result = guid
        .map(|guid| identity_output(state, &guid, secret))
        .unwrap_or(Val::Nil);
    state.push(result);
    Ok(1)
}

fn unit_creature_id(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    if unit_identity_is_secret(state, &unit)? {
        state.push(Val::Nil);
        return Ok(1);
    }
    let creature_id = {
        let Ok(sim) = borrow_state(state) else {
            return Ok(0);
        };
        crate::c_api::c_creature_info::creature_id_from_guid(&guid_for_unit(&sim, &unit))
    };
    match creature_id {
        Some(id) => state.push(Val::Num(id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

#[cfg(modern_retail_api)]
fn unit_battle_pet_species_id(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let species = battle_pet_species_for_unit(state, &unit)?;
    match species {
        Some(species_id) => state.push(Val::Num(f64::from(species_id))),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

#[cfg(modern_retail_api)]
fn battle_pet_species_for_unit(state: &LuaState, unit: &str) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    if unit == "pet" {
        return Ok(summoned_battle_pet_species(&sim));
    }
    let guid = existing_guid_for_unit(&sim, unit).unwrap_or_default();
    if guid.is_empty() {
        return Ok(None);
    }
    if sim.pet.summoned_battle_pet_guid.as_deref() == Some(guid.as_str()) {
        return Ok(summoned_battle_pet_species(&sim));
    }
    let creature_id = crate::c_api::c_creature_info::creature_id_from_guid(&guid);
    Ok(creature_id.and_then(species_for_creature))
}

#[cfg(modern_retail_api)]
fn summoned_battle_pet_species(sim: &crate::lua_api::state::SimState) -> Option<u32> {
    let guid = sim.pet.summoned_battle_pet_guid.as_deref()?;
    sim.world
        .pets
        .iter()
        .find(|pet| pet.pet_id == guid)
        .map(|pet| pet.species_id)
}

/// The species of a creature, from the `BattlePetSpecies` rows of the pets that we supply.
#[cfg(feature = "client-wowforever")]
fn species_for_creature(creature_id: i32) -> Option<u32> {
    const ROWS: &str =
        include_str!("../../../data/db2/wowforever-1.60.1.70707/CompanionSpeciesNames.tsv");
    ROWS.lines().skip(2).find_map(|row| {
        let mut fields = row.splitn(3, '\t');
        species_with_creature(fields.next()?, fields.next()?, creature_id)
    })
}

#[cfg(all(modern_retail_api, not(feature = "client-wowforever")))]
fn species_for_creature(creature_id: i32) -> Option<u32> {
    const ROWS: &str =
        include_str!("../../../data/db2/retail-12.1.5.70783/BattlePetSpecies-pet-icon-subset.csv");
    // The two text columns before `ID` hold commas, so count from the end of the row.
    const COLUMNS_AFTER_CREATURE: usize = 8;
    ROWS.lines().skip(1).find_map(|row| {
        let mut fields = row.rsplitn(COLUMNS_AFTER_CREATURE + 3, ',');
        let creature = fields.nth(COLUMNS_AFTER_CREATURE)?;
        species_with_creature(fields.next()?, creature, creature_id)
    })
}

#[cfg(modern_retail_api)]
fn species_with_creature(species: &str, creature: &str, wanted: i32) -> Option<u32> {
    (creature.parse() == Ok(wanted)).then(|| species.parse().ok())?
}

#[cfg(unit_secrecy_api)]
pub(crate) fn unit_identity_is_secret_in_state(
    sim: &crate::lua_api::state::SimState,
    unit: &str,
) -> bool {
    super::real::instanced_identity::identity_is_secret(sim, unit)
}

#[cfg(not(unit_secrecy_api))]
pub(crate) fn unit_identity_is_secret_in_state(
    _sim: &crate::lua_api::state::SimState,
    _unit: &str,
) -> bool {
    false
}

/// The player, a unit under the player's control, or one that the player owns.
pub(crate) fn unit_belongs_to_player(sim: &crate::lua_api::state::SimState, unit: &str) -> bool {
    let Some(guid) = existing_guid_for_unit(sim, unit) else {
        return false;
    };
    let token = super::unit_api::canonical_unit(sim, unit);
    matches!(token, "player" | "self" | "pet" | "vehicle")
        || sim.player_owned_or_controlled_unit_guids.contains(&guid)
}

pub(crate) fn existing_guid_for_unit(
    sim: &crate::lua_api::state::SimState,
    unit: &str,
) -> Option<String> {
    let unit = super::unit_api::resolve_mouseover(sim, unit);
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

pub(crate) fn guid_for_unit(sim: &crate::lua_api::state::SimState, unit: &str) -> String {
    let unit = super::unit_api::canonical_unit(sim, unit);
    if let Some(opponent) = sim.arena_opponents.get(unit) {
        return opponent.guid.clone();
    }
    match unit {
        "player" => sim.player.guid.clone(),
        "npc" => npc_guid(sim.current_npc.as_ref()),
        "questnpc" => npc_guid(sim.quest_npc.as_ref()),
        "target" => target_guid(sim),
        "focus" => focus_guid(sim),
        other => super::unit_api::active_group_member_index(sim, other)
            .or_else(|| super::unit_api::parse_party_index(other))
            .and_then(|index| sim.party_members.get(index))
            .map(|member| member.guid.clone())
            .unwrap_or_else(|| UNKNOWN_CREATURE_GUID.to_string()),
    }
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

pub(crate) fn party_index_for_guid(
    sim: &crate::lua_api::state::SimState,
    guid: &str,
) -> Option<usize> {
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

pub(crate) fn unit_token_for_guid(
    sim: &crate::lua_api::state::SimState,
    guid: &str,
) -> Option<String> {
    if guid == sim.player.guid {
        return Some("player".to_string());
    }
    target_or_focus_token_from_guid(sim, guid)
        .map(str::to_string)
        .or_else(|| party_token_from_guid(sim, guid))
}

fn unit_token_from_guid(state: &mut LuaState) -> LuaResult<u32> {
    let guid = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let token = {
        let Ok(sim) = borrow_state(state) else {
            state.push(Val::Nil);
            return Ok(1);
        };
        unit_token_for_guid(&sim, &guid)
    };
    match token {
        Some(token) => {
            let token = create_string(state, &token);
            state.push(token);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn unit_creature_family(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let family = {
        let sim = borrow_state(state)?;
        (super::unit_api::canonical_unit(&sim, &unit) == "pet")
            .then_some(sim.pet.creature_family_id)
            .flatten()
            .and_then(crate::c_api::creature_family::by_id)
    };
    let Some(family) = family else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let name = create_string(state, family.name);
    state.push(name);
    if cfg!(feature = "client-wrath") {
        return Ok(1);
    }
    state.push(Val::Num(f64::from(family.id)));
    super::real::unit_secret_predicates::finish_identity_restricted(state, &[&unit], 2)
}

fn unit_player_controlled(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let controlled = super::unit_probes::is_player_or_their_pet(&*borrow_state(state)?, &unit);
    state.push(Val::Bool(controlled));
    Ok(1)
}

fn unit_is_afk(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let local = unit.is_some_and(|unit| is_local_player_unit(&sim, &unit));
    let afk = local && sim.player.afk_message.is_some();
    drop(sim);
    state.push(Val::Bool(afk));
    Ok(1)
}

fn unit_is_dnd(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let local = unit.is_some_and(|unit| is_local_player_unit(&sim, &unit));
    let dnd = local && sim.player.dnd_message.is_some();
    drop(sim);
    state.push(Val::Bool(dnd));
    Ok(1)
}

pub(crate) fn is_local_player_unit(sim: &crate::lua_api::state::SimState, unit: &str) -> bool {
    let unit = unit.to_ascii_lowercase();
    existing_guid_for_unit(sim, &unit).as_deref() == Some(sim.player.guid.as_str())
}

fn comparison_unit_token(state: &LuaState, index: i32) -> LuaResult<Option<String>> {
    #[cfg(modern_retail_api)]
    {
        let input = crate::lua_bridge::stack_val(state, index);
        if rilua::table_security::is_secret_value(state, input) {
            // VM-owned wrappers only; unwrap_secret enforces an untainted caller.
            let payload = rilua::table_security::unwrap_secret(state, input)?;
            let Val::Str(reference) = payload else {
                return Err(rilua::runtime_error(
                    "UnitIsUnit requires a secret string token",
                ));
            };
            let bytes = state.gc.string_arena.get(reference).ok_or_else(|| {
                rilua::runtime_error(format!("string at argument {index} has been collected"))
            })?;
            let token = std::str::from_utf8(bytes.data()).map_err(|_| {
                rilua::runtime_error(format!("string at argument {index} is not valid UTF-8"))
            })?;
            return Ok(Some(token.to_owned()));
        }
    }
    Option::<String>::from_stack(state, index)
}

fn unit_is_unit(state: &mut LuaState) -> LuaResult<u32> {
    let lhs = comparison_unit_token(state, 1)?;
    let rhs = comparison_unit_token(state, 2)?;
    #[cfg(modern_retail_api)]
    if !crate::c_api::unit_comparison::permitted(lhs.as_deref(), rhs.as_deref()) {
        return Ok(0);
    }
    let lhs = lhs.unwrap_or_default();
    let rhs = rhs.unwrap_or_default();
    let same_unit = {
        let sim = borrow_state(state)?;
        match (
            existing_guid_for_unit(&sim, &lhs),
            existing_guid_for_unit(&sim, &rhs),
        ) {
            (Some(lhs), Some(rhs)) => lhs == rhs,
            _ => false,
        }
    };
    state.push(Val::Bool(same_unit));
    Ok(1)
}

/// INFERRED: the highlight is on the unit under the pointer.
#[cfg(ptr_forever_api)]
fn unit_has_mouseover_highlight(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let highlighted = {
        let sim = borrow_state(state)?;
        let guid = existing_guid_for_unit(&sim, &unit);
        guid.is_some() && guid == existing_guid_for_unit(&sim, "mouseover")
    };
    state.push(Val::Bool(highlighted));
    Ok(1)
}

fn unit_affecting_combat(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let in_combat = {
        let sim = borrow_state(state)?;
        matches!(canonical_unit(&sim, &unit), "player" | "pet" | "vehicle") && sim.player.in_combat
    };
    state.push(Val::Bool(in_combat));
    Ok(1)
}

#[cfg(feature = "player-combat-query")]
fn player_is_in_combat(state: &mut LuaState) -> LuaResult<u32> {
    let in_combat = borrow_state(state)?.player.in_combat;
    state.push(Val::Bool(in_combat));
    Ok(1)
}

fn unit_is_feign_death(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let feigning = {
        let sim = borrow_state(state)?;
        let mut timers = sim.world.mirror_timers.iter();
        canonical_unit(&sim, &unit) == "player"
            && timers.any(|timer| timer.name.eq_ignore_ascii_case("FEIGNDEATH"))
    };
    state.push(Val::Bool(feigning));
    Ok(1)
}

fn get_corruption(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn get_corruption_resistance(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn get_negative_corruption_effect_info(state: &mut LuaState) -> LuaResult<u32> {
    let effects = create_table(state);
    state.push(effects);
    Ok(1)
}

fn get_num_arena_opponents(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.arena_opponents.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

fn get_num_arena_opponent_specs(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?
        .arena_opponents
        .values()
        .filter(|opponent| opponent.spec_id != 0)
        .count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// Nothing, or the specialization and gender (answer 667: VERIFIED in the Retail 70961 documentation).
fn get_arena_opponent_spec(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let known = borrow_state(state)?
        .arena_opponents
        .get(&format!("arena{index}"))
        .filter(|opponent| opponent.spec_id != 0)
        .map(|opponent| (opponent.spec_id, opponent.gender));
    let Some((spec_id, gender)) = known else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(spec_id)));
    state.push(Val::Num(f64::from(gender)));
    Ok(crate::lua_api::globals::real::unit_secret_predicates::finish_secret_returns(state, 2))
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetNumArenaOpponents", get_num_arena_opponents)?;
    LuaApiMut::register_function(
        lua,
        "GetNumArenaOpponentSpecs",
        get_num_arena_opponent_specs,
    )?;
    LuaApiMut::register_function(lua, "GetArenaOpponentSpec", get_arena_opponent_spec)?;
    LuaApiMut::register_function(lua, "UnitPVPName", unit_pvp_name)?;
    LuaApiMut::register_function(lua, "UnitFullName", unit_full_name)?;
    LuaApiMut::register_function(lua, "UnitClassBase", unit_class_base)?;
    LuaApiMut::register_function(lua, "UnitGUID", unit_guid)?;
    if crate::client_profile::ACTIVE.ships_api_documentation() {
        LuaApiMut::register_function(lua, "UnitOwnerGUID", unit_owner_guid)?;
    }
    LuaApiMut::register_function(lua, "UnitCreatureID", unit_creature_id)?;
    #[cfg(modern_retail_api)]
    LuaApiMut::register_function(lua, "UnitBattlePetSpeciesID", unit_battle_pet_species_id)?;
    LuaApiMut::register_function(lua, "UnitTokenFromGUID", unit_token_from_guid)?;
    LuaApiMut::register_function(lua, "UnitCreatureFamily", unit_creature_family)?;
    LuaApiMut::register_function(lua, "UnitPlayerControlled", unit_player_controlled)?;
    LuaApiMut::register_function(lua, "UnitIsAFK", unit_is_afk)?;
    LuaApiMut::register_function(lua, "UnitIsDND", unit_is_dnd)?;
    LuaApiMut::register_function(lua, "UnitIsUnit", unit_is_unit)?;
    #[cfg(ptr_forever_api)]
    LuaApiMut::register_function(
        lua,
        "UnitHasMouseoverHighlight",
        unit_has_mouseover_highlight,
    )?;
    super::real::unit_threat::register_api(lua)?;
    LuaApiMut::register_function(lua, "UnitAffectingCombat", unit_affecting_combat)?;
    #[cfg(feature = "player-combat-query")]
    LuaApiMut::register_function(lua, "PlayerIsInCombat", player_is_in_combat)?;
    LuaApiMut::register_function(lua, "UnitIsFeignDeath", unit_is_feign_death)?;
    LuaApiMut::register_function(lua, "GetCorruption", get_corruption)?;
    LuaApiMut::register_function(lua, "GetCorruptionResistance", get_corruption_resistance)?;
    LuaApiMut::register_function(
        lua,
        "GetNegativeCorruptionEffectInfo",
        get_negative_corruption_effect_info,
    )?;
    Ok(())
}
