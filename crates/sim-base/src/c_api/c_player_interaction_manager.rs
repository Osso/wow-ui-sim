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
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::script_helpers::fire_named_event_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// `Enum.PlayerInteractionType.AlliedRaceDetailsGiver`. Sourced from
/// `globals/enum_data/game_system.rs` `PLAYER_INTERACTION_TYPE` (position 9
/// after `None=0`, `TradePartner=1`, ..., `Banker=8`).
pub const ALLIED_RACE_DETAILS_GIVER: i32 = 9;
#[cfg(ptr_forever_api)]
pub mod shard_transfer;
pub const TAXI_NODE_INTERACTION: i32 = 6;
/// `Enum.PlayerInteractionType.QuestGiver`.
#[cfg(not(feature = "client-wrath"))]
pub const QUEST_GIVER_INTERACTION: i32 = 4;
/// `Enum.PlayerInteractionType.MailInfo`.
pub const MAIL_INTERACTION: i32 = 17;
/// `Enum.PlayerInteractionType.GarrArchitect`.
#[cfg(feature = "garrison-host-inputs")]
pub const ARCHITECT_INTERACTION: i32 = 30;
/// `Enum.PlayerInteractionType.GarrTalent`.
#[cfg(feature = "garrison-host-inputs")]
pub const GARRISON_TALENT_INTERACTION: i32 = 35;
/// `Enum.PlayerInteractionType.CovenantSanctum`.
#[cfg(feature = "garrison-host-inputs")]
pub const COVENANT_SANCTUM_INTERACTION: i32 = 51;
/// `Enum.PlayerInteractionType.GarrRecruitment`.
#[cfg(feature = "garrison-host-inputs")]
pub const RECRUITER_INTERACTION: i32 = 34;
/// `Enum.PlayerInteractionType.ShipmentCrafter`.
#[cfg(feature = "garrison-host-inputs")]
pub const SHIPMENT_CRAFTER_INTERACTION: i32 = 33;
/// `Enum.PlayerInteractionType.None`.
const NO_INTERACTION: i32 = 0;
/// `Enum.PlayerInteractionType.BlackMarketAuctioneer`.
#[cfg(black_market_api)]
pub const BLACK_MARKET_INTERACTION: i32 = 27;

pub fn clear_interaction_type(state: &mut LuaState, interaction_type: i32) -> LuaResult<()> {
    let was_active = borrow_state_mut(state)?.end_interaction(interaction_type);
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
pub fn fire_frame_hide(state: &mut LuaState, interaction_type: i32) {
    fire_named_event_state(
        state,
        "PLAYER_INTERACTION_MANAGER_FRAME_HIDE",
        &[rilua::Val::Num(f64::from(interaction_type))],
    );
}

fn close_event_for_interaction(interaction_type: i32) -> Option<&'static str> {
    match interaction_type {
        TAXI_NODE_INTERACTION => Some("TAXIMAP_CLOSED"),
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
