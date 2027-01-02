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

pub(crate) use sim_base::lua_api::globals::group_queries::active_party_count;
pub(crate) use sim_base::lua_api::globals::group_queries::existing_unit_level;
pub(crate) use sim_base::lua_api::globals::group_queries::unit_class_index;
use sim_base::lua_api::globals::group_queries::unit_creature_type as creature_type_of_unit;
pub(crate) use sim_base::lua_api::globals::group_queries::unit_exists_in_state;
pub(crate) use sim_base::lua_api::globals::group_queries::unit_name_for;
pub(super) use sim_base::lua_api::globals::group_queries::visible_party_member;
use sim_base::lua_api::globals::unit_reaction::{Relation, relation, relation_to_player};
#[path = "group_queries_relationships.rs"]
pub mod relationships;

#[path = "real/raid_assignments.rs"]
pub mod raid_assignments;
use super::unit_api::{active_group_member_index, canonical_unit, is_raid_group};
use super::unit_misc::identity_output;
use crate::lua_api::game_data::CLASS_LABELS;
use crate::lua_api::methods::{
    borrow_state, create_string, create_string_static, table_get, table_set,
};
use crate::lua_api::state::PartyMember;
use crate::lua_bridge::FromStack;
use rilua::vm::closure::{Closure, RustClosure};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, RustFn, Val};

const LE_PARTY_CATEGORY_HOME: i32 = 1;
const LE_PARTY_CATEGORY_INSTANCE: i32 = 2;

pub fn register_group_status(state: &mut LuaState) {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        set_global(
            state,
            "GetGroupMemberCounts",
            super::real::group_role_counts::get_group_member_counts,
        );
    }
    set_global(state, "GetNumGroupMembers", get_num_group_members);
    set_global(state, "GetNumSubgroupMembers", get_num_subgroup_members);
    set_global(state, "GetNumPartyMembers", get_num_subgroup_members);
    set_global(state, "GetNumRaidMembers", get_num_raid_members);
    #[cfg(not(feature = "client-wrath"))]
    set_global(state, "GetHomePartyInfo", get_home_party_info);
    set_global(state, "GetRaidRosterInfo", get_raid_roster_info);
    set_global(state, "IsInGroup", is_in_group);
    set_global(state, "IsInRaid", is_in_raid);
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        set_global(state, "IsChatChannelRaid", is_chat_channel_raid);
    }
    set_global(state, "IsPartyLFG", is_party_lfg);
    // Two flags of the group (answer 537, part 1). INFERRED: the server sets both for a group of the
    // finder, and both stay until the group ends.
    set_global(state, "HasLFGRestrictions", is_party_lfg);
    set_global(state, "IsGroupLeader", is_group_leader);
    set_global(state, "IsEveryoneAssistant", is_everyone_assistant);
    set_global(state, "IsPartyWorldPVP", always_false);
    set_global(state, "GroupHasOfflineMember", group_has_offline_member);
}

pub fn register_unit_queries(state: &mut LuaState) {
    set_global(state, "UnitExists", unit_exists);
    set_global(state, "UnitName", unit_name);
    set_global(state, "UnitNameUnmodified", unit_name_unmodified);
    set_global(state, "UnitClass", unit_class);
    set_global(state, "UnitLevel", unit_level);
    set_global(state, "UnitEffectiveLevel", unit_effective_level);
    set_global(state, "UnitClassification", unit_classification);
    set_global(state, "UnitCreatureType", unit_creature_type);
    set_global(
        state,
        "UnitTreatAsPlayerForDisplay",
        unit_treat_as_player_for_display,
    );
    set_global(state, "UnitSelectionColor", unit_selection_color);
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        set_global(state, "UnitSelectionType", unit_selection_type);
    }
    set_global(state, "UnitFactionGroup", relationships::unit_faction_group);
    set_global(state, "UnitInRange", relationships::unit_in_range);
    set_global(
        state,
        "CheckInteractDistance",
        relationships::check_interact_distance,
    );
    set_global(
        state,
        "UnitInBattleground",
        relationships::unit_in_battleground,
    );
}

pub fn register_unit_reaction_relationships(state: &mut LuaState) {
    set_global(state, "UnitIsFriend", unit_is_friend);
    set_global(state, "UnitIsEnemy", unit_is_enemy);
    set_global(state, "UnitCanAttack", unit_can_attack);
    set_global(state, "UnitCanAssist", unit_is_friend);
    set_global(state, "UnitCanCooperate", unit_is_friend);
    set_global(
        state,
        "UnitLeadsAnyGroup",
        relationships::unit_leads_any_group,
    );
}

pub fn register_unit_membership_relationships(state: &mut LuaState) {
    set_global(state, "UnitInParty", relationships::unit_in_party);
    set_global(state, "UnitInRaid", relationships::unit_in_raid);
    set_global(
        state,
        "UnitInOtherParty",
        relationships::unit_in_other_party,
    );
    register_unit_subgroup_if_supported(state);
    set_global(
        state,
        "UnitPlayerOrPetInParty",
        relationships::unit_player_or_pet_in_party,
    );
    set_global(
        state,
        "UnitPlayerOrPetInRaid",
        relationships::unit_player_or_pet_in_raid,
    );
    set_global(
        state,
        "UnitTargetsVehicleInRaidUI",
        relationships::unit_targets_vehicle_in_raid_ui,
    );
}

fn register_unit_subgroup_if_supported(state: &mut LuaState) {
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::Mists
            | crate::client_profile::ClientProfile::Era
            | crate::client_profile::ClientProfile::Anniversary
            | crate::client_profile::ClientProfile::WowForever
    ) {
        // INFERRED (consumer-required publication; API documentation lists it).
        set_global(state, "UnitInSubgroup", relationships::unit_in_subgroup);
    }
}

pub fn register_unit_liveness(state: &mut LuaState) {
    set_global(state, "UnitIsDead", relationships::unit_is_dead);
    set_global(state, "UnitIsGhost", relationships::unit_is_ghost);
    set_global(
        state,
        "UnitIsDeadOrGhost",
        relationships::unit_is_dead_or_ghost,
    );
    set_global(state, "UnitIsConnected", relationships::unit_is_connected);
    set_global(state, "UnitIsCorpse", relationships::unit_is_corpse);
    set_global(state, "UnitIsCivilian", relationships::unit_is_civilian);
    set_global(
        state,
        "UnitIsUnconscious",
        relationships::unit_is_unconscious,
    );
    set_global(
        state,
        "UnitHasIncomingResurrection",
        relationships::unit_has_incoming_resurrection,
    );
    set_global(state, "UnitIsVisible", relationships::unit_is_visible);
}

pub fn set_global(state: &mut LuaState, name: &'static str, func: RustFn) {
    let global = state.global;
    let function = make_function(state, name, func);
    table_set(state, Val::Table(global), name, function);
    state.gc.barrier_back(global);
}

fn make_function(state: &mut LuaState, name: &'static str, func: RustFn) -> Val {
    let closure = Closure::Rust(RustClosure::new(func, name));
    Val::Function(state.gc.alloc_closure(closure))
}

fn get_num_subgroup_members(state: &mut LuaState) -> LuaResult<u32> {
    let n = active_party_count_for_arg(state, 1)? as f64;
    state.push(Val::Num(n));
    Ok(1)
}

fn get_num_group_members(state: &mut LuaState) -> LuaResult<u32> {
    let party_count = active_party_count_for_arg(state, 1)?;
    // Match mlua master: party_count + 1 (counting the player) when in a
    // group, else 0.
    let n = if party_count > 0 { party_count + 1 } else { 0 };
    state.push(Val::Num(n as f64));
    Ok(1)
}

/// `GetHomePartyInfo(table)` fills the table, or a new one, with the names of the other members of
/// the home group. The modeled group is always the home group.
#[cfg(not(feature = "client-wrath"))]
fn get_home_party_info(state: &mut LuaState) -> LuaResult<u32> {
    use crate::{lua_api::methods::table_set_num, lua_bridge::stack_val};
    use rilua::vm::table::Table;
    let table = match stack_val(state, 1) {
        Val::Table(table) => table,
        _ => state.gc.alloc_table(Table::new()),
    };
    let names: Vec<String> = {
        let sim = borrow_state(state)?;
        let members = sim.party_members.iter().filter(|_| sim.party_group_active);
        members.map(|member| member.name.clone()).collect()
    };
    let old_count = state.gc.tables.get(table);
    let old_count = old_count.map_or(0, |table| table.len(&state.gc.string_arena));
    for index in 0..old_count.max(names.len()) {
        let name = names.get(index).map(|name| create_string(state, name));
        table_set_num(state, table, (index + 1) as f64, name.unwrap_or(Val::Nil));
    }
    state.push(Val::Table(table));
    Ok(1)
}

fn is_in_group(state: &mut LuaState) -> LuaResult<u32> {
    let in_group = active_party_count_for_arg(state, 1)? > 0;
    state.push(Val::Bool(in_group));
    Ok(1)
}

fn is_in_raid(state: &mut LuaState) -> LuaResult<u32> {
    let in_raid = is_raid_group(&*borrow_state(state)?);
    state.push(Val::Bool(in_raid));
    Ok(1)
}

/// `GetNumRaidMembers()` — retail returns total raid size (player + others)
/// when in a raid, else 0. Follows the same ≥ 6-party raid threshold as
/// `IsInRaid`.
fn get_num_raid_members(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let n = if is_raid_group(&sim) {
        sim.party_members.len() + 1
    } else {
        0
    };
    drop(sim);
    state.push(Val::Num(n as f64));
    Ok(1)
}

fn get_raid_roster_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?.max(0) as usize;
    let Some(member) = raid_roster_member(state, index)? else {
        push_empty_raid_roster_info(state);
        return Ok(12);
    };

    push_raid_roster_info(state, index, &member)?;
    Ok(12)
}

fn raid_roster_member(state: &LuaState, index: usize) -> LuaResult<Option<PartyMember>> {
    let st = borrow_state(state)?;
    let roster_count = st.party_members.len() + 1;
    if !st.party_group_active || index == 0 || index > roster_count {
        return Ok(None);
    }
    let member = if index == 1 {
        Some(player_as_raid_member(&st))
    } else {
        st.party_members.get(index - 2).cloned()
    };
    Ok(member)
}

fn group_has_offline_member(state: &mut LuaState) -> LuaResult<u32> {
    let offline = {
        let st = borrow_state(state)?;
        st.party_group_active && st.party_members.iter().any(|member| !member.connected)
    };
    state.push(Val::Bool(offline));
    Ok(1)
}

fn player_as_raid_member(st: &crate::lua_api::state::SimState) -> PartyMember {
    PartyMember {
        raid_subgroup: st.player_raid_subgroup,
        map_position: None,
        faction_group: None,
        #[cfg(feature = "retail-12-1-5")]
        pvp: None,
        guid: st.player.guid.clone(),
        name: st.player.name.clone(),
        // INFERRED: the local player's name is already cached.
        name_cached: true,
        connected: true,
        race_index: None,
        class_index: st.player.class_index,
        level: st.player.level,
        health: st.player.health,
        health_max: st.player.health_max,
        power: st.player.power,
        power_max: st.player.power_max,
        power_type: st.player.power_type,
        power_type_name: String::new(),
        dead_since: None,
        buffs: Vec::new(),
        debuffs: Vec::new(),
    }
}

fn push_empty_raid_roster_info(state: &mut LuaState) {
    for _ in 0..12 {
        state.push(Val::Nil);
    }
}

/// The roster puts the player first, then the party members.
fn roster_unit(index: usize) -> String {
    match index {
        1 => "player".to_owned(),
        _ => format!("party{}", index - 1),
    }
}

fn read_raid_roster_name(
    state: &mut LuaState,
    index: usize,
    member: &PartyMember,
) -> LuaResult<Val> {
    if !member.name_cached {
        // INFERRED: the post's "Unknown" uses the existing localized UNKNOWN global.
        let global = Val::Table(state.global);
        return Ok(table_get(state, global, "UNKNOWN"));
    }
    let secret = super::unit_misc::unit_identity_is_secret(state, &roster_unit(index))?;
    Ok(identity_output(state, &member.name, secret))
}

fn push_raid_roster_info(
    state: &mut LuaState,
    index: usize,
    member: &PartyMember,
) -> LuaResult<()> {
    let name = read_raid_roster_name(state, index, member)?;
    let (rank, assignment) = raid_standing(state, index, member)?;
    let subgroup = f64::from(member.raid_subgroup.unwrap_or(((index - 1) / 5 + 1) as u8));
    let (class_name, class_file, _) = class_info(member.class_index);
    let class_name = create_string_static(state, class_name);
    let class_file = create_string_static(state, class_file);
    let zone = create_string_static(state, "");
    let (assigned_role, _) = super::real::unit_roles::read_role(state, &roster_unit(index))?;
    let assigned_role = create_string_static(state, assigned_role);

    state.push(name);
    state.push(Val::Num(rank));
    state.push(Val::Num(subgroup));
    state.push(Val::Num(member.level as f64));
    state.push(class_name);
    state.push(class_file);
    state.push(zone);
    state.push(Val::Bool(true));
    state.push(Val::Bool(member.health <= 0));
    state.push(assignment);
    state.push(Val::Nil);
    state.push(assigned_role);
    Ok(())
}

/// Raid rank and the main tank or main assist assignment of one roster row.
fn raid_standing(
    state: &mut LuaState,
    index: usize,
    member: &PartyMember,
) -> LuaResult<(f64, Val)> {
    let (rank, assignment) = {
        let sim = borrow_state(state)?;
        let assistant = relationships::is_group_assistant(&sim, &roster_unit(index));
        // Row 1 is the player; party member `n` is row `n + 2`.
        let rank = match sim.party_leader_index == index.checked_sub(2) {
            true => 2.0,
            false if assistant => 1.0,
            false => 0.0,
        };
        let assignment = ["MAINTANK", "MAINASSIST"].into_iter().find(|token| {
            sim.raid_assignments
                .contains(&((*token).to_owned(), member.name.clone()))
        });
        (rank, assignment)
    };
    let assignment = assignment.map_or(Val::Nil, |token| create_string_static(state, token));
    Ok((rank, assignment))
}
fn is_party_lfg(state: &mut LuaState) -> LuaResult<u32> {
    let lfg = borrow_state(state)?.is_party_lfg;
    state.push(Val::Bool(lfg));
    Ok(1)
}

/// `IsGroupLeader()` — true when the player is in a group AND leads it.
/// `SimState.party_leader_index = None` means the player is the leader.
fn is_group_leader(state: &mut LuaState) -> LuaResult<u32> {
    let in_group = active_party_count(state)? > 0;
    let leader = in_group && borrow_state(state)?.party_leader_index.is_none();
    state.push(Val::Bool(leader));
    Ok(1)
}

fn is_everyone_assistant(state: &mut LuaState) -> LuaResult<u32> {
    let flag = borrow_state(state)?.everyone_assistant;
    state.push(Val::Bool(flag));
    Ok(1)
}

fn active_party_count_for_arg(state: &mut LuaState, index: i32) -> LuaResult<usize> {
    if party_category_arg(state, index)? == Some(LE_PARTY_CATEGORY_INSTANCE) {
        return Ok(0);
    }

    active_party_count(state)
}

fn party_category_arg(state: &mut LuaState, index: i32) -> LuaResult<Option<i32>> {
    let category = Option::<f64>::from_stack(state, index)?;
    Ok(category
        .map(|value| value as i32)
        .filter(|value| matches!(*value, LE_PARTY_CATEGORY_HOME | LE_PARTY_CATEGORY_INSTANCE)))
}

fn unit_exists(state: &mut LuaState) -> LuaResult<u32> {
    let unit = super::unit_misc::read_unit_name_token(state)?;
    let exists = unit_exists_in_state(&*borrow_state(state)?, &unit);
    state.push(Val::Bool(exists));
    Ok(1)
}

/// `UnitName` follows `SecretWhenUnitNameIdentityRestricted`.
fn unit_name(state: &mut LuaState) -> LuaResult<u32> {
    if crate::lua_bridge::stack_val(state, 1).is_nil() {
        // Clean-room answer 413, part 6: VERIFIED for Retail, INFERRED for the others and for nil.
        let usage = "Usage: local unitName, unitServer = UnitName(unit)";
        return Err(super::real::stdlib_arguments::usage_error(state, 1, usage));
    }
    push_unit_name(state, true)
}

/// `UnitNameUnmodified` follows plain `SecretWhenUnitIdentityRestricted`.
fn unit_name_unmodified(state: &mut LuaState) -> LuaResult<u32> {
    push_unit_name(state, false)
}

fn push_unit_name(state: &mut LuaState, name_rules: bool) -> LuaResult<u32> {
    let unit = super::unit_misc::read_unit_name_token(state)?;
    let forever = crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever;
    // Two results on each client, both nil without a unit (the wowless `UnitName` test).
    let Some(name) = unit_name_for(state, &unit)? else {
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(2);
    };
    let secret = if name_rules {
        super::real::unit_secret_predicates::unit_name_identity_restricted(state, &unit)?
    } else {
        super::unit_misc::unit_identity_is_secret(state, &unit)?
    };
    let surname = {
        let sim = borrow_state(state)?;
        let is_player = forever && canonical_unit(&sim, &unit) == "player";
        is_player.then(|| sim.player.surname.clone()).flatten()
    };
    let value = identity_output(state, &name, secret);
    state.push(value);
    let second = surname
        .as_deref()
        .map(|surname| identity_output(state, surname, secret))
        .unwrap_or(Val::Nil);
    state.push(second);
    Ok(2)
}

fn unit_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = match super::unit_misc::read_existing_unit(state)? {
        Some(unit) => existing_unit_level(&*borrow_state(state)?, &unit),
        None => 0,
    };
    state.push(Val::Num(f64::from(level)));
    Ok(1)
}

fn unit_effective_level(state: &mut LuaState) -> LuaResult<u32> {
    if cfg!(feature = "client-wowforever") {
        let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
        let supplied = {
            let sim = borrow_state(state)?;
            (canonical_unit(&sim, &unit) == "player")
                .then_some(sim.player.effective_level)
                .filter(|level| *level != 0)
        };
        if let Some(level) = supplied {
            state.push(Val::Num(f64::from(level)));
            return Ok(1);
        }
    }
    unit_level(state)
}

fn unit_class(state: &mut LuaState) -> LuaResult<u32> {
    let Some(unit) = super::unit_misc::read_existing_unit(state)? else {
        return Ok(0);
    };
    let class_index = unit_class_index(&*borrow_state(state)?, &unit);
    let (class_name, class_file, class_id) = class_info(class_index);
    let class_name_val = create_string_static(state, class_name);
    let class_file_val = create_string_static(state, class_file);
    state.push(class_name_val);
    state.push(class_file_val);
    state.push(Val::Num(class_id as f64));
    super::real::unit_secret_predicates::finish_identity_restricted(state, &[&unit], 3)
}

fn unit_classification(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let classification = {
        let st = borrow_state(state)?;
        match canonical_unit(&st, &unit) {
            "target" => st
                .current_target
                .as_ref()
                .map(|target| target.classification.clone())
                .unwrap_or_else(|| "normal".to_string()),
            "focus" => st
                .current_focus
                .as_ref()
                .map(|target| target.classification.clone())
                .unwrap_or_else(|| "normal".to_string()),
            _ => "normal".to_string(),
        }
    };
    let value = create_string(state, &classification);
    state.push(value);
    Ok(1)
}

/// A unit that does not exist, or whose type is not known, gives nil.
fn unit_creature_type(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let creature_type = creature_type_of_unit(&*borrow_state(state)?, &unit);
    let Some(name) = creature_type else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let id = sim_base::c_api::creature_type::by_name(&name).map(|found| found.id);
    let name = create_string(state, &name);
    state.push(name);
    if cfg!(feature = "client-wrath") {
        return Ok(1);
    }
    state.push(id.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    super::real::unit_secret_predicates::finish_identity_restricted(state, &[&unit], 2)
}

#[cfg(feature = "retail-12-0-5")]
fn unit_treat_as_player_for_display(state: &mut LuaState) -> LuaResult<u32> {
    super::real::nameplate_display::unit_treat_as_player_for_display(state)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn unit_treat_as_player_for_display(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let treat_as_player = super::unit_probes::is_player_or_their_pet(&*borrow_state(state)?, &unit);
    state.push(Val::Bool(treat_as_player));
    Ok(1)
}

/// The relation of the two units that the caller names.
fn relation_argument(state: &LuaState) -> LuaResult<Option<Relation>> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let other = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    Ok(relation(&*borrow_state(state)?, &unit, &other))
}

fn unit_is_friend(state: &mut LuaState) -> LuaResult<u32> {
    let is_friend = relation_argument(state)?.is_some_and(Relation::is_friend);
    state.push(Val::Bool(is_friend));
    Ok(1)
}

fn unit_is_enemy(state: &mut LuaState) -> LuaResult<u32> {
    let is_enemy = relation_argument(state)?.is_some_and(Relation::is_enemy);
    state.push(Val::Bool(is_enemy));
    Ok(1)
}

fn unit_can_attack(state: &mut LuaState) -> LuaResult<u32> {
    let can_attack = relation_argument(state)?.is_some_and(|found| found.can_attack);
    state.push(Val::Bool(can_attack));
    Ok(1)
}

/// The numbers that `UnitSelectionType` gives. INFERRED from the unit frame libraries of
/// players, whose colour tables use them as keys.
#[derive(Clone, Copy)]
enum SelectionType {
    Hostile = 0,
    Unfriendly = 1,
    Neutral = 2,
    Friendly = 3,
}

fn selection_type(sim: &SimState, unit: &str) -> SelectionType {
    match relation_to_player(sim, unit).map(|found| found.reaction) {
        Some(..=2) => SelectionType::Hostile,
        Some(3) => SelectionType::Unfriendly,
        Some(4) | None => SelectionType::Neutral,
        Some(5..) => SelectionType::Friendly,
    }
}

fn unit_selection_type(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let selection = selection_type(&*borrow_state(state)?, &unit);
    state.push(Val::Num(f64::from(selection as u8)));
    Ok(1)
}

fn unit_selection_color(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let (r, g, b) = match selection_type(&*borrow_state(state)?, &unit) {
        SelectionType::Hostile => (1.0, 0.0, 0.0),
        SelectionType::Unfriendly => (1.0, 0.5, 0.0),
        SelectionType::Friendly => (0.0, 1.0, 0.0),
        SelectionType::Neutral => (1.0, 1.0, 0.0),
    };
    state.push(Val::Num(r));
    state.push(Val::Num(g));
    state.push(Val::Num(b));
    Ok(3)
}

pub(crate) fn class_info(class_index: i32) -> (&'static str, &'static str, i32) {
    const CLASS_FILES: &[&str] = &[
        "WARRIOR",
        "PALADIN",
        "HUNTER",
        "ROGUE",
        "PRIEST",
        "DEATHKNIGHT",
        "SHAMAN",
        "MAGE",
        "WARLOCK",
        "MONK",
        "DRUID",
        "DEMONHUNTER",
        "EVOKER",
    ];

    let idx = class_index
        .max(1)
        .min(CLASS_LABELS.len() as i32)
        .saturating_sub(1) as usize;
    (CLASS_LABELS[idx], CLASS_FILES[idx], class_index.max(1))
}

fn always_false(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

// INFERRED: Retail and Forever Mainline VoiceUtils.lua; home group only.
// The group model supports home membership, not independent instance rosters.
fn is_chat_channel_raid(state: &mut LuaState) -> LuaResult<u32> {
    let kind = i32::from_stack(state, 1)?;
    // Forever ChatConstantsDocumentation.lua:49-52: PrivateParty=2, DiscordParty=5.
    let home = kind == 2
        || (kind == 5
            && crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::WowForever);
    let raid = home && is_raid_group(&*borrow_state(state)?);
    state.push(Val::Bool(raid));
    Ok(1)
}
