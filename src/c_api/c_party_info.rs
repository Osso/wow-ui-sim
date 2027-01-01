//! `C_PartyInfo` probe surface backed by group state.
//!
//! `GetActiveCategories`, `GetActiveGroupType`, `IsPartyFull`, and
//! `IsGUIDInGroup` read the existing party roster model. `LeaveParty` and
//! `UninviteUnit` mutate the same roster paths as their legacy globals. Loot
//! availability follows game rule 157 on Forever and is seeded elsewhere, while Retail 12.0.5 loot getter/setter
//! share the legacy model. Instance abandon uses supplied vote observations.
use sim_social::c_api::c_party_info::c_party_info_get_available_loot_methods;
#[cfg(feature = "client-wrath")]
use sim_social::c_api::c_party_info::c_party_info_get_loot_method;
use sim_social::c_api::c_party_info::c_party_info_is_loot_method_available;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_social::c_api::c_party_info::c_party_info_leave_party;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_social::c_api::c_party_info::party_min_item_level;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::c_party_info::register_admin;
use sim_social::c_api::c_party_info::register_group_membership_probes;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_social::c_api::c_party_info::register_instance_abandon_vote_surface;
use sim_social::c_api::c_party_info::register_min_level_query;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use sim_social::c_api::c_party_info::register_party_policy;
#[cfg(modern_retail_api)]
use sim_social::c_api::c_party_info::register_party_raid_list;
// C_PartyInfo.IsChallengeModeActive: PartyInfoDocumentation.lua:369.

use crate::c_api::helpers::ensure_namespace;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::globals::group_verbs::{convert_to_party, convert_to_raid};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
#[cfg(classic_client_api)]
use rilua::Val;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

#[cfg(not(feature = "client-wrath"))]
pub(crate) mod countdown;
#[cfg(not(feature = "client-wrath"))]
mod loot_method;
#[cfg(any(modern_retail_api, classic_client_api))]
pub(crate) mod outgoing_invites;
#[cfg(not(feature = "client-wrath"))]
pub(crate) mod pending_invites;
#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
mod ping_restrictions;
#[cfg(feature = "retail-12-0-7")]
pub(crate) mod solo_1207;

pub(crate) fn register_c_party_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_PartyInfo")?;
    #[cfg(not(feature = "client-wrath"))]
    pending_invites::register(state)?;
    #[cfg(modern_retail_api)]
    outgoing_invites::register(state, table_ref)?;
    #[cfg(classic_client_api)]
    {
        outgoing_invites::register_global(state)?;
        // INFERRED: a walk-in party is a group of a delve, which the Classic clients do not have.
        table_set_rust_fn_static(state, table_ref, "IsPartyWalkIn", |state| {
            state.push(Val::Bool(false));
            Ok(1)
        })?;
    }
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "InviteUnit",
        crate::lua_api::globals::group_verbs::invite_unit,
    )?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsChallengeModeActive",
        super::challenge_run::is_active,
    )?;
    // INFERRED: party restrictions follow the active run. PartyInfoDocumentation.lua:54 of Retail and
    // Forever and both Classic captures have the query.
    #[cfg(not(feature = "client-wrath"))]
    table_set_rust_fn_static(
        state,
        table_ref,
        "ChallengeModeRestrictionsActive",
        super::challenge_run::is_active,
    )?;
    register_group_membership_probes(state, table_ref)?;
    #[cfg(modern_retail_api)]
    register_party_raid_list(state, table_ref)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    register_modern_party_commands(state, table_ref)?;
    register_min_level_query(state, table_ref)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(state, table_ref, "GetMinItemLevel", party_min_item_level)?;
    register_loot_method_probes(state, table_ref)?;
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    ping_restrictions::register(state, table_ref)?;
    #[cfg(not(feature = "client-wrath"))]
    countdown::register(state, table_ref)?;
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_modern_party_commands(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    register_instance_abandon_vote_surface(state, table_ref)?;
    register_party_policy(state, table_ref)?;
    table_set_rust_fn_static(state, table_ref, "ConvertToRaid", convert_to_raid)?;
    register_conversion_confirmations(state, table_ref)
}

fn register_loot_method_probes(state: &mut LuaState, table_ref: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetAvailableLootMethods",
        c_party_info_get_available_loot_methods,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "IsLootMethodAvailable",
        c_party_info_is_loot_method_available,
    )?;
    #[cfg(feature = "client-wrath")]
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetLootMethod",
        c_party_info_get_loot_method,
    )?;
    #[cfg(not(feature = "client-wrath"))]
    loot_method::register(state, table_ref)?;
    Ok(())
}

// INFERRED shared PartyInfoDocumentation.lua:63–67, 92–101, 129–137.
// The simulator owns one active roster; confirmation uses the same roster as LeaveParty.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_conversion_confirmations(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "ConfirmConvertToRaid", convert_to_raid)?;
    table_set_rust_fn_static(state, ns, "ConfirmLeaveParty", c_party_info_leave_party)?;
    table_set_rust_fn_static(state, ns, "ConvertToParty", convert_to_party)
}
