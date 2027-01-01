use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::death_release::spirit_healer::{
    SPIRIT_HEALER_INTERACTION, accept_spirit_healer,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
#[cfg(test)]
use sim_base::c_api::c_player_interaction_manager::ALLIED_RACE_DETAILS_GIVER;
#[cfg(black_market_api)]
#[cfg(test)]
pub(crate) use sim_base::c_api::c_player_interaction_manager::BLACK_MARKET_INTERACTION;
pub(crate) use sim_base::c_api::c_player_interaction_manager::MAIL_INTERACTION;
pub(crate) use sim_base::c_api::c_player_interaction_manager::clear_interaction_type;
#[cfg(ptr_forever_api)]
pub mod shard_transfer;
/// The mailbox opens with `MAIL_SHOW` before the manager event. VERIFIED for Mists (5.5.4.70631,
/// clean room request 114). INFERRED for Era and Anniversary: they load the same
/// `Shared/PlayerInteractionFrameManager.lua`.
pub(crate) const HAS_CLASSIC_MAIL_EVENTS: bool = matches!(
    ACTIVE,
    ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
);

pub fn register_query_surface(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    // Retail/PTR/WowForever PlayerInteractionManagerDocumentation.lua:64-70 and
    // Mists/Era/Anniversary PlayerInteractionManagerDocumentation.lua:60-65 declare
    // `IsReplacingUnit`; Blizzard_UnitFrame/Classic/TargetFrame.lua:168 calls it on
    // every target change. The pinned 3.3.5 Wrath tree has no such documentation file.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        table_set_rust_fn_static(
            state,
            ns,
            "IsInteractingWithNpcOfType",
            is_interacting_with_npc_of_type,
        )?;
        table_set_rust_fn_static(state, ns, "IsReplacingUnit", is_replacing_unit)?;
    }
    Ok(())
}

/// VERIFIED (clean-room 508-B): without a saved target the call does nothing. No interaction of the
/// simulator saves one; the event that saves it is UNKNOWN.
#[cfg(not(feature = "client-wrath"))]
pub fn reopen_interaction(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub fn resolve_interaction(
    sim: &crate::lua_api::SimState,
    token: &str,
    exact: bool,
    loose: bool,
) -> Option<sim_input::TargetInfo> {
    use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
    let eligible = |token| {
        resolve_unit_snapshot(sim, token).filter(|unit| {
            unit.interaction.in_range
                && (unit.interaction.interactable || unit.interaction.has_loot)
        })
    };
    if token == "anyinteract" {
        return eligible("target").or_else(|| eligible("softinteract"));
    }
    eligible(token).or_else(|| {
        if !exact && loose && token == "softinteract" {
            eligible("target")
        } else {
            None
        }
    })
}

pub fn register_confirmation(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        ns,
        "IsValidNPCInteraction",
        is_interacting_with_npc_of_type,
    )?;
    table_set_rust_fn_static(state, ns, "ConfirmationInteraction", confirm_interaction)?;
    if ACTIVE.shares_retail_12_api() {
        let covenant = ensure_namespace(state, "C_CovenantPreview")?;
        table_set_rust_fn_static(state, covenant, "CloseFromUI", close_covenant_preview)?;
    }
    Ok(())
}

// INFERRED: record a confirmation request only for a currently active interaction. The spirit
// healer revives the ghost that confirms.
fn confirm_interaction(state: &mut LuaState) -> LuaResult<u32> {
    let requested = Option::<i32>::from_stack(state, 1)?;
    let confirmed = {
        let mut sim = borrow_state_mut(state)?;
        let interaction = requested.or_else(|| {
            (sim.active_player_interactions.len() == 1)
                .then(|| sim.active_player_interactions.iter().copied().next())
                .flatten()
        });
        let confirmed = interaction.filter(|kind| sim.active_player_interactions.contains(kind));
        if confirmed.is_some() {
            sim.last_confirmed_interaction = confirmed;
        }
        confirmed
    };
    if confirmed == Some(SPIRIT_HEALER_INTERACTION) {
        accept_spirit_healer(state)?;
    }
    Ok(0)
}

fn is_interacting_with_npc_of_type(state: &mut LuaState) -> LuaResult<u32> {
    let interaction_type = i32::from_stack(state, 1)?;
    let is_interacting = borrow_state(state)?
        .active_player_interactions
        .contains(&interaction_type);
    state.push(rilua::Val::Bool(is_interacting));
    Ok(1)
}

fn is_replacing_unit(state: &mut LuaState) -> LuaResult<u32> {
    // User-approved default, not native evidence.
    state.push(rilua::Val::Bool(false));
    Ok(1)
}

pub fn clear_interaction(state: &mut LuaState) -> LuaResult<u32> {
    let Ok(interaction_type) = i32::from_stack(state, 1) else {
        return Ok(0);
    };
    clear_interaction_type(state, interaction_type)?;
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allied_race_details_giver_matches_sequential_enum_position() {
        let entries = crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE.1;
        let position = entries
            .iter()
            .position(|name| *name == "AlliedRaceDetailsGiver")
            .expect("AlliedRaceDetailsGiver must be registered in PLAYER_INTERACTION_TYPE");
        assert_eq!(position as i32, ALLIED_RACE_DETAILS_GIVER);
    }

    #[cfg(black_market_api)]
    #[test]
    fn black_market_auctioneer_matches_sequential_enum_position() {
        let entries = crate::lua_api::globals::enum_data::PLAYER_INTERACTION_TYPE.1;
        let position = entries
            .iter()
            .position(|name| *name == "BlackMarketAuctioneer");
        assert_eq!(position, Some(BLACK_MARKET_INTERACTION as usize));
    }
}

// CovenantPreviewDocumentation.lua:11 and PlayerInteractionManagerConstantsDocumentation.lua:59.
const COVENANT_PREVIEW_INTERACTION: i32 = 46;

fn close_covenant_preview(state: &mut LuaState) -> LuaResult<u32> {
    clear_interaction_type(state, COVENANT_PREVIEW_INTERACTION)?;
    Ok(0)
}
