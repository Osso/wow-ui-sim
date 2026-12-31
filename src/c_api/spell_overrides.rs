//! The spell that replaces another spell now. One rule for the names, `C_Spell.GetOverrideSpell`,
//! `C_SpellBook.FindSpellOverrideByID`, the action slots and the spellbook. See
//! `docs/specs/spell-overrides.md`. Retail, PTR and Forever have talents and supplied overrides,
//! Mists has glyphs. The other clients have none.

use crate::lua_api::SimState;
#[cfg(modern_retail_api)]
use crate::lua_api::globals::missing_surface::traits;
use crate::lua_api::globals::{
    spellbook_data::player_knows_spell, state_backed_queries::dispatch_event_now,
};
#[cfg(not(modern_retail_api))]
use crate::lua_api::methods::borrow_state;
use rilua::{LuaResult, Val, vm::state::LuaState};
use std::collections::BTreeMap;

/// VERIFIED (`C_Spell.GetOverrideSpell`): the tenth step gives the original spell.
#[cfg(modern_retail_api)]
const STEP_LIMIT: usize = 10;

/// The arguments of `C_Spell.GetOverrideSpell` after the spell.
#[cfg(modern_retail_api)]
pub(crate) struct OverrideQuery {
    /// The talents belong to the active specialization only; a supplied override to each one.
    pub is_active_spec: bool,
    pub only_known: bool,
    /// 0 for none.
    pub ignored: u32,
}

/// VERIFIED on Retail, PTR and Forever (clean room answer 364): the step repeats, because the
/// replacing spell can have a replacement too.
#[cfg(modern_retail_api)]
pub(crate) fn resolve(sim: &SimState, spell_id: u32, query: &OverrideQuery) -> u32 {
    let mut current = spell_id;
    for _ in 1..STEP_LIMIT {
        match next_override(sim, current, query) {
            Some(next) => current = next,
            None => return current,
        }
    }
    spell_id
}

/// A supplied override stands for one of an aura, which needs no known spell. The override of a
/// talent needs a known base and a known replacing spell (VERIFIED, answer 364). INFERRED: the
/// committed talent makes the replacing spell known, so only the base is tested. CHOSEN: the
/// supplied one comes before a talent, and the lowest node wins between talents.
#[cfg(modern_retail_api)]
fn next_override(sim: &SimState, spell_id: u32, query: &OverrideQuery) -> Option<u32> {
    let is_allowed = |id: &u32| *id != query.ignored;
    let supplied = sim.supplied_spell_overrides.get(&spell_id).copied();
    supplied.filter(is_allowed).or_else(|| {
        if !query.is_active_spec || !traits::can_be_replaced(spell_id) {
            return None;
        }
        let found = traits::committed_overrides(sim)
            .filter(|found| found.base == spell_id && is_allowed(&found.replacement))
            .min_by_key(|found| found.node_id)?;
        // Last, because it can read each known spell.
        let is_active = !query.only_known || player_knows_spell(sim, spell_id);
        is_active.then_some(found.replacement)
    })
}

/// The spell that replaces `spell_id` for the player now, else `spell_id`.
#[cfg(modern_retail_api)]
pub(crate) fn replacement(sim: &SimState, spell_id: u32) -> u32 {
    let query = OverrideQuery {
        is_active_spec: true,
        only_known: true,
        ignored: 0,
    };
    resolve(sim, spell_id, &query)
}

/// VERIFIED on Mists (clean room answer 638): the base is a spell of the player; he need not know
/// the replacing one.
#[cfg(not(modern_retail_api))]
pub(crate) fn replacement(sim: &SimState, spell_id: u32) -> u32 {
    let mut links = glyph_overrides(sim);
    links
        .find(|&(base, _)| base == spell_id && player_knows_spell(sim, base))
        .map_or(spell_id, |(_, replacement)| replacement)
}

/// The base and the replacing spell of each glyph in a socket.
#[cfg(not(modern_retail_api))]
fn glyph_overrides(sim: &SimState) -> impl Iterator<Item = (u32, u32)> {
    #[cfg(feature = "client-mists")]
    return sim.mists_glyphs.overrides();
    #[cfg(not(feature = "client-mists"))]
    {
        let _ = sim;
        std::iter::empty()
    }
}

/// Whether `spell_id` replaces a spell that the player knows.
pub(crate) fn is_replacement(sim: &SimState, spell_id: u32) -> bool {
    base_spells(sim, spell_id)
        .into_iter()
        .any(|base| player_knows_spell(sim, base) && replacement(sim, base) == spell_id)
}

/// The spell that `spell_id` overrides now. Of two supplied bases, the lower ID.
#[cfg(modern_retail_api)]
pub(crate) fn overridden_spell(sim: &SimState, spell_id: u32) -> Option<u32> {
    let supplied = sim.supplied_spell_overrides.iter();
    let base = supplied
        .filter(|&(_, &replacement)| replacement == spell_id)
        .map(|(&base, _)| base)
        .min();
    base.or_else(|| {
        if !traits::can_replace(spell_id) {
            return None;
        }
        traits::committed_overrides(sim)
            .filter(|found| found.replacement == spell_id)
            .min_by_key(|found| found.node_id)
            .map(|found| found.base)
    })
}

#[cfg(not(modern_retail_api))]
pub(crate) fn overridden_spell(sim: &SimState, spell_id: u32) -> Option<u32> {
    let mut links = glyph_overrides(sim);
    links
        .find(|&(base, replacement)| replacement == spell_id && player_knows_spell(sim, base))
        .map(|(base, _)| base)
}

/// Each spell that a source of this client can replace now.
#[cfg(modern_retail_api)]
fn override_bases(sim: &SimState) -> impl Iterator<Item = u32> {
    let supplied = sim.supplied_spell_overrides.keys().copied();
    supplied.chain(traits::committed_overrides(sim).map(|found| found.base))
}

#[cfg(not(modern_retail_api))]
fn override_bases(sim: &SimState) -> impl Iterator<Item = u32> {
    glyph_overrides(sim).map(|(base, _)| base)
}

/// The spells below an override, from the nearest to the last base. Supplied links can form a
/// ring; each spell comes once.
pub(crate) fn base_spells(sim: &SimState, spell_id: u32) -> Vec<u32> {
    let mut steps = vec![spell_id];
    let mut current = spell_id;
    while let Some(base) = overridden_spell(sim, current) {
        if steps.contains(&base) {
            break;
        }
        steps.push(base);
        current = base;
    }
    steps.split_off(1)
}

/// The bases whose replacement is another one than at the last call, each with the new one.
pub(crate) fn take_changes(sim: &mut SimState) -> BTreeMap<u32, Option<u32>> {
    let current: BTreeMap<u32, u32> = override_bases(sim)
        .map(|base| (base, replacement(sim, base)))
        .filter(|(base, replacement)| base != replacement)
        .collect();
    let previous = std::mem::replace(&mut sim.announced_spell_overrides, current);
    let current = &sim.announced_spell_overrides;
    let bases = previous.keys().chain(current.keys());
    bases
        .filter(|&base| previous.get(base) != current.get(base))
        .map(|&base| (base, current.get(&base).copied()))
        .collect()
}

/// VERIFIED (answers 547 and 638): the icon queue drains before the queue of `SPELLS_CHANGED`.
/// INFERRED: an override change always sends `SPELLS_CHANGED`, the event on which the stock
/// spellbook reads its rows.
pub(crate) fn announce(
    state: &mut LuaState,
    changes: &BTreeMap<u32, Option<u32>>,
) -> LuaResult<()> {
    if changes.is_empty() {
        return Ok(());
    }
    announce_first(state, changes)?;
    for &base in changes.keys() {
        dispatch_event_now(state, "SPELL_UPDATE_ICON", &[number(base)])?;
    }
    dispatch_event_now(state, "SPELLS_CHANGED", &[])
}

fn number(value: u32) -> Val {
    Val::Num(f64::from(value))
}

/// VERIFIED on Retail, PTR and Forever (answer 547): the cooldown viewer event comes at the change.
#[cfg(modern_retail_api)]
fn announce_first(state: &mut LuaState, changes: &BTreeMap<u32, Option<u32>>) -> LuaResult<()> {
    for (&base, &replacement) in changes {
        let payload = [number(base), replacement.map_or(Val::Nil, number)];
        dispatch_event_now(state, "COOLDOWN_VIEWER_SPELL_OVERRIDE_UPDATED", &payload)?;
    }
    Ok(())
}

/// VERIFIED on Mists (answer 638): the slots with a changed spell come first; the cooldown queue,
/// which only such a slot fills, drains before that of the icons.
#[cfg(not(modern_retail_api))]
fn announce_first(state: &mut LuaState, changes: &BTreeMap<u32, Option<u32>>) -> LuaResult<()> {
    let mut slots: Vec<u32> = {
        let sim = borrow_state(state)?;
        let has_change = |&(_, spell): &(&u32, &u32)| changes.contains_key(spell);
        let changed = sim.action_bars.iter().filter(has_change);
        changed.map(|(&slot, _)| slot).collect()
    };
    if slots.is_empty() {
        return Ok(());
    }
    slots.sort_unstable();
    for slot in slots {
        dispatch_event_now(state, "ACTIONBAR_SLOT_CHANGED", &[number(slot)])?;
    }
    dispatch_event_now(state, "ACTIONBAR_UPDATE_COOLDOWN", &[])
}

/// The spell of an action slot. The slot keeps the base spell; each reader gets its replacement
/// (VERIFIED on Retail, PTR and Forever, answer 364, and on Mists, answer 638).
pub(crate) fn slot_spell(sim: &SimState, slot: u32) -> Option<u32> {
    let base = sim.action_bars.get(&slot).copied()?;
    Some(replacement(sim, base))
}
