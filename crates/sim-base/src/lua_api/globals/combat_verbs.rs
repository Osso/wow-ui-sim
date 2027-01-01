//! Combat / cast verbs that mutate `SimState.casting`.
//!
//! Migrates action/cast globals off `GLOBAL_NIL_STUBS` onto the existing cast
//! pipeline so the simulator can exercise spell-in-flight UI:
//!
//! - `AttackTarget()`         — starts an "Auto Attack" cast marker
//! - `StopAttack()`           — clears the Auto Attack marker
//! - `CastSpell(id [, unit])`         — legacy signature, forwards to CastSpellByID
//! - `CastSpell(slot, bookType)`      — legacy spellbook signature
//! - `CastSpellByID(id [, unit])`     — starts/executes the spell
//! - `CastSpellByName(name [, unit])` — resolves and starts/executes the spell
//! - `SpellTargetUnit(unit)`, `SpellCanTargetUnit(unit)`, `SpellIsTargeting()`,
//!   `SpellStopTargeting()` — the cast that waits for a unit (`targeting_cursor`)
//! - `SpellStopCasting()`     — clears the active cast marker and reports
//!   whether anything was interrupted
//! - `SpellCancelQueuedSpell()` — drops the cast that waits for its cooldown or the running cast
//! - `SpellCanTargetItem()`, `SpellCanTargetItemID()` — whether the waiting cast takes an item
//! - `UseAction(slot [, unit])` — cast/execute the spell in an action bar slot
//! - `ActionButtonDown(id)` / `ActionButtonUp(id)` — main bar key dispatch
//! - `MultiActionButtonDown(barName, id)` / `MultiActionButtonUp(...)` —
//!   multi-bar key dispatch into the bar's `actionButtons` table
//! - `ExtraActionButtonKey(id, isDown)` — extra action bar key dispatch
//! - `TryUseActionButton(button, checkingFromDown)` — fires the action bound
//!   to a button during a key down, mirroring SecureActionButton_OnClick
//!
//! Registered from `register_tail_globals` in `register.rs` — runs after
//! `missing_surface` so the real Rust bodies overwrite any pre-existing
//! stub_nil entries that slipped through the stubs pass.

#[cfg(not(collections_api))]
#[cfg(not(modern_retail_api))]
use crate::c_api::action_macros::find_mount_spell;
use crate::lua_api::SimState;
use crate::lua_api::game_data;
use crate::lua_api::game_data::CastRequest;
use crate::lua_api::game_data::WithoutRecipient;
use crate::lua_api::globals::targeting_verbs::unit_record;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_input::TargetInfo;
use std::borrow::Cow;
pub mod refusal;
pub mod targeting_cursor;

pub fn reserve_cast_id(state: &LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    let cast_id = sim.next_cast_id;
    sim.next_cast_id = cast_id.wrapping_add(1);
    Ok(cast_id)
}

/// The spell that a macro names: only a spell that the player knows (clean room answers 241
/// section 4 and 243 section 4), also of a collected mount (answer 248). One leading `!` is not
/// part of the name.
pub fn known_macro_spell(state: &LuaState, text: &str) -> Option<u32> {
    #[cfg(modern_retail_api)]
    return crate::c_api::action_macros::find_known_spell(state, text);
    #[cfg(not(modern_retail_api))]
    castable_spell_by_name(state, text.strip_prefix('!').unwrap_or(text))
}

/// The known spell of `Name` or `Name(subtext)`.
#[cfg(not(modern_retail_api))]
pub fn known_spell_by_name(state: &LuaState, name: &str) -> Option<u32> {
    #[cfg(feature = "client-wrath")]
    return super::real::wrath_spell_slots::spell_id_for_text(state, name);
    #[cfg(classic_client_api)]
    return super::real::known_spell_names::known_spell_for_text(state, name);
}

pub fn target_of<'a>(sim: &'a SimState, request: &'a CastRequest) -> Option<Cow<'a, TargetInfo>> {
    let reads_target = request.without_recipient == WithoutRecipient::UsesTarget;
    let target = || current_target_for(sim, request.spell_id).filter(|_| reads_target);
    let recipient = request.recipient.as_ref().map(Cow::Borrowed);
    recipient.or_else(target)
}

/// Publish the request to the server. All events of the cast carry `cast_id`.
pub fn send_cast(state: &mut LuaState, cast_id: u32, request: &CastRequest) -> LuaResult<()> {
    let target_name = target_of(&*borrow_state(state)?, request).map(|unit| unit.name.clone());
    crate::lua_api::spellcast_events::fire_player_cast_sent(
        state,
        cast_id,
        request.spell_id,
        target_name.as_deref(),
    );
    Ok(())
}

/// The current target if it is a valid target of the spell. A cast on Wrath goes on with a dead friend
/// (UNKNOWN there), so only the reaction counts.
fn current_target_for(sim: &SimState, spell_id: u32) -> Option<Cow<'_, TargetInfo>> {
    let is_valid = if targeting_cursor::HAS_CURSOR {
        game_data::spell_can_have
    } else {
        game_data::spell_has_reaction
    };
    unit_record(sim, "target").filter(|unit| is_valid(spell_id, unit))
}

/// The spell that `CastSpellByName` casts. VERIFIED (Retail, answers 248 section 4 and 303): the
/// lookup of the macros, so only a known spell, also of a mount, and no recipe. INFERRED: PTR and
/// Forever do the same, and the other clients find a collected mount too.
pub fn castable_spell_by_name(state: &LuaState, name: &str) -> Option<u32> {
    #[cfg(modern_retail_api)]
    return known_macro_spell(state, name);
    #[cfg(not(modern_retail_api))]
    {
        let known = known_spell_by_name(state, name);
        #[cfg(not(collections_api))]
        let known = known.or_else(|| find_mount_spell(&*borrow_state(state).ok()?, name));
        known
    }
}
