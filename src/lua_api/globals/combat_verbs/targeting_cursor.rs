//! The targeting cursor: a cast without a fitting unit or item waits for a click on one. The start, the events
//! and the cancel are VERIFIED on Retail, PTR, Forever and Mists where clean room answers 331 (B to D)
//! and 333 (B) say so, and INFERRED on Era and Anniversary; each other rule has its own label. UNKNOWN
//! on Wrath, which has no cursor here. See `docs/specs/spell-targeting-cursor.md`.

use super::fail_cast;
use super::named_recipient;
use super::receive_sent_cast;
use super::refusal;
use super::send_cast;
use crate::c_api::item_spell::spell_target_item_id;
use crate::lua_api::env::WowLuaEnv;
use crate::lua_api::game_data::{self, WithoutRecipient};
use crate::lua_api::globals::real::cursor_presentation;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, stack_val};
use crate::spell_requirements::item_fits_spell;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub(crate) use sim_base::lua_api::globals::combat_verbs::targeting_cursor::HAS_CURSOR;
pub(crate) use sim_base::lua_api::globals::combat_verbs::targeting_cursor::TargetCheck;
use sim_base::lua_api::globals::combat_verbs::targeting_cursor::announce_heirloom_upgrade;
use sim_base::lua_api::globals::combat_verbs::targeting_cursor::blocks_frame_mouse;
pub(crate) use sim_base::lua_api::globals::combat_verbs::targeting_cursor::cancel;
pub(super) use sim_base::lua_api::globals::combat_verbs::targeting_cursor::fire_current_cast_changed;
pub(crate) use sim_base::lua_api::globals::combat_verbs::targeting_cursor::report_target_error;
use sim_base::lua_api::globals::combat_verbs::targeting_cursor::take_waiting;
pub(crate) use sim_base::lua_api::globals::combat_verbs::targeting_cursor::waiting_spell;
use sim_base::lua_api::globals::combat_verbs::targeting_cursor::waits_for_garrison;
use sim_base::lua_api::globals::combat_verbs::targeting_cursor::waits_for_item;
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;
pub(super) use sim_frames::lua_api::globals::combat_verbs::targeting_cursor::spell_can_target_item;
pub(super) use sim_frames::lua_api::globals::combat_verbs::targeting_cursor::spell_can_target_item_id;
pub(super) use sim_frames::lua_api::globals::combat_verbs::targeting_cursor::spell_is_targeting;
pub(super) use sim_frames::lua_api::globals::combat_verbs::targeting_cursor::spell_stop_targeting;
use sim_input::TargetInfo;

/// The player clicks in the world, which gives a place. A spell for a unit waits on without a unit under the
/// pointer.
pub(crate) fn click_world(state: &mut LuaState) -> LuaResult<()> {
    let Some(spell_id) = waiting_spell(state)? else {
        return Ok(());
    };
    if game_data::spell_takes_place(spell_id) {
        return cast_waiting(state, None);
    }
    match named_recipient(state, spell_id, "mouseover")? {
        Some(unit) => give_unit(state, spell_id, unit),
        None => Ok(()),
    }
}

pub(crate) fn press_world(state: &mut LuaState) -> LuaResult<()> {
    crate::c_api::pet_orders::begin_screen_click(state)
}

pub(crate) fn release_world(state: &mut LuaState) -> LuaResult<()> {
    crate::c_api::pet_orders::confirm_screen_click(state)?;
    click_world(state)
}

/// Give the unit to the waiting cast. A unit of the wrong kind changes nothing, and one that is out of
/// range ends the cast (VERIFIED on Mists and Retail, clean room answer 333, B1; INFERRED on the other
/// clients). The cooldown, the power and combat are not checked again (VERIFIED on Mists, B3, and for the
/// cooldown on Forever, answer 335, 2).
fn give_unit(state: &mut LuaState, spell_id: u32, unit: TargetInfo) -> LuaResult<()> {
    if waits_for_garrison(spell_id) || !game_data::spell_can_have(spell_id, &unit) {
        return Ok(());
    }
    // A glyph waits for a socket (`finish_in_socket`).
    #[cfg(feature = "client-mists")]
    if crate::c_api::mists_glyphs::is_glyph_spell(spell_id) {
        return Ok(());
    }
    if refusal::is_out_of_range(&*borrow_state(state)?, spell_id, &unit) {
        return fail_out_of_range(state);
    }
    cast_waiting(state, Some(unit))
}

/// The waiting cast has its target now. A quest and a place are no unit, so their cast has no recipient.
pub(crate) fn cast_waiting(state: &mut LuaState, recipient: Option<TargetInfo>) -> LuaResult<()> {
    let Some((cast_id, mut request)) = take_waiting(state)? else {
        return Ok(());
    };
    request.recipient = recipient;
    if game_data::spell_takes_place(request.spell_id) {
        request.without_recipient = WithoutRecipient::HasPlace;
    }
    cursor_presentation::hide_targeting(state)?;
    // VERIFIED on Mists (B7): the cursor, the send, then the change. INFERRED: the start of the cast is the answer
    // of the server, so it comes after both.
    send_cast(state, cast_id, &request)?;
    fire_current_cast_changed(state, false)?;
    announce_heirloom_upgrade(state, request.spell_id, false);
    receive_sent_cast(state, cast_id, request)
}

/// The click on an item goes to the waiting spell if that takes an item. Returns whether it does; then the click
/// does nothing else. INFERRED: an item of the wrong kind keeps the cast waiting, as a wrong unit does.
pub(crate) fn take_item(state: &mut LuaState, item_id: Option<u32>) -> LuaResult<bool> {
    let Some(spell_id) = waiting_spell(state)?.filter(|&spell_id| waits_for_item(spell_id)) else {
        return Ok(false);
    };
    let Some(item_id) = item_id else {
        return Ok(true);
    };
    if game_data::spell_takes_item_id(spell_id) {
        crate::c_api::c_heirloom::upgrades::upgrade_from_pending(state, item_id)?;
    } else if item_fits_spell(&*borrow_state(state)?, spell_id, item_id) {
        cast_waiting(state, None)?;
    }
    Ok(true)
}

/// `SpellTargetItem(item)`. Without a spell that waits for its target, the client does not look at the argument. An item that the player
/// does not have changes nothing. INFERRED: a spell that waits for a unit keeps waiting.
pub(super) fn spell_target_item(state: &mut LuaState) -> LuaResult<u32> {
    if waiting_spell(state)?.is_none() {
        return Ok(0);
    }
    let Some(item_id) = spell_target_item_id(state, stack_val(state, 1))? else {
        let usage = r#"Usage: SpellTargetItem(itemID|"name"|"itemlink")"#;
        return Err(plain_usage_error(state, usage));
    };
    take_item(state, item_id)?;
    Ok(0)
}

/// INFERRED: the text of the error and its number, that of the other spell errors.
fn fail_out_of_range(state: &mut LuaState) -> LuaResult<()> {
    let Some((cast_id, request)) = take_waiting(state)? else {
        return Ok(());
    };
    dispatch_named_game_error(
        state,
        "LE_GAME_ERR_SPELL_FAILED_S",
        "SPELL_FAILED_OUT_OF_RANGE",
    )?;
    fail_cast(state, cast_id, request.spell_id, "UNIT_SPELLCAST_FAILED")
}

/// `SpellTargetUnit(unit)`. A token without a unit ends the cast as out of range (VERIFIED on Mists and
/// Retail, clean room answer 333, B1; INFERRED on the other clients).
pub(super) fn spell_target_unit(state: &mut LuaState) -> LuaResult<u32> {
    let token = Option::<String>::from_stack(state, 1)?;
    let (Some(token), Some(spell_id)) = (token, waiting_spell(state)?) else {
        return Ok(0);
    };
    match named_recipient(state, spell_id, &token)? {
        Some(unit) => give_unit(state, spell_id, unit)?,
        None => fail_out_of_range(state)?,
    }
    Ok(0)
}

/// `C_Spell.PlaceTargetingSpellAtCursor()`. INFERRED: the same as a click in the world.
#[cfg(ptr_forever_api)]
pub(crate) fn place_at_cursor(state: &mut LuaState) -> LuaResult<u32> {
    click_world(state)?;
    Ok(0)
}

/// `SpellCanTargetUnit(unit)`: the kind of the unit, without its range. VERIFIED on Mists (clean room
/// answer 333, B8), INFERRED on the other clients.
pub(super) fn spell_can_target_unit(state: &mut LuaState) -> LuaResult<u32> {
    let token = Option::<String>::from_stack(state, 1)?;
    let fits = match (token, waiting_spell(state)?) {
        (Some(token), Some(spell_id)) => named_recipient(state, spell_id, &token)?
            .is_some_and(|unit| game_data::spell_can_have(spell_id, &unit)),
        _ => false,
    };
    state.push(Val::Bool(fits));
    Ok(1)
}

impl WowLuaEnv {
    /// The right button goes down on the world: the cast that waits for a unit is cancelled. VERIFIED
    /// on Retail, PTR, Forever and Mists (clean room answer 333, B9), INFERRED on Era and Anniversary.
    pub fn press_right_on_world(&self) -> crate::Result<()> {
        cancel(self.rilua_mut().state_mut())?;
        Ok(())
    }

    /// The left button goes down or up on the world, as in the stock action `CAMERAORSELECTORMOVE`.
    pub fn click_left_on_world(&self, down: bool) -> crate::Result<()> {
        let mut lua = self.rilua_mut();
        if down {
            press_world(lua.state_mut())?;
        } else {
            release_world(lua.state_mut())?;
        }
        Ok(())
    }

    /// Whether the frames under the pointer get no mouse scripts, because a spell waits for a place.
    pub fn frames_ignore_mouse(&self) -> bool {
        blocks_frame_mouse(&self.state().borrow())
    }
}
