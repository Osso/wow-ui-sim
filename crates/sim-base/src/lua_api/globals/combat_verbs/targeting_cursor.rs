//! The targeting cursor: a cast without a fitting unit or item waits for a click on one. The start, the events
//! and the cancel are VERIFIED on Retail, PTR, Forever and Mists where clean room answers 331 (B to D)
//! and 333 (B) say so, and INFERRED on Era and Anniversary; each other rule has its own label. UNKNOWN
//! on Wrath, which has no cursor here. See `docs/specs/spell-targeting-cursor.md`.

use super::refusal;
use super::reserve_cast_id;
#[cfg(feature = "client-mists")]
use super::send_cast;
use crate::c_api::target_spell::PendingTargetSpell;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::game_data::{self, CastRequest, SpellTargetType, WithoutRecipient};
use crate::lua_api::globals::real::cursor_presentation;
use crate::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use crate::lua_api::globals::targeting_verbs::unit_record;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::spellcast_events::fire_player_cast_event;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;

pub const HAS_CURSOR: bool = !matches!(ACTIVE, ClientProfile::Wrath);

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TargetCheck {
    /// The spell can have the unit, or it needs none.
    Fits,
    NeedsCursor,
    NoTarget,
    BadTarget,
}

/// Only a spell with the enemy bit fails without a fitting unit; each other spell starts the cursor. A
/// token of the caller that has no unit fails for both. No mask has an item and a unit, so a spell for an item
/// does not read the unit.
pub fn check_target(sim: &SimState, request: &CastRequest) -> TargetCheck {
    let spell_id = request.spell_id;
    let has_item = request.without_recipient == WithoutRecipient::HasItem;
    let has_place = request.without_recipient == WithoutRecipient::HasPlace;
    if HAS_CURSOR && waits_for_item(spell_id) && !has_item
        || HAS_CURSOR && game_data::spell_takes_place(spell_id) && !has_place
        || waits_for_garrison(spell_id)
    {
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

pub fn waits_for_item(spell_id: u32) -> bool {
    game_data::spell_takes_item(spell_id) || game_data::spell_takes_item_id(spell_id)
}

/// Whether the spell waits for a follower or a mission of the garrison. No click in the world gives it one.
#[cfg(feature = "garrison-host-inputs")]
pub fn waits_for_garrison(spell_id: u32) -> bool {
    crate::c_api::garrison_catalogue::target_spell(spell_id).is_some()
}

#[cfg(not(feature = "garrison-host-inputs"))]
pub fn waits_for_garrison(_spell_id: u32) -> bool {
    false
}

/// The error of a cast without a fitting unit. The two codes are VERIFIED, the texts INFERRED.
pub fn report_target_error(state: &mut LuaState, check: TargetCheck) -> LuaResult<()> {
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
pub fn fire_current_cast_changed(state: &mut LuaState, cancelled: bool) -> LuaResult<()> {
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
pub fn is_current_spell(sim: &SimState, spell_id: u32) -> bool {
    let casting = sim.casting.as_ref().map(|cast| cast.spell_id);
    let waiting = sim.pending_target_spell.request();
    casting == Some(spell_id) || waiting.is_some_and(|waiting| waiting.spell_id == spell_id)
}

/// A new cast of the spell that is cast or that waits ends without an event if its cooldown or the
/// running cast is longer than the queue window. VERIFIED on Forever and Mists (clean room answer 335,
/// 1a), INFERRED on the other clients.
pub fn keeps_same_spell(sim: &SimState, request: &CastRequest) -> bool {
    let remaining = refusal::remaining_cooldown(sim, request).max(refusal::remaining_cast(sim));
    is_current_spell(sim, request.spell_id) && !refusal::fits_queue(sim, remaining)
}

/// Keep the cast until the player gives it a unit. The caller cancels the one that waits.
pub fn start(state: &mut LuaState, request: &CastRequest) -> LuaResult<()> {
    wait_for_target(state, request, false)
}

/// The spell waits for a quest of the world map, not for a unit.
pub fn start_on_quest(state: &mut LuaState, spell_id: u32) -> LuaResult<()> {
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
    // VERIFIED on Mists (answer 333, B7), INFERRED on the other clients.
    if game_data::spell_takes_place(request.spell_id) {
        fire_player_cast_event(
            state,
            "UNIT_SPELLCAST_RETICLE_TARGET",
            cast_id,
            request.spell_id,
        );
    }
    announce_heirloom_upgrade(state, request.spell_id, true);
    Ok(())
}

/// The heirloom journal turns to a page with an heirloom that takes the upgrade. INFERRED: the event comes with
/// each start and each end of the wait.
pub fn announce_heirloom_upgrade(state: &mut LuaState, spell_id: u32, is_pending: bool) {
    if game_data::spell_takes_item_id(spell_id) {
        fire_named_event_state(
            state,
            "HEIRLOOM_UPGRADE_TARGETING_CHANGED",
            &[Val::Bool(is_pending)],
        );
    }
}

/// Drop the cast that waits for a unit or an item. Returns whether one waited.
pub fn cancel(state: &mut LuaState) -> LuaResult<bool> {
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

pub fn take_waiting(state: &LuaState) -> LuaResult<Option<(u32, CastRequest)>> {
    let mut sim = borrow_state_mut(state)?;
    Ok(std::mem::take(&mut sim.pending_target_spell).into_cast())
}

/// While a spell waits for a place on the ground, frames get no press, no release, no click and no `OnEnter`.
/// VERIFIED on Retail and Forever (clean room answer 718, A), INFERRED on the other clients.
pub fn blocks_frame_mouse(sim: &SimState) -> bool {
    let waiting = sim.pending_target_spell.request();
    waiting.is_some_and(|waiting| game_data::spell_takes_place(waiting.spell_id))
}

pub fn waiting_spell(state: &LuaState) -> LuaResult<Option<u32>> {
    let sim = borrow_state(state)?;
    Ok(sim.pending_target_spell.request().map(|cast| cast.spell_id))
}

/// The waiting glyph spell goes into a socket: an instant cast without a unit (INFERRED).
#[cfg(feature = "client-mists")]
pub fn finish_in_socket(state: &mut LuaState) -> LuaResult<()> {
    let Some((cast_id, request)) = take_waiting(state)? else {
        return Ok(());
    };
    send_cast(state, cast_id, &request)?;
    fire_current_cast_changed(state, false)?;
    fire_player_cast_event(state, "UNIT_SPELLCAST_SUCCEEDED", cast_id, request.spell_id);
    Ok(())
}
