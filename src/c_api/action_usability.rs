//! Usability of the spell, spellbook and action queries.
//! See `docs/specs/spell-usability.md`.

use crate::c_api::action_macros::is_collected_mount_spell;
use crate::c_api::action_slot::{self, ACTION_SLOT_COUNT, read_action_slot};
use crate::c_api::helpers::set_table_array;
use crate::c_api::spell_affordability::lacks_power;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table, table_set_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Host-supplied classification used by action-button presentation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ActionUsability {
    #[default]
    Usable,
    InsufficientPower,
    Unusable,
}

/// Spell queries: the client must have the spell, the player need not know it (VERIFIED on Retail
/// and Mists, clean room answer 299).
pub(crate) fn spell_usability(sim: &SimState, spell_id: u32) -> ActionUsability {
    classify_spell(sim, spell_id, crate::spell_lookup::spell_exists(spell_id))
}

/// Action slots and spell book items: an unknown spell without a known replacement is unusable
/// before the power check. The membership gate of actions is VERIFIED, the result INFERRED.
pub(crate) fn member_spell_usability(sim: &SimState, spell_id: u32) -> ActionUsability {
    classify_spell(sim, spell_id, is_member(sim, spell_id))
}

/// A supplied classification replaces the rule. Else eligibility comes first and then power. A
/// running cooldown does not change the result.
fn classify_spell(sim: &SimState, spell_id: u32, admitted: bool) -> ActionUsability {
    if let Some(&supplied) = sim.spell_action_usability.get(&spell_id) {
        return supplied;
    }
    if !admitted || lacks_reagent(sim, spell_id) || sim.blocking_form(spell_id).is_some() {
        return ActionUsability::Unusable;
    }
    if lacks_power(sim, spell_id) {
        ActionUsability::InsufficientPower
    } else {
        ActionUsability::Usable
    }
}

/// The player or the pet has the spell, or the player has the spell that replaces it.
fn is_member(sim: &SimState, spell_id: u32) -> bool {
    knows(sim, spell_id) || knows(sim, replacement(sim, spell_id))
}

/// Whether `CastSpellByID` tries the cast: only for an item of a book, so not for a mount, a
/// recipe or an override. A refused spell gives no event and no error. Known gap: the scenario
/// spells, which the simulator does not have.
pub(crate) fn may_cast_by_id(sim: &SimState, spell_id: u32) -> bool {
    !ACTIVE.separates_known_and_book_spells()
        || crate::c_api::c_spell_book::is_castable_by_id(sim, spell_id)
}

/// Whether a spell slot in `UseAction` tries the cast: for a known spell, also one without a book
/// item, and for the spell that replaces a known one. A refused spell gives no event and no error.
pub(crate) fn may_cast_from_slot(sim: &SimState, spell_id: u32) -> bool {
    !ACTIVE.separates_known_and_book_spells()
        || is_member(sim, spell_id)
        || is_replacement(sim, spell_id)
}

/// The range query by name of Mists needs a book slot, which a mount does not have.
pub(crate) fn has_slot_for_range(sim: &SimState, spell_id: u32) -> bool {
    ACTIVE != ClientProfile::Mists || crate::c_api::c_spell_book::is_castable_by_id(sim, spell_id)
}

fn knows(sim: &SimState, spell_id: u32) -> bool {
    let pet_knows = || {
        sim.pet
            .spells
            .iter()
            .any(|spell| spell.spell_id == spell_id)
    };
    player_knows_spell(sim, spell_id) || is_collected_mount_spell(sim, spell_id) || pet_knows()
}

/// The spell that replaces `spell_id` now, else `spell_id`.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn replacement(sim: &SimState, spell_id: u32) -> u32 {
    crate::c_api::c_spell::effective_player_spell(sim, spell_id)
}

/// Whether `spell_id` replaces a spell that the player knows.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn is_replacement(sim: &SimState, spell_id: u32) -> bool {
    crate::c_api::c_spell::replaces_known_spell(sim, spell_id)
}

/// These clients have no spell replacement input in the simulator.
#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub(crate) fn replacement(_sim: &SimState, spell_id: u32) -> u32 {
    spell_id
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
pub(crate) fn is_replacement(_sim: &SimState, _spell_id: u32) -> bool {
    false
}

#[cfg(modern_retail_api)]
fn lacks_reagent(sim: &SimState, spell_id: u32) -> bool {
    crate::c_api::c_spell_counts::lacks_reagent(sim, spell_id)
}

/// These clients have no reagent input in the simulator.
#[cfg(not(modern_retail_api))]
fn lacks_reagent(_sim: &SimState, _spell_id: u32) -> bool {
    false
}

/// Returns `(isUsable, insufficientPower)` to Lua.
pub(crate) fn push_usability(state: &mut LuaState, usability: ActionUsability) -> u32 {
    state.push(Val::Bool(usability == ActionUsability::Usable));
    state.push(Val::Bool(usability == ActionUsability::InsufficientPower));
    2
}

fn classify_action(sim: &SimState, slot: u32) -> ActionUsability {
    if let Some(&spell_id) = sim.action_bars.get(&slot) {
        return member_spell_usability(sim, spell_id);
    }
    if sim.action_outfits.contains_key(&slot)
        || sim.action_macros.contains_key(&slot)
        || sim.action_collections.contains_key(&slot)
    {
        return ActionUsability::Usable;
    }
    ActionUsability::Unusable
}

pub(crate) fn is_usable_action(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = read_action_slot(state, &action_slot::USABLE)? else {
        return Ok(0);
    };
    let classification = classify_action(&*borrow_state(state)?, slot);
    Ok(push_usability(state, classification))
}

/// What the usability events report (answer 186). `cached` holds the result of each slot at
/// the last refresh. A slot that no refresh has read counts as unusable (INFERRED).
#[derive(Debug, Default)]
pub struct UsabilityWatch {
    dirty: bool,
    cached: Vec<ActionUsability>,
}

impl UsabilityWatch {
    /// Call after a change that can change a result. Many calls make one refresh.
    pub(crate) fn mark_dirty(&mut self) {
        self.dirty = true;
    }
}

/// Run at each event processing of the simulator. Without a mark it does no work.
pub(crate) fn refresh_usability(state: &mut LuaState) -> LuaResult<()> {
    let changed = {
        let mut sim = borrow_state_mut(state)?;
        if !std::mem::take(&mut sim.usability_watch.dirty) {
            return Ok(());
        }
        scan_slots(&mut sim)
    };
    announce_usability(state, &changed)
}

fn scan_slots(sim: &mut SimState) -> Vec<(u32, ActionUsability)> {
    let mut cached = std::mem::take(&mut sim.usability_watch.cached);
    cached.resize(ACTION_SLOT_COUNT as usize, ActionUsability::Unusable);
    let mut changed = Vec::new();
    for (slot, cached) in (1..).zip(&mut cached) {
        let current = classify_action(sim, slot);
        if *cached != current {
            *cached = current;
            changed.push((slot, current));
        }
    }
    sim.usability_watch.cached = cached;
    changed
}

/// The changed slots go first. The two events without payload follow, each once.
/// `SPELL_UPDATE_USABLE` also follows a refresh that changed no slot.
/// `UPDATE_SHAPESHIFT_USABLE` is not sent: the simulator computes no shapeshift usability.
fn announce_usability(state: &mut LuaState, changed: &[(u32, ActionUsability)]) -> LuaResult<()> {
    // Of these three events, the Wrath vendor UI registers the action bar event only (INFERRED).
    let wrath = ACTIVE == ClientProfile::Wrath;
    if !changed.is_empty() {
        if !wrath {
            send_changed_slots(state, changed)?;
        }
        dispatch_event_now(state, "ACTIONBAR_UPDATE_USABLE", &[])?;
    }
    if !wrath {
        dispatch_event_now(state, "SPELL_UPDATE_USABLE", &[])?;
    }
    Ok(())
}

/// `ACTION_USABLE_CHANGED` with one array of `{slot, usable, noMana}`.
fn send_changed_slots(state: &mut LuaState, changed: &[(u32, ActionUsability)]) -> LuaResult<()> {
    let saved_top = state.top;
    let payload = create_table(state);
    state.push(payload);
    for (index, &(slot, usability)) in (1..).zip(changed) {
        let entry = create_table(state);
        set_table_array(state, payload, index, entry);
        let usable = Val::Bool(usability == ActionUsability::Usable);
        let no_mana = Val::Bool(usability == ActionUsability::InsufficientPower);
        table_set_static(state, entry, "slot", Val::Num(slot.into()));
        table_set_static(state, entry, "usable", usable);
        table_set_static(state, entry, "noMana", no_mana);
    }
    let result = dispatch_event_now(state, "ACTION_USABLE_CHANGED", &[payload]);
    state.top = saved_top;
    result
}
