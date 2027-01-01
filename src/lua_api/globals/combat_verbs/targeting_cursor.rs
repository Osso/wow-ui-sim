//! The targeting cursor: a cast without a fitting unit or item waits for a click on one. The start, the events
//! and the cancel are VERIFIED on Retail, PTR, Forever and Mists where clean room answers 331 (B to D)
//! and 333 (B) say so, and INFERRED on Era and Anniversary; each other rule has its own label. UNKNOWN
//! on Wrath, which has no cursor here. See `docs/specs/spell-targeting-cursor.md`.

use super::{fail_cast, named_recipient, receive_sent_cast, refusal, reserve_cast_id, send_cast};
use crate::c_api::item_spell::spell_target_item_id;
use crate::c_api::target_spell::PendingTargetSpell;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::env::WowLuaEnv;
use crate::lua_api::game_data::{self, CastRequest, SpellTargetType, WithoutRecipient};
use crate::lua_api::globals::real::cursor_presentation;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::globals::targeting_verbs::unit_record;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::spellcast_events::fire_player_cast_event;
use crate::lua_bridge::{FromStack, stack_val};
use crate::spell_requirements::item_fits_spell;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};
use sim_input::TargetInfo;

pub(crate) const HAS_CURSOR: bool = !matches!(ACTIVE, ClientProfile::Wrath);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum TargetCheck {
    /// The spell can have the unit, or it needs none.
    Fits,
    NeedsCursor,
    NoTarget,
    BadTarget,
}

/// Only a spell with the enemy bit fails without a fitting unit; each other spell starts the cursor. A
/// token of the caller that has no unit fails for both. No mask has an item and a unit, so a spell for an item
/// does not read the unit.
pub(super) fn check_target(sim: &SimState, request: &CastRequest) -> TargetCheck {
    let spell_id = request.spell_id;
    let has_item = request.without_recipient == WithoutRecipient::HasItem;
    if HAS_CURSOR && waits_for_item(spell_id) && !has_item {
        return TargetCheck::NeedsCursor;
    }
    let reads_target = request.without_recipient == WithoutRecipient::UsesTarget;
    let target = unit_record(sim, "target");
    let unit = request.recipient.as_ref();
    let unit = unit.or(target.as_deref().filter(|_| reads_target));
    let fits = !game_data::spell_names_unit(spell_id)
        || unit.is_some_and(|unit| game_data::spell_can_have(spell_id, unit));
    let needs_enemy = game_data::spell_target_type(spell_id) == SpellTargetType::Harmful;
    let goes_on = !HAS_CURSOR && request.recipient.is_none() && !needs_enemy;
    if fits || goes_on {
        TargetCheck::Fits
    } else if request.without_recipient == WithoutRecipient::Fails {
        TargetCheck::NoTarget
    } else if HAS_CURSOR && !needs_enemy {
        TargetCheck::NeedsCursor
    } else if unit.is_none() && target.is_none() {
        TargetCheck::NoTarget
    } else {
        TargetCheck::BadTarget
    }
}

fn waits_for_item(spell_id: u32) -> bool {
    game_data::spell_takes_item(spell_id) || game_data::spell_takes_item_id(spell_id)
}

/// The error of a cast without a fitting unit. The two codes are VERIFIED, the texts INFERRED.
pub(crate) fn report_target_error(state: &mut LuaState, check: TargetCheck) -> LuaResult<()> {
    if !HAS_CURSOR {
        return Ok(());
    }
    let (code, text) = if check == TargetCheck::NoTarget {
        ("LE_GAME_ERR_GENERIC_NO_TARGET", "ERR_GENERIC_NO_TARGET")
    } else {
        ("LE_GAME_ERR_SPELL_FAILED_S", "SPELL_FAILED_BAD_TARGETS")
    };
    dispatch_named_game_error(state, code, text)
}

/// The end of a waiting cast: its picture goes, then `CURRENT_SPELL_CAST_CHANGED` comes at once, and one `ACTIONBAR_UPDATE_STATE` at the flush of the queue.
/// VERIFIED on Mists (clean room answer 333, B5), INFERRED on the other clients.
pub(super) fn fire_current_cast_changed(state: &mut LuaState, cancelled: bool) -> LuaResult<()> {
    if waiting_spell(state)?.is_none() {
        cursor_presentation::hide_targeting(state)?;
    }
    borrow_state_mut(state)?
        .events
        .push_unique("ACTIONBAR_UPDATE_STATE");
    fire_named_event_state(state, "CURRENT_SPELL_CAST_CHANGED", &[Val::Bool(cancelled)]);
    Ok(())
}

/// Whether the player casts the spell, or the spell waits for its unit.
pub(crate) fn is_current_spell(sim: &SimState, spell_id: u32) -> bool {
    let casting = sim.casting.as_ref().map(|cast| cast.spell_id);
    let waiting = sim.pending_target_spell.request();
    casting == Some(spell_id) || waiting.is_some_and(|waiting| waiting.spell_id == spell_id)
}

/// A new cast of the spell that is cast or that waits ends without an event if its cooldown or the
/// running cast is longer than the queue window. VERIFIED on Forever and Mists (clean room answer 335,
/// 1a), INFERRED on the other clients.
pub(super) fn keeps_same_spell(sim: &SimState, request: &CastRequest) -> bool {
    let remaining = refusal::remaining_cooldown(sim, request).max(refusal::remaining_cast(sim));
    is_current_spell(sim, request.spell_id) && !refusal::fits_queue(sim, remaining)
}

/// Keep the cast until the player gives it a unit. The caller cancels the one that waits.
pub(crate) fn start(state: &mut LuaState, request: &CastRequest) -> LuaResult<()> {
    wait_for_target(state, request, false)
}

/// The spell waits for a quest of the world map, not for a unit.
pub(crate) fn start_on_quest(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
    cancel(state)?;
    wait_for_target(state, &CastRequest::of_spell(spell_id), true)
}

fn wait_for_target(state: &mut LuaState, request: &CastRequest, on_quest: bool) -> LuaResult<()> {
    let waiting = CastRequest {
        recipient: None,
        ..request.clone()
    };
    let cast_id = reserve_cast_id(state)?;
    *borrow_state_mut(state)?.pending_target_spell =
        PendingTargetSpell::of_cast(cast_id, waiting, on_quest);
    cursor_presentation::show_targeting(state)?;
    fire_current_cast_changed(state, false)?;
    announce_heirloom_upgrade(state, request.spell_id, true);
    Ok(())
}

/// The heirloom journal turns to a page with an heirloom that takes the upgrade. INFERRED: the event comes with
/// each start and each end of the wait.
fn announce_heirloom_upgrade(state: &mut LuaState, spell_id: u32, is_pending: bool) {
    if game_data::spell_takes_item_id(spell_id) {
        fire_named_event_state(
            state,
            "HEIRLOOM_UPGRADE_TARGETING_CHANGED",
            &[Val::Bool(is_pending)],
        );
    }
}

/// Drop the cast that waits for a unit or an item. Returns whether one waited.
pub(crate) fn cancel(state: &mut LuaState) -> LuaResult<bool> {
    let Some((cast_id, request)) = take_waiting(state)? else {
        return Ok(false);
    };
    for event in [
        "UNIT_SPELLCAST_RETICLE_CLEAR",
        "UNIT_SPELLCAST_FAILED_QUIET",
    ] {
        fire_player_cast_event(state, event, cast_id, request.spell_id);
    }
    fire_current_cast_changed(state, true)?;
    announce_heirloom_upgrade(state, request.spell_id, false);
    #[cfg(feature = "client-mists")]
    if crate::c_api::mists_glyphs::is_glyph_spell(request.spell_id) {
        crate::c_api::mists_glyphs::announce_selection(state)?;
    }
    Ok(true)
}

fn take_waiting(state: &LuaState) -> LuaResult<Option<(u32, CastRequest)>> {
    let mut sim = borrow_state_mut(state)?;
    Ok(std::mem::take(&mut sim.pending_target_spell).into_cast())
}

pub(crate) fn waiting_spell(state: &LuaState) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    Ok(sim.pending_target_spell.request().map(|cast| cast.spell_id))
}

/// The player clicks in the world. Without a unit under the pointer the cast waits on.
pub(crate) fn click_world(state: &mut LuaState) -> LuaResult<()> {
    let Some(spell_id) = waiting_spell(state)? else {
        return Ok(());
    };
    match named_recipient(state, spell_id, "mouseover")? {
        Some(unit) => give_unit(state, spell_id, unit),
        None => Ok(()),
    }
}

/// Give the unit to the waiting cast. A unit of the wrong kind changes nothing, and one that is out of
/// range ends the cast (VERIFIED on Mists and Retail, clean room answer 333, B1; INFERRED on the other
/// clients). The cooldown, the power and combat are not checked again (VERIFIED on Mists, B3, and for the
/// cooldown on Forever, answer 335, 2).
fn give_unit(state: &mut LuaState, spell_id: u32, unit: TargetInfo) -> LuaResult<()> {
    if !game_data::spell_can_have(spell_id, &unit) {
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

/// The waiting cast has its target now. A quest is no unit, so its cast has no recipient.
pub(crate) fn cast_waiting(state: &mut LuaState, recipient: Option<TargetInfo>) -> LuaResult<()> {
    let Some((cast_id, mut request)) = take_waiting(state)? else {
        return Ok(());
    };
    request.recipient = recipient;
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
        return Err(runtime_error(usage));
    };
    take_item(state, item_id)?;
    Ok(0)
}

/// `SpellCanTargetItem()`: whether the waiting spell takes an item of the player.
pub(super) fn spell_can_target_item(state: &mut LuaState) -> LuaResult<u32> {
    let takes = waiting_spell(state)?.is_some_and(game_data::spell_takes_item);
    state.push(Val::Bool(takes));
    Ok(1)
}

/// `SpellCanTargetItemID()`: whether the waiting spell takes the ID of an item.
pub(super) fn spell_can_target_item_id(state: &mut LuaState) -> LuaResult<u32> {
    let takes = waiting_spell(state)?.is_some_and(game_data::spell_takes_item_id);
    state.push(Val::Bool(takes));
    Ok(1)
}

/// The waiting glyph spell goes into a socket: an instant cast without a unit (INFERRED).
#[cfg(feature = "client-mists")]
pub(crate) fn finish_in_socket(state: &mut LuaState) -> LuaResult<()> {
    let Some((cast_id, request)) = take_waiting(state)? else {
        return Ok(());
    };
    send_cast(state, cast_id, &request)?;
    fire_current_cast_changed(state, false)?;
    fire_player_cast_event(state, "UNIT_SPELLCAST_SUCCEEDED", cast_id, request.spell_id);
    Ok(())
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

/// `SpellIsTargeting()`. An order of the pet that waits for a click is no spell.
pub(super) fn spell_is_targeting(state: &mut LuaState) -> LuaResult<u32> {
    let waits = waiting_spell(state)?.is_some();
    state.push(Val::Bool(waits));
    Ok(1)
}

/// `SpellStopTargeting()`: whether a cast waited. On Forever, Back and Escape also end the pending
/// order of the pet with it.
pub(super) fn spell_stop_targeting(state: &mut LuaState) -> LuaResult<u32> {
    if !HAS_CURSOR {
        return Ok(0);
    }
    let stopped_order =
        ACTIVE == ClientProfile::WowForever && crate::c_api::pet_orders::cancel_move_to(state)?;
    let stopped_cast = cancel(state)?;
    state.push(Val::Bool(stopped_order || stopped_cast));
    Ok(1)
}

impl WowLuaEnv {
    /// The right button goes down on the world: the cast that waits for a unit is cancelled. VERIFIED
    /// on Retail, PTR, Forever and Mists (clean room answer 333, B9), INFERRED on Era and Anniversary.
    pub fn press_right_on_world(&self) -> crate::Result<()> {
        cancel(self.rilua_mut().state_mut())?;
        Ok(())
    }
}
