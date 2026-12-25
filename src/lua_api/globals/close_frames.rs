//! Frame-close verbs that clear per-kind `SimState.*_open` flags and send the
//! matching `*_CLOSED` event.
//!
//! | Function            | SimState flag           | Event                 |
//! |---------------------|-------------------------|-----------------------|
//! | CloseBankFrame      | bank_frame_open         | BANKFRAME_CLOSED      |
//! | CloseGuildBankFrame | guild_bank_frame_open   | GUILDBANKFRAME_CLOSED |
//! | CloseMerchant       | merchant_frame_open     | MERCHANT_CLOSED       |
//! | CloseTabardCreation | tabard_frame_open       | see the function      |
//! | CloseTrainerFrame   | trainer_frame_open      | TRAINER_CLOSED        |
//! | CloseSocketInfo     | socket_frame_open       | SOCKET_INFO_CLOSE     |
//! | CloseLoot           | loot_frame_open         | LOOT_CLOSED           |
//! | CloseGuildRegistrar | guild_registrar_open    | PETITION_CLOSED       |
//! `ClosePetStables` is a classic-only wrapper for the `C_StableInfo` model.
//!
//! `CloseMail` is handled by `mail_verbs.rs` since it belongs to the mail
//! pipeline.
//!
//! Guild bank, merchant, tabard and loot windows are opened by the model, so their
//! event is sent at the call and only when the window was open. A close handler
//! that calls the verb again therefore sends nothing.
//!
//! INFERRED: nothing in the model sets the trainer, socket, registrar or pet
//! stable flags, or the bank flag on the modern clients, so each of those calls
//! queues one event. The classic bank is modelled (`real::classic_bank`), and on
//! Wrath `real::wrath_item_socketing` replaces `CloseSocketInfo`.
//!
//! Registered from `register_tail_globals` after `missing_surface`.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::client_events;
use crate::lua_api::methods::borrow_state_mut;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

macro_rules! define_close_verb {
    ($fn_name:ident, $field:ident, $event:literal) => {
        fn $fn_name(state: &mut LuaState) -> LuaResult<u32> {
            let was_open = std::mem::take(&mut borrow_state_mut(state)?.$field);
            if was_open {
                client_events::signal(state, $event, &[])?;
            }
            Ok(0)
        }
    };
}

macro_rules! define_queued_close_verb {
    ($fn_name:ident, $field:ident, $event:literal) => {
        fn $fn_name(state: &mut LuaState) -> LuaResult<u32> {
            let mut sim = borrow_state_mut(state)?;
            sim.$field = false;
            sim.events.push_simple($event);
            Ok(0)
        }
    };
}

define_queued_close_verb!(close_modern_bank_frame, bank_frame_open, "BANKFRAME_CLOSED");

/// The classic bank opens in the model, so its close verb acts at the call.
fn close_bank_frame(state: &mut LuaState) -> LuaResult<u32> {
    if crate::lua_api::state::classic_bag_layout::layout().is_some() {
        return super::real::classic_bank::close_bank_frame(state);
    }
    close_modern_bank_frame(state)
}
define_close_verb!(
    close_guild_bank_frame,
    guild_bank_frame_open,
    "GUILDBANKFRAME_CLOSED"
);

/// VERIFIED (answer 130, Retail and Mists): listeners of `MERCHANT_CLOSED` run before the
/// repair mode ends. INFERRED for the other clients.
fn close_merchant(state: &mut LuaState) -> LuaResult<u32> {
    let was_open = std::mem::take(&mut borrow_state_mut(state)?.merchant_frame_open);
    if !was_open {
        return Ok(0);
    }
    client_events::signal(state, "MERCHANT_CLOSED", &[])?;
    super::real::cursor_presentation::hide_repair_cursor(state)
}

define_queued_close_verb!(close_trainer_frame, trainer_frame_open, "TRAINER_CLOSED");
define_queued_close_verb!(close_socket_info, socket_frame_open, "SOCKET_INFO_CLOSE");
define_queued_close_verb!(
    close_guild_registrar,
    guild_registrar_open,
    "PETITION_CLOSED"
);

/// Returns the `Enum.PlayerInteractionType` of the vendor that closes.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn end_tabard_selection(sim: &mut SimState) -> i32 {
    sim.tabard_vendor.reset_selection();
    sim.tabard_vendor.interaction_type()
}

/// These clients have no tabard vendor model. INFERRED: the vendor is `GuildTabardVendor`.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn end_tabard_selection(_sim: &mut SimState) -> i32 {
    14
}

/// VERIFIED for Retail, Forever, PTR and Mists: a call without an open frame does nothing, and a
/// real close sends one interaction hide event with the open type. INFERRED for Era and
/// Anniversary: their vendor `Shared/PlayerInteractionFrameManager.lua` closes the frame from
/// that event. INFERRED for Wrath: it sends `CLOSE_TABARD_FRAME`, which its `FrameXML` reads.
fn close_tabard_creation(state: &mut LuaState) -> LuaResult<u32> {
    let interaction = {
        let mut sim = borrow_state_mut(state)?;
        // The client clears this state after the event. Here the vendor `OnHide` calls this
        // function from the event, and that call must not send a second one.
        if !std::mem::take(&mut sim.tabard_frame_open) {
            return Ok(0);
        }
        end_tabard_selection(&mut sim)
    };
    if ACTIVE == ClientProfile::Wrath {
        client_events::signal(state, "CLOSE_TABARD_FRAME", &[])?;
        return Ok(0);
    }
    client_events::signal_rooted(
        state,
        "PLAYER_INTERACTION_MANAGER_FRAME_HIDE",
        &[Val::Num(f64::from(interaction))],
    )?;
    Ok(0)
}

fn close_loot(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let claimed = std::mem::take(&mut sim.loot_claimed_slots);
    let mut index = 0;
    sim.loot_slots.retain(|_| {
        let keep = !claimed.contains(&index);
        index += 1;
        keep
    });
    let was_open = std::mem::take(&mut sim.loot_frame_open);
    drop(sim);
    if was_open {
        client_events::signal(state, "LOOT_CLOSED", &[])?;
    }
    Ok(0)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "CloseBankFrame", close_bank_frame)?;
    LuaApiMut::register_function(lua, "CloseGuildBankFrame", close_guild_bank_frame)?;
    LuaApiMut::register_function(lua, "CloseMerchant", close_merchant)?;
    LuaApiMut::register_function(lua, "CloseTabardCreation", close_tabard_creation)?;
    LuaApiMut::register_function(lua, "CloseTrainerFrame", close_trainer_frame)?;
    if crate::client_profile::ACTIVE.has_legacy_item_globals() {
        LuaApiMut::register_function(lua, "CloseSocketInfo", close_socket_info)?;
    }
    LuaApiMut::register_function(lua, "CloseLoot", close_loot)?;
    LuaApiMut::register_function(lua, "CloseGuildRegistrar", close_guild_registrar)?;
    #[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
    LuaApiMut::register_function(
        lua,
        "ClosePetStables",
        crate::c_api::c_stable_info::close_pet_stables,
    )?;
    Ok(())
}
