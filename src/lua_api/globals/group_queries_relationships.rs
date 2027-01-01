use super::super::real::unit_secret_predicates::{
    finish_identity_restricted, finish_possession_restricted,
};
use super::super::unit_api::{
    active_group_member_index, canonical_unit, is_raid_group, raid_roster_index,
};
use super::{is_friendly_unit, unit_exists_in_state, visible_party_member};
use crate::lua_api::game_data::class_roles;
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, val_to_string};
use crate::lua_api::state::{SimState, SubgroupOwnerRoster};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `UnitInParty(unit)` — true when the unit is a member of the player's
/// party (including the player).
pub(super) fn unit_in_party(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let in_party = {
        let st = borrow_state(state)?;
        let active = st.party_group_active;
        match canonical_unit(&st, &unit) {
            "player" | "pet" | "vehicle" => active,
            other => visible_party_member(&st, other).is_some(),
        }
    };
    state.push(Val::Bool(in_party));
    Ok(1)
}

/// Retail UnitDocumentation.lua:1609–1623; Forever:1683–1697;
/// Mists:967; PTR:1683. Return a roster index, or nil outside the raid.
pub(super) fn unit_in_raid(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let index = raid_roster_index(&*borrow_state(state)?, &unit);
    state.push(index.map_or(Val::Nil, |index| Val::Num(index as f64)));
    finish_identity_restricted(state, &[&unit], 1)
}

/// VERIFIED R88bb Retail 70688 owner/slot behavior.
/// INFERRED (R88bb Retail 70688 semantics applied to Forever/Mists).
/// Applying these semantics to PTR/Era/Anniversary is also INFERRED from cache references.
pub(super) fn unit_in_subgroup(state: &mut LuaState) -> LuaResult<u32> {
    let unit = read_subgroup_unit(state)?;
    let owner_index = read_subgroup_index(state)?;
    let identity = {
        let sim = borrow_state(state)?;
        super::super::unit_misc::existing_guid_for_unit(&sim, &unit).unwrap_or_default()
    };
    let in_subgroup = {
        let sim = borrow_state(state)?;
        select_subgroup_owner(&sim, owner_index)
            .is_some_and(|roster| subgroup_contains(roster, &identity))
    };
    state.push(Val::Bool(in_subgroup));
    finish_identity_restricted(state, &[&unit], 1)
}

fn read_subgroup_unit(state: &LuaState) -> LuaResult<String> {
    match stack_val(state, 1) {
        Val::Nil => Ok(String::new()),
        Val::Str(_) => val_to_string(state, stack_val(state, 1)).ok_or_else(subgroup_usage_error),
        Val::Num(number) => Ok(number.to_string()),
        _ => Err(subgroup_usage_error()),
    }
}

fn read_subgroup_index(state: &LuaState) -> LuaResult<Option<i64>> {
    match stack_val(state, 2) {
        Val::Nil => Ok(None),
        Val::Num(number) if number.is_finite() && (0.0..=u32::MAX as f64).contains(&number) => {
            Ok(Some((number - 1.0).trunc() as i64))
        }
        _ => Err(subgroup_usage_error()),
    }
}

fn subgroup_usage_error() -> rilua::LuaError {
    rilua::runtime_error("Usage: UnitInSubgroup(unit [, partyIndex])")
}

fn select_subgroup_owner(sim: &SimState, index: Option<i64>) -> Option<&SubgroupOwnerRoster> {
    match index {
        None => sim
            .instance_subgroup_roster
            .as_ref()
            .or(sim.home_subgroup_roster.as_ref()),
        Some(0) => sim.home_subgroup_roster.as_ref(),
        Some(1) => sim.instance_subgroup_roster.as_ref(),
        _ => None,
    }
}

fn subgroup_contains(roster: &SubgroupOwnerRoster, identity: &str) -> bool {
    roster
        .members
        .iter()
        .filter(|member| member.subgroup == roster.player_subgroup)
        .take(4)
        .any(|member| member.identity.as_deref() == Some(identity))
}

pub(super) fn unit_player_or_pet_in_party(state: &mut LuaState) -> LuaResult<u32> {
    unit_in_party(state)
}

pub(super) fn unit_player_or_pet_in_raid(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let in_raid = raid_roster_index(&*borrow_state(state)?, &unit).is_some();
    state.push(Val::Bool(in_raid));
    finish_identity_restricted(state, &[&unit], 1)
}

pub(super) fn unit_targets_vehicle_in_raid_ui(state: &mut LuaState) -> LuaResult<u32> {
    let _ = Option::<String>::from_stack(state, 1)?;
    state.push(Val::Bool(false));
    Ok(1)
}

/// `UnitIsPossessed(unit)` / `UnitIsCharmed(unit)` — possession and charm are
/// not modeled in current SimState; only their secrecy is.
pub(super) fn unit_is_possessed(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    state.push(Val::Bool(false));
    finish_possession_restricted(state, &unit, 1)
}

/// `UnitIsOwnerOrControllerOfUnit(controllingUnit, controlledUnit)` — pet and
/// vehicle ownership is not modeled. INFERRED: secret when either unit's
/// identity is secret.
pub(super) fn unit_is_owner_or_controller_of_unit(state: &mut LuaState) -> LuaResult<u32> {
    let controlling = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let controlled = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    state.push(Val::Bool(false));
    finish_identity_restricted(state, &[&controlling, &controlled], 1)
}

/// `UnitIsPVP(unit)` reads the PvP flag of the player and, on Retail, the supplied roster.
pub(super) fn unit_is_pvp(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let is_pvp = {
        let sim = borrow_state(state)?;
        canonical_unit(&sim, &unit) == "player" && sim.player.pvp_actual
    };
    #[cfg(feature = "retail-12-1-5")]
    let is_pvp = is_pvp
        || visible_party_member(&*borrow_state(state)?, &unit)
            .is_some_and(|member| member.pvp.unwrap_or(false));
    state.push(Val::Bool(is_pvp));
    finish_identity_restricted(state, &[&unit], 1)
}

/// `LE_REALM_RELATION_SAME` of `missing_constants.lua`.
const REALM_RELATION_SAME: f64 = 1.0;

/// `UnitRealmRelationship(unit)` — a number for a player only. All simulated players are on the
/// realm of the player.
///
/// VERIFIED (clean-room 412): nil for a GUID that is no player GUID. INFERRED: nil without a unit
/// and for an NPC, and the same rule on Wrath, Era and Anniversary.
pub(super) fn unit_realm_relationship(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let guid = super::super::unit_misc::existing_guid_for_unit(&*borrow_state(state)?, &unit);
    let is_player = guid.is_some_and(|guid| guid.starts_with("Player-"));
    state.push(if is_player {
        Val::Num(REALM_RELATION_SAME)
    } else {
        Val::Nil
    });
    Ok(1)
}

pub(super) use super::super::real::party_ai::unit_in_party_is_ai;

/// `UnitIsPVPFreeForAll(unit)`. INFERRED: the zone type "arena" (`A_Admin.SetZonePVP`) makes the player
/// and the group members free for all.
pub(super) fn unit_is_pvp_free_for_all(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let is_free_for_all = {
        let sim = borrow_state(state)?;
        let is_of_the_group =
            canonical_unit(&sim, &unit) == "player" || visible_party_member(&sim, &unit).is_some();
        sim.world.is_free_for_all() && is_of_the_group
    };
    state.push(Val::Bool(is_free_for_all));
    finish_identity_restricted(state, &[&unit], 1)
}

/// `UnitPhaseReason(unit)` — no phase/Chromie-time reason is modeled.
pub(super) fn unit_phase_reason(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    state.push(Val::Nil);
    finish_identity_restricted(state, &[&unit], 1)
}

/// `UnitInPhase(unit)`, the older form of `UnitPhaseReason`: true for each unit that exists.
#[cfg(classic_client_api)]
pub(super) fn unit_in_phase(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let exists =
        super::super::unit_misc::existing_guid_for_unit(&*borrow_state(state)?, &unit).is_some();
    state.push(Val::Bool(exists));
    Ok(1)
}

// INFERRED: Forever UnitDocumentation.lua:1589. Group membership is keyed by identity.
#[cfg(feature = "client-wowforever")]
pub(super) fn unit_in_any_group(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let category = super::party_category_arg(state, 2)?;
    let grouped = {
        let sim = borrow_state(state)?;
        super::super::unit_misc::existing_guid_for_unit(&sim, &unit)
            .is_some_and(|guid| unit_grouped(&sim, &guid, category))
    };
    state.push(Val::Bool(grouped));
    Ok(1)
}

#[cfg(feature = "client-wowforever")]
fn unit_grouped(sim: &SimState, guid: &str, category: Option<i32>) -> bool {
    let home_selected = category.is_none_or(|value| value == super::LE_PARTY_CATEGORY_HOME);
    if home_selected && local_group_contains(sim, guid) {
        return true;
    }
    sim.party_category_guids.iter().any(|(index, members)| {
        category.is_none_or(|value| value == *index) && members.contains(guid)
    })
}

// R88h232 VERIFIED (70688 preparation): explicit category is exclusive;
// without a category, instance precedes home. Identity can exist without a unit.
#[cfg(feature = "retail-12-1-5")]
pub(super) fn retail_unit_in_any_group(state: &mut LuaState) -> LuaResult<u32> {
    use super::{LE_PARTY_CATEGORY_HOME as HOME, LE_PARTY_CATEGORY_INSTANCE as INSTANCE};
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let category = Option::<i32>::from_stack(state, 2)?;
    let sim = borrow_state(state)?;
    let guid = super::super::unit_misc::existing_guid_for_unit(&sim, &unit);
    let resolved = super::super::targeting_verbs::resolve_unit_snapshot(&sim, &unit);
    let grouped =
        |category| retail_unit_grouped(&sim, guid.as_deref(), resolved.as_ref(), category);
    let result = match category {
        Some(HOME) => grouped(HOME),
        Some(INSTANCE) => grouped(INSTANCE),
        None => grouped(INSTANCE) || grouped(HOME),
        Some(_) => false,
    };
    drop(sim);
    state.push(Val::Bool(result));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn retail_unit_grouped(
    sim: &SimState,
    guid: Option<&str>,
    resolved: Option<&sim_input::TargetInfo>,
    category: i32,
) -> bool {
    let member = guid.is_some_and(|guid| {
        let in_home_roster =
            category == super::LE_PARTY_CATEGORY_HOME && local_group_contains(sim, guid);
        in_home_roster
            || sim
                .party_category_guids
                .get(&category)
                .is_some_and(|group| group.contains(guid))
    });
    member
        || resolved.is_some_and(|unit| {
            sim.party_category_unit_flags
                .get(&category)
                .is_some_and(|units| units.contains(&unit.guid))
        })
}

fn local_group_contains(sim: &SimState, guid: &str) -> bool {
    if !sim.party_group_active {
        return false;
    }
    use super::super::unit_misc::guid_for_unit;
    guid == guid_for_unit(sim, "player")
        || (1..=sim.party_members.len())
            .any(|index| guid == guid_for_unit(sim, &format!("party{index}")))
}

/// `UnitInOtherParty(unit)`: the unit cannot see the party chat of the player because it is in an
/// instance group (VERIFIED, clean-room 670, Retail and Forever). INFERRED: a unit that shares the
/// instance group of the player can.
pub(super) fn unit_in_other_party(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let elsewhere = {
        let sim = borrow_state(state)?;
        super::super::unit_misc::existing_guid_for_unit(&sim, &unit)
            .is_some_and(|guid| in_other_party(&sim, &guid))
    };
    state.push(Val::Bool(elsewhere));
    Ok(1)
}

fn in_other_party(sim: &SimState, guid: &str) -> bool {
    local_group_contains(sim, guid)
        && sim
            .party_category_guids
            .get(&super::LE_PARTY_CATEGORY_INSTANCE)
            .is_some_and(|members| {
                members.contains(guid) && !members.contains(sim.player.guid.as_str())
            })
}

/// The group tokens of the members who are in another party.
fn units_in_other_party(sim: &SimState) -> Vec<String> {
    let members = sim.party_members.iter().enumerate();
    members
        .filter(|(_, member)| in_other_party(sim, &member.guid))
        .flat_map(|(index, _)| {
            let party = (index < 4).then(|| format!("party{}", index + 1));
            let raid = is_raid_group(sim).then(|| format!("raid{}", index + 2));
            party.into_iter().chain(raid)
        })
        .collect()
}

/// `A_Admin.SetUnitInOtherParty(unit, inOtherParty)`: the unit joins or leaves an instance group.
pub(crate) fn set_unit_in_other_party(state: &mut LuaState) -> LuaResult<u32> {
    let (unit, elsewhere) = <(String, bool)>::from_stack(state, 1)?;
    let guid = super::super::unit_misc::existing_guid_for_unit(&*borrow_state(state)?, &unit)
        .ok_or_else(|| rilua::runtime_error(format!("unit {unit} does not exist")))?;
    change_group_membership(state, guid, super::LE_PARTY_CATEGORY_INSTANCE, elsewhere)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn set_group_membership(state: &mut LuaState) -> LuaResult<u32> {
    let guid = String::from_stack(state, 1)?;
    let category = super::party_category_arg(state, 2)?
        .ok_or_else(|| rilua::runtime_error("expected home or instance category"))?;
    let grouped = bool::from_stack(state, 3)?;
    change_group_membership(state, guid, category, grouped)
}

/// INFERRED: `UNIT_OTHER_PARTY_CHANGED` comes for each unit whose `UnitInOtherParty` changes.
fn change_group_membership(
    state: &mut LuaState,
    guid: String,
    category: i32,
    grouped: bool,
) -> LuaResult<u32> {
    let (before, after) = {
        let mut sim = borrow_state_mut(state)?;
        let before = units_in_other_party(&sim);
        let members = sim.party_category_guids.entry(category).or_default();
        if grouped {
            members.insert(guid);
        } else {
            members.remove(&guid);
        }
        (before, units_in_other_party(&sim))
    };
    let left = before.iter().filter(|unit| !after.contains(unit));
    let joined = after.iter().filter(|unit| !before.contains(unit));
    for unit in left.chain(joined) {
        let unit = create_string(state, unit);
        dispatch_event_now(state, "UNIT_OTHER_PARTY_CHANGED", &[unit])?;
    }
    Ok(0)
}

/// `UnitInRange(unit)` — true for `player`, `pet`, current `target` /
/// `focus`, and visible party tokens. Everything else defaults to false.
pub(super) fn unit_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let in_range = unit_is_in_range(state, &unit)?;
    state.push(Val::Bool(in_range));
    state.push(Val::Bool(!unit.is_empty()));
    Ok(crate::lua_api::globals::real::unit_secret_predicates::finish_secret_returns(state, 2))
}

/// `CheckInteractDistance(unit, index)` — sim reuses the coarse in-range
/// model used by `UnitInRange`; distance buckets are not modeled separately.
pub(super) fn check_interact_distance(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let dist_index = i32::from_stack(state, 2)?;
    if range_refused(state, "CheckInteractDistance", &unit)? {
        return Ok(0);
    }
    let valid_index = matches!(dist_index, 1..=4);
    let in_range = valid_index && unit_is_in_range(state, &unit)?;
    state.push(Val::Bool(in_range));
    Ok(1)
}

/// The combat lockdown closes a range check only for a unit that exists and has the relation
/// that the client asks for (VERIFIED, clean room 554). INFERRED: the relation is "friendly".
pub(crate) fn range_refused(state: &mut LuaState, function: &str, unit: &str) -> LuaResult<bool> {
    let exists = unit_exists_in_state(&*borrow_state(state)?, unit);
    Ok(exists && is_friendly_unit(state, unit)? && refused_inside(state, function)?)
}

fn unit_is_in_range(state: &LuaState, unit: &str) -> LuaResult<bool> {
    let st = borrow_state(state)?;
    let in_range = match canonical_unit(&st, unit) {
        "player" | "pet" | "vehicle" => true,
        "target" => st.current_target.is_some(),
        "focus" => st.current_focus.is_some(),
        other => visible_party_member(&st, other).is_some(),
    };
    Ok(in_range)
}

/// `UnitInBattleground(unit)` — true when the player is currently in an
/// arena / battleground instance. Sim routes this through the world
/// flags set by the battlefield verbs.
pub(super) fn unit_in_battleground(state: &mut LuaState) -> LuaResult<u32> {
    let _ = Option::<String>::from_stack(state, 1)?;
    let in_bg = {
        let st = borrow_state(state)?;
        st.world.battlefield_arena
            || matches!(st.world.instance_type.as_str(), "arena" | "pvp" | "bg")
    };
    state.push(Val::Bool(in_bg));
    Ok(1)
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

/// `UnitFactionGroup(unit)` returns `(english, localized)` faction tokens.
/// INFERRED (R88dl, native evidence pending): Retail party and raid units use
/// their supplied faction when present; otherwise they inherit the player's.
pub(super) fn unit_faction_group(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let faction = {
        let st = borrow_state(state)?;
        faction_group_for_unit(&st, &unit, st.player.faction())
    };
    match faction {
        Some(name) => {
            let value = create_string(state, &name);
            state.push(value);
            state.push(value);
        }
        None => {
            state.push(Val::Nil);
            state.push(Val::Nil);
        }
    }
    Ok(2)
}

fn faction_group_for_unit(
    st: &crate::lua_api::state::SimState,
    unit: &str,
    player_faction: &str,
) -> Option<String> {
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

/// `UnitCanCooperate(unit1, unit2)` — true when both units are friendly
/// (simple same-faction proxy for the sim).
pub(super) fn unit_can_cooperate(state: &mut LuaState) -> LuaResult<u32> {
    let unit1 = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let unit2 = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    let cooperate = is_friendly_unit(state, &unit1)? && is_friendly_unit(state, &unit2)?;
    state.push(Val::Bool(cooperate));
    Ok(1)
}

/// `UnitIsGroupLeader(unit)` — resolves unit to party index, then matches
/// against `SimState.party_leader_index`. Player is leader when the
/// index is `None`.
pub(super) fn unit_is_group_leader(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let leader = is_group_leader(&*borrow_state(state)?, &unit);
    state.push(Val::Bool(leader));
    finish_identity_restricted(state, &[&unit], 1)
}

pub(crate) fn is_group_leader(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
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

/// `UnitIsGroupAssistant(unit)` — true only when raid-wide
/// `everyone_assistant` is set and the unit resolves to a party member
/// or the player.
pub(super) fn unit_is_group_assistant(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let assistant = is_group_assistant(&*borrow_state(state)?, &unit);
    state.push(Val::Bool(assistant));
    finish_identity_restricted(state, &[&unit], 1)
}

#[cfg(feature = "retail-12-0-7")]
pub(crate) fn is_group_assistant(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    crate::c_api::c_party_info::roles_1207::is_assistant(st, unit)
}

#[cfg(feature = "client-wrath")]
pub(crate) fn is_group_assistant(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    let name = if matches!(canonical_unit(st, unit), "player" | "pet" | "vehicle") {
        Some(st.player.name.as_str())
    } else {
        visible_party_member(st, unit).map(|member| member.name.as_str())
    };
    name.is_some_and(|name| st.everyone_assistant || st.party_assistants.contains(name))
}

#[cfg(not(any(feature = "retail-12-0-7", feature = "client-wrath")))]
pub(crate) fn is_group_assistant(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    st.everyone_assistant
        && (matches!(canonical_unit(st, unit), "player" | "pet" | "vehicle")
            || visible_party_member(st, unit).is_some())
}

/// `UnitGetAvailableRoles(unit)`: the roles of the class. VERIFIED on Retail (clean room, batch 96):
/// no values for a unit that does not exist.
pub(super) fn unit_get_available_roles(state: &mut LuaState) -> LuaResult<u32> {
    let Some(unit) = crate::lua_api::globals::unit_misc::read_existing_unit(state)? else {
        return Ok(0);
    };
    let class_index = super::unit_class_index(&*borrow_state(state)?, &unit);
    for role in class_roles(class_index) {
        state.push(Val::Bool(role));
    }
    finish_identity_restricted(state, &[&unit], 3)
}

/// `UnitIsRaidOfficer(unit)` — INFERRED: the raid leader or an assistant while
/// the group is a raid (party >= 6, matching `UnitInRaid`).
pub(super) fn unit_is_raid_officer(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let officer = {
        let st = borrow_state(state)?;
        is_raid_group(&st) && (is_group_leader(&st, &unit) || is_group_assistant(&st, &unit))
    };
    state.push(Val::Bool(officer));
    finish_identity_restricted(state, &[&unit], 1)
}

pub(super) fn unit_leads_any_group(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let leads = {
        let st = borrow_state(state)?;
        #[cfg(feature = "retail-12-0-7")]
        let assistant = crate::c_api::c_party_info::roles_1207::is_assistant(&st, &unit);
        #[cfg(not(feature = "retail-12-0-7"))]
        let assistant = st.everyone_assistant;
        if !st.party_group_active || st.party_members.is_empty() {
            false
        } else if matches!(canonical_unit(&st, &unit), "player" | "pet" | "vehicle") {
            st.party_leader_index.is_none() || assistant
        } else if let Some(idx) = active_group_member_index(&st, &unit) {
            st.party_leader_index == Some(idx) || assistant
        } else {
            false
        }
    };
    state.push(Val::Bool(leads));
    finish_identity_restricted(state, &[&unit], 1)
}

pub(crate) fn is_unit_dead(st: &crate::lua_api::state::SimState, unit: &str) -> bool {
    match canonical_unit(st, unit) {
        "player" | "pet" | "vehicle" => st.player.health <= 0,
        "target" => st.current_target.as_ref().is_some_and(|t| t.health <= 0),
        "focus" => st.current_focus.as_ref().is_some_and(|t| t.health <= 0),
        other => visible_party_member(st, other).is_some_and(|m| m.health <= 0),
    }
}

/// Only the player has a released spirit in the model.
fn is_ghost(st: &SimState, unit: &str) -> bool {
    st.death_release.is_ghost && canonical_unit(st, unit) == "player"
}

/// `UnitIsDeadOrGhost(unit)` — true when the unit is dead or in ghost form.
/// Sim treats health <= 0 as dead and has no separate ghost state.
pub(super) fn unit_is_dead_or_ghost(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let dead = {
        let st = borrow_state(state)?;
        is_unit_dead(&st, &unit)
    };
    state.push(Val::Bool(dead));
    Ok(1)
}

/// `UnitIsDead(unit)` — true when the unit is dead and not a ghost.
pub(super) fn unit_is_dead(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let dead = {
        let st = borrow_state(state)?;
        is_unit_dead(&st, &unit) && !is_ghost(&st, &unit)
    };
    state.push(Val::Bool(dead));
    Ok(1)
}

/// `UnitIsGhost(unit)`
pub(super) fn unit_is_ghost(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let ghost = is_ghost(&*borrow_state(state)?, &unit);
    state.push(Val::Bool(ghost));
    Ok(1)
}

/// `UnitIsConnected(unit)` — party tokens read modeled connection state;
/// other known unit tokens retain their existing presence-based behavior.
pub(crate) fn unit_is_connected_in_state(st: &SimState, unit: &str) -> bool {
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

pub(super) fn unit_is_connected(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let connected = {
        let sim = borrow_state(state)?;
        unit_is_connected_in_state(&sim, &unit)
    };
    state.push(Val::Bool(connected));
    Ok(1)
}

/// `UnitIsCorpse(unit)` — true when the unit is dead (same as DeadOrGhost
/// for the sim, which doesn't distinguish ghost runs from corpse runs).
pub(super) fn unit_is_corpse(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let corpse = {
        let st = borrow_state(state)?;
        is_unit_dead(&st, &unit)
    };
    state.push(Val::Bool(corpse));
    Ok(1)
}

/// `UnitIsCivilian(unit)` — civilian NPC flags are not modeled today.
pub(super) fn unit_is_civilian(state: &mut LuaState) -> LuaResult<u32> {
    let _ = Option::<String>::from_stack(state, 1)?;
    state.push(Val::Bool(false));
    Ok(1)
}

/// `UnitIsUnconscious(unit)` — unconscious state is specific to DK
/// start-zone / Monk Transcendence flavour retail mechanics that the
/// sim doesn't model; always false.
pub(super) fn unit_is_unconscious(state: &mut LuaState) -> LuaResult<u32> {
    let _ = Option::<String>::from_stack(state, 1)?;
    state.push(Val::Bool(false));
    Ok(1)
}

/// `UnitHasIncomingResurrection(unit)` — true for the player when
/// `pending_resurrect.is_some()`. Party members do not carry per-unit
/// incoming-resurrect state today; returns false.
pub(super) fn unit_has_incoming_resurrection(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let incoming = {
        let st = borrow_state(state)?;
        matches!(canonical_unit(&st, &unit), "player" | "pet" | "vehicle")
            && st.pending_resurrect.is_some()
    };
    state.push(Val::Bool(incoming));
    Ok(1)
}

/// `UnitIsVisible(unit)` — the sim has no fog-of-war / range-based
/// visibility, so any known unit is visible.
pub(super) fn unit_is_visible(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let visible = {
        let st = borrow_state(state)?;
        match canonical_unit(&st, &unit) {
            "" => false,
            "player" | "vehicle" => true,
            "pet" => st.pet.icon.is_some(),
            "target" => st.current_target.is_some(),
            "focus" => st.current_focus.is_some(),
            other => visible_party_member(&st, other).is_some(),
        }
    };
    state.push(Val::Bool(visible));
    Ok(1)
}
