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

pub(crate) use sim_base::lua_api::globals::group_queries::unit_name_for;
use sim_social::lua_api::globals::group_queries::register_group_status;
use sim_social::lua_api::globals::group_queries::register_unit_liveness;
use sim_social::lua_api::globals::group_queries::register_unit_membership_relationships;
use sim_social::lua_api::globals::group_queries::register_unit_queries;
use sim_social::lua_api::globals::group_queries::register_unit_reaction_relationships;
use sim_social::lua_api::globals::group_queries::set_global;
#[path = "group_queries_relationships.rs"]
pub(crate) mod relationships;

#[path = "real/raid_assignments.rs"]
mod raid_assignments;

use super::real::lfd_deserter;
use rilua::vm::state::LuaState;

pub fn register_all(state: &mut LuaState) {
    register_group_status(state);
    raid_assignments::register(state);
    register_unit_queries(state);
    register_unit_relationships(state);
    #[cfg(feature = "client-wowforever")]
    set_global(state, "UnitInAnyGroup", relationships::unit_in_any_group);
    #[cfg(feature = "retail-12-1-5")]
    set_global(
        state,
        "UnitInAnyGroup",
        relationships::retail_unit_in_any_group,
    );
    register_unit_liveness(state);
}

fn register_unit_relationships(state: &mut LuaState) {
    register_unit_reaction_relationships(state);
    register_unit_membership_relationships(state);
    register_unit_group_roles(state);
    set_global(state, "UnitIsPossessed", relationships::unit_is_possessed);
    set_global(state, "UnitIsCharmed", relationships::unit_is_possessed);
    set_global(
        state,
        "UnitIsOwnerOrControllerOfUnit",
        relationships::unit_is_owner_or_controller_of_unit,
    );
    set_global(state, "UnitIsPVP", relationships::unit_is_pvp);
    set_global(
        state,
        "UnitRealmRelationship",
        relationships::unit_realm_relationship,
    );
    set_global(state, "UnitInPartyIsAI", relationships::unit_in_party_is_ai);
    set_global(
        state,
        "UnitIsPVPFreeForAll",
        relationships::unit_is_pvp_free_for_all,
    );
    set_global(state, "UnitPhaseReason", relationships::unit_phase_reason);
    #[cfg(classic_client_api)]
    set_global(state, "UnitInPhase", relationships::unit_in_phase);
    set_global(state, "UnitHasLFGDeserter", lfd_deserter::unit_has_deserter);
    set_global(
        state,
        "UnitHasLFGRandomCooldown",
        lfd_deserter::unit_has_random_cooldown,
    );
}

fn register_unit_group_roles(state: &mut LuaState) {
    set_global(
        state,
        "UnitGroupRolesAssigned",
        super::real::unit_roles::unit_group_roles_assigned,
    );
    set_global(
        state,
        "UnitGroupRolesAssignedEnum",
        super::real::unit_roles::unit_group_roles_assigned_enum,
    );
    set_global(
        state,
        "UnitGetAvailableRoles",
        relationships::unit_get_available_roles,
    );
    set_global(
        state,
        "UnitIsRaidOfficer",
        relationships::unit_is_raid_officer,
    );
    set_global(
        state,
        "UnitIsGroupLeader",
        relationships::unit_is_group_leader,
    );
    set_global(
        state,
        "UnitIsGroupAssistant",
        relationships::unit_is_group_assistant,
    );
}
