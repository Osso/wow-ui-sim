//! `C_PlayerInteractionManager` surface consumed by NPC-interaction frames
//! (allied races, gossip, vendor, ...).
//!
//! State source:
//!
//! - `state.active_player_interactions: HashSet<i32>` — the set of
//!   `Enum.PlayerInteractionType` values whose corresponding NPC dialog is
//!   currently open. `ClearInteraction(type)` removes an active entry, fires
//!   its mapped close event when present, then requests the generic manager-hide
//!   notification with the interaction type outside Wrath. A confirmation of the spirit
//!   healer revives the ghost (`death_release::spirit_healer`).
//!
//! Only the type-specific close-event mapping the project currently consumes
//! is wired up. New interaction types should add a row to
//! [`close_event_for_interaction`] when their addon code lands.

use crate::c_api::c_item_interaction::{ITEM_INTERACTION_CLOSE_SELECTOR, release_pending_item};
use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::real::death_release::spirit_healer::{
    SPIRIT_HEALER_INTERACTION, accept_spirit_healer,
};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// `Enum.PlayerInteractionType.AlliedRaceDetailsGiver`. Sourced from
/// `globals/enum_data/game_system.rs` `PLAYER_INTERACTION_TYPE` (position 9
/// after `None=0`, `TradePartner=1`, ..., `Banker=8`).
const ALLIED_RACE_DETAILS_GIVER: i32 = 9;
#[cfg(feature = "client-wowforever")]
pub(crate) mod shard_transfer;
pub(crate) const TAXI_NODE_INTERACTION: i32 = 6;
/// `Enum.PlayerInteractionType.QuestGiver`.
#[cfg(not(feature = "client-wrath"))]
pub(crate) const QUEST_GIVER_INTERACTION: i32 = 4;
/// `Enum.PlayerInteractionType.MailInfo`.
pub(crate) const MAIL_INTERACTION: i32 = 17;
/// `Enum.PlayerInteractionType.GarrArchitect`.
#[cfg(feature = "garrison-host-inputs")]
pub(crate) const ARCHITECT_INTERACTION: i32 = 30;
/// `Enum.PlayerInteractionType.GarrTalent`.
#[cfg(feature = "garrison-host-inputs")]
pub(crate) const GARRISON_TALENT_INTERACTION: i32 = 35;
/// `Enum.PlayerInteractionType.CovenantSanctum`.
#[cfg(feature = "garrison-host-inputs")]
pub(crate) const COVENANT_SANCTUM_INTERACTION: i32 = 51;
/// `Enum.PlayerInteractionType.GarrRecruitment`.
#[cfg(feature = "garrison-host-inputs")]
pub(crate) const RECRUITER_INTERACTION: i32 = 34;
/// `Enum.PlayerInteractionType.ShipmentCrafter`.
#[cfg(feature = "garrison-host-inputs")]
pub(crate) const SHIPMENT_CRAFTER_INTERACTION: i32 = 33;
/// `Enum.PlayerInteractionType.None`.
const NO_INTERACTION: i32 = 0;
/// `Enum.PlayerInteractionType.BlackMarketAuctioneer`.
#[cfg(black_market_api)]
pub(crate) const BLACK_MARKET_INTERACTION: i32 = 27;
/// The mailbox opens with `MAIL_SHOW` before the manager event. VERIFIED for Mists (5.5.4.70631,
/// clean room request 114). INFERRED for Era and Anniversary: they load the same
/// `Shared/PlayerInteractionFrameManager.lua`.
pub(crate) const HAS_CLASSIC_MAIL_EVENTS: bool = matches!(
    ACTIVE,
    ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
);

pub(crate) fn register_c_player_interaction_manager_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_PlayerInteractionManager")?;
    table_set_rust_fn_static(state, ns, "ClearInteraction", clear_interaction)?;
    register_query_surface(state, ns)?;
    // VERIFIED (wowless lists): every client but Wrath has both functions.
    if ACTIVE != ClientProfile::Wrath {
        register_confirmation(state, ns)?;
    }
    #[cfg(feature = "client-wowforever")]
    shard_transfer::register(state, ns)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    {
        table_set_rust_fn_static(state, ns, "InteractUnit", interact_unit)?;
        table_set_rust_fn_static(state, ns, "ReopenInteraction", reopen_interaction)?;
    }
    Ok(())
}

fn register_query_surface(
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
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn reopen_interaction(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

// PlayerInteractionManagerDocumentation.lua:31; INFERRED local request for an eligible unit.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn interact_unit(state: &mut LuaState) -> LuaResult<u32> {
    let token = String::from_stack(state, 1)?;
    let exact = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    let loose = Option::<bool>::from_stack(state, 3)?.unwrap_or(true);
    let interaction = resolve_interaction(&*borrow_state(state)?, &token, exact, loose);
    let Some(unit) = interaction else {
        state.push(rilua::Val::Bool(false));
        return Ok(1);
    };
    borrow_state_mut(state)?.last_interacted_guid = Some(unit.guid);
    #[cfg(feature = "client-wowforever")]
    if unit.interaction.has_loot {
        super::c_loot::auto_loot_interaction(state)?;
    }
    state.push(rilua::Val::Bool(true));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn resolve_interaction(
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

fn register_confirmation(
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

fn clear_interaction(state: &mut LuaState) -> LuaResult<u32> {
    let Ok(interaction_type) = i32::from_stack(state, 1) else {
        return Ok(0);
    };
    clear_interaction_type(state, interaction_type)?;
    Ok(0)
}

pub(crate) fn clear_interaction_type(state: &mut LuaState, interaction_type: i32) -> LuaResult<()> {
    let was_active = borrow_state_mut(state)?
        .active_player_interactions
        .remove(&interaction_type);
    if was_active {
        if interaction_type == MAIL_INTERACTION {
            crate::lua_api::globals::mail_verbs::cancel_mail_work(state)?;
        }
        if interaction_type == ITEM_INTERACTION_CLOSE_SELECTOR {
            release_pending_item(state)?;
        }
        if let Some(event) = close_event_for_interaction(interaction_type) {
            fire_named_event_state(state, event, &[]);
        }
        if ACTIVE != ClientProfile::Wrath {
            fire_frame_hide(state, interaction_type);
            // The handlers of the close event and of the first hide still see the open market.
            #[cfg(black_market_api)]
            if interaction_type == BLACK_MARKET_INTERACTION {
                borrow_state_mut(state)?.black_market = Default::default();
            }
            if hides_the_tracked_interaction(interaction_type) {
                fire_frame_hide(state, NO_INTERACTION);
            }
        }
    }
    Ok(())
}

/// The closed interaction is the tracked one, so a second hide of type `None` follows. Mail: VERIFIED
/// for Retail and Mists (clean room 121), INFERRED for the others. Black market: clean room 359.
fn hides_the_tracked_interaction(interaction_type: i32) -> bool {
    #[cfg(black_market_api)]
    if interaction_type == BLACK_MARKET_INTERACTION {
        return true;
    }
    interaction_type == MAIL_INTERACTION
}

/// PlayerInteractionManagerDocumentation.lua:95-103 declares the type payload.
pub(crate) fn fire_frame_hide(state: &mut LuaState, interaction_type: i32) {
    fire_named_event_state(
        state,
        "PLAYER_INTERACTION_MANAGER_FRAME_HIDE",
        &[rilua::Val::Num(f64::from(interaction_type))],
    );
}

fn close_event_for_interaction(interaction_type: i32) -> Option<&'static str> {
    let has_taxi_panel = matches!(
        ACTIVE,
        ClientProfile::Retail
            | ClientProfile::Wrath
            | ClientProfile::Ptr
            | ClientProfile::WowForever
    );
    if has_taxi_panel && interaction_type == TAXI_NODE_INTERACTION {
        return Some("TAXIMAP_CLOSED");
    }
    match interaction_type {
        ALLIED_RACE_DETAILS_GIVER => Some("ALLIED_RACE_CLOSE"),
        // VERIFIED: only the Wrath `FrameXML/MailFrame.lua:30,79` listens to it. INFERRED:
        // the other clients never send it.
        MAIL_INTERACTION if ACTIVE == ClientProfile::Wrath => Some("MAIL_CLOSED"),
        #[cfg(black_market_api)]
        BLACK_MARKET_INTERACTION => Some("BLACK_MARKET_CLOSE"),
        #[cfg(feature = "garrison-host-inputs")]
        SHIPMENT_CRAFTER_INTERACTION => Some("SHIPMENT_CRAFTER_CLOSED"),
        #[cfg(feature = "garrison-host-inputs")]
        ARCHITECT_INTERACTION => Some("GARRISON_ARCHITECT_CLOSED"),
        // INFERRED: the original recruiter panels listen to it.
        #[cfg(feature = "garrison-host-inputs")]
        RECRUITER_INTERACTION => Some("GARRISON_RECRUITMENT_NPC_CLOSED"),
        // INFERRED: the original talent panel listens to it.
        #[cfg(feature = "garrison-host-inputs")]
        GARRISON_TALENT_INTERACTION => Some("GARRISON_TALENT_NPC_CLOSED"),
        _ => None,
    }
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
