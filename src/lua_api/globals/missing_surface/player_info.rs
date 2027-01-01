//! `C_PlayerInfo` probe surface backed by `SimState.player`.
//!
//! Migrates 6 entries off the namespace stub tables:
//!
//! - `GetAlternateFormInfo()` — returns `(hasAlternateForm, inAlternateForm)` bools.
//! - `GetContentDifficultyCreatureForPlayer(unitToken)` — returns an
//!   `Enum.RelativeContentDifficulty` number (default 2 = equal).
//! - `GetGlidingInfo()` — returns movement-backed skyriding/gliding state.
//! - `GetPlayerMythicPlusRatingSummary(playerToken)` — returns a
//!   `MythicPlusRatingSummary` table or nothing if no data.
//! - `IsPlayerEligibleForNPE()` / `IsPlayerEligibleForNPEv2()` — return
//!   `(isEligible, failureReason)`. Best guess (native UNKNOWN): both read the
//!   single `is_npe_eligible` flag; the simulator models one NPE gate.
//! - `IsPlayerNPERestricted()` — returns the `is_npe_restricted` bool.
//! - `IsPlayerInRPE()` — returns the `is_in_rpe` bool.

use super::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_system::lua_api::globals::missing_surface::player_info::get_alternate_form_info;
use sim_system::lua_api::globals::missing_surface::player_info::get_display_id;
use sim_system::lua_api::globals::missing_surface::player_info::get_gliding_info;
use sim_system::lua_api::globals::missing_surface::player_info::get_native_display_id;
#[cfg(modern_retail_api)]
use sim_system::lua_api::globals::missing_surface::player_info::get_pet_stable_display_id;
use sim_system::lua_api::globals::missing_surface::player_info::get_player_mythic_plus_rating_summary;
use sim_system::lua_api::globals::missing_surface::player_info::is_player_eligible_for_npe;
use sim_system::lua_api::globals::missing_surface::player_info::is_player_in_rpe;
use sim_system::lua_api::globals::missing_surface::player_info::is_player_npe_restricted;

pub(super) fn register_player_info_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_PlayerInfo")?;
    table_set_rust_fn_static(state, ns, "GetAlternateFormInfo", get_alternate_form_info)?;
    #[cfg(modern_retail_api)]
    table_set_rust_fn_static(
        state,
        ns,
        "GetPlayerCharacterData",
        crate::c_api::c_character_creation::publish_player_character_data,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "CanPlayerUseMountEquipment",
        can_player_use_mount_equipment,
    )?;
    table_set_rust_fn_static(state, ns, "GetDisplayID", get_display_id)?;
    #[cfg(modern_retail_api)]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            ns,
            "GetPetStableCreatureDisplayInfoID",
            get_pet_stable_display_id,
        )?;
    }
    table_set_rust_fn_static(state, ns, "GetNativeDisplayID", get_native_display_id)?;
    table_set_rust_fn_static(state, ns, "GetGlidingInfo", get_gliding_info)?;
    table_set_rust_fn_static(
        state,
        ns,
        "GetPlayerMythicPlusRatingSummary",
        get_player_mythic_plus_rating_summary,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "IsPlayerEligibleForNPE",
        is_player_eligible_for_npe,
    )?;
    table_set_rust_fn_static(
        state,
        ns,
        "IsPlayerEligibleForNPEv2",
        is_player_eligible_for_npe,
    )?;
    table_set_rust_fn_static(state, ns, "IsPlayerNPERestricted", is_player_npe_restricted)?;
    table_set_rust_fn_static(state, ns, "IsPlayerInRPE", is_player_in_rpe)?;
    Ok(())
}

fn can_player_use_mount_equipment(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::collections_availability::can_player_use_mount_equipment(state)
}
