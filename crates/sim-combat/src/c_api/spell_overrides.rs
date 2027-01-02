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
#[cfg(modern_retail_api)]
use sim_base::c_api::specialization_overrides::active_overrides;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::spell_overrides::OverrideQuery;
#[cfg(not(modern_retail_api))]
use sim_base::c_api::spell_overrides::glyph_overrides;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::spell_overrides::overridden_spell;
#[cfg(not(modern_retail_api))]
pub(crate) use sim_base::c_api::spell_overrides::overridden_spell;
#[cfg(modern_retail_api)]
pub(crate) use sim_base::c_api::spell_overrides::replacement;
#[cfg(not(modern_retail_api))]
pub(crate) use sim_base::c_api::spell_overrides::replacement;
#[cfg(modern_retail_api)]
#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    not(feature = "client-wrath")
))]
pub(crate) use sim_base::c_api::spell_overrides::resolve;
pub(crate) use sim_base::c_api::spell_overrides::slot_spell;
use std::collections::BTreeMap;

/// Whether `spell_id` replaces a spell that the player knows.
pub(crate) fn is_replacement(sim: &SimState, spell_id: u32) -> bool {
    base_spells(sim, spell_id)
        .into_iter()
        .any(|base| player_knows_spell(sim, base) && replacement(sim, base) == spell_id)
}

/// Each spell that a source of this client can replace now.
#[cfg(modern_retail_api)]
fn override_bases(sim: &SimState) -> impl Iterator<Item = u32> {
    let supplied = sim.supplied_spell_overrides.keys().copied();
    supplied
        .chain(traits::committed_overrides(sim).map(|found| found.base))
        .chain(active_overrides(sim).map(|found| found.base))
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
