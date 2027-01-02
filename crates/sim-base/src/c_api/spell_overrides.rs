//! The spell that replaces another spell now. One rule for the names, `C_Spell.GetOverrideSpell`,
//! `C_SpellBook.FindSpellOverrideByID`, the action slots and the spellbook. See
//! `docs/specs/spell-overrides.md`. Retail, PTR and Forever have talents and supplied overrides,
//! Mists has glyphs. The other clients have none.

#[cfg(modern_retail_api)]
use super::specialization_overrides::active_overrides;
use crate::lua_api::SimState;
#[cfg(modern_retail_api)]
use crate::lua_api::globals::missing_surface::traits;
use crate::lua_api::globals::spellbook_data::player_knows_spell;

/// VERIFIED (`C_Spell.GetOverrideSpell`): the tenth step gives the original spell.
#[cfg(modern_retail_api)]
const STEP_LIMIT: usize = 10;

/// The arguments of `C_Spell.GetOverrideSpell` after the spell.
#[cfg(modern_retail_api)]
pub struct OverrideQuery {
    /// The talents belong to the active specialization only; a supplied override to each one.
    pub is_active_spec: bool,
    pub only_known: bool,
    /// 0 for none.
    pub ignored: u32,
}

/// VERIFIED on Retail, PTR and Forever (clean room answer 364): the step repeats, because the
/// replacing spell can have a replacement too.
#[cfg(modern_retail_api)]
pub fn resolve(sim: &SimState, spell_id: u32, query: &OverrideQuery) -> u32 {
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
/// supplied one comes before a talent, a talent before the specialization, and the lowest node wins
/// between talents.
#[cfg(modern_retail_api)]
fn next_override(sim: &SimState, spell_id: u32, query: &OverrideQuery) -> Option<u32> {
    let is_allowed = |id: &u32| *id != query.ignored;
    let supplied = sim.supplied_spell_overrides.get(&spell_id).copied();
    supplied.filter(is_allowed).or_else(|| {
        if !query.is_active_spec {
            return None;
        }
        talent_override(sim, spell_id, query)
            .or_else(|| specialization_override(sim, spell_id, query))
    })
}

#[cfg(modern_retail_api)]
fn talent_override(sim: &SimState, spell_id: u32, query: &OverrideQuery) -> Option<u32> {
    if !traits::can_be_replaced(spell_id) {
        return None;
    }
    let found = traits::committed_overrides(sim)
        .filter(|found| found.base == spell_id && found.replacement != query.ignored)
        .min_by_key(|found| found.node_id)?;
    // Last, because it can read each known spell.
    let is_active = !query.only_known || player_knows_spell(sim, spell_id);
    is_active.then_some(found.replacement)
}

/// VERIFIED (answer 364): the base and the replacing spell must be known.
#[cfg(modern_retail_api)]
fn specialization_override(sim: &SimState, spell_id: u32, query: &OverrideQuery) -> Option<u32> {
    let replacement = active_overrides(sim)
        .find(|found| found.base == spell_id && found.replacement != query.ignored)?
        .replacement;
    let is_active = !query.only_known
        || [spell_id, replacement]
            .into_iter()
            .all(|id| player_knows_spell(sim, id));
    is_active.then_some(replacement)
}

/// The spell that replaces `spell_id` for the player now, else `spell_id`.
#[cfg(modern_retail_api)]
pub fn replacement(sim: &SimState, spell_id: u32) -> u32 {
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
pub fn replacement(sim: &SimState, spell_id: u32) -> u32 {
    let mut links = glyph_overrides(sim);
    links
        .find(|&(base, _)| base == spell_id && player_knows_spell(sim, base))
        .map_or(spell_id, |(_, replacement)| replacement)
}

/// The base and the replacing spell of each glyph in a socket.
#[cfg(not(modern_retail_api))]
pub fn glyph_overrides(sim: &SimState) -> impl Iterator<Item = (u32, u32)> {
    #[cfg(feature = "client-mists")]
    return sim.mists_glyphs.overrides();
    #[cfg(not(feature = "client-mists"))]
    {
        let _ = sim;
        std::iter::empty()
    }
}

/// The spell that `spell_id` overrides now. Of two supplied bases, the lower ID.
#[cfg(modern_retail_api)]
pub fn overridden_spell(sim: &SimState, spell_id: u32) -> Option<u32> {
    let supplied = sim.supplied_spell_overrides.iter();
    let base = supplied
        .filter(|&(_, &replacement)| replacement == spell_id)
        .map(|(&base, _)| base)
        .min();
    base.or_else(|| base_of_talent(sim, spell_id)).or_else(|| {
        active_overrides(sim)
            .find(|found| found.replacement == spell_id)
            .map(|found| found.base)
    })
}

#[cfg(modern_retail_api)]
fn base_of_talent(sim: &SimState, spell_id: u32) -> Option<u32> {
    if !traits::can_replace(spell_id) {
        return None;
    }
    traits::committed_overrides(sim)
        .filter(|found| found.replacement == spell_id)
        .min_by_key(|found| found.node_id)
        .map(|found| found.base)
}

#[cfg(not(modern_retail_api))]
pub fn overridden_spell(sim: &SimState, spell_id: u32) -> Option<u32> {
    let mut links = glyph_overrides(sim);
    links
        .find(|&(base, replacement)| replacement == spell_id && player_knows_spell(sim, base))
        .map(|(base, _)| base)
}

/// The spell of the one-button rotation.
pub const ASSISTED_COMBAT_SPELL: u32 = 1_229_376;

/// The spell that an action with `base` shows and casts. INFERRED from `ActionButton.lua:1880`, which reads the
/// slot again at a fixed rate: the one-button rotation gives the recommended spell.
pub fn action_spell(sim: &SimState, base: u32) -> u32 {
    let recommended = sim.assisted_combat.next_cast_spell_id;
    let base = match recommended {
        Some(spell) if base == ASSISTED_COMBAT_SPELL => spell,
        _ => base,
    };
    replacement(sim, base)
}

/// The spell of an action slot. The slot keeps the base spell; each reader gets its replacement
/// (VERIFIED on Retail, PTR and Forever, answer 364, and on Mists, answer 638).
pub fn slot_spell(sim: &SimState, slot: u32) -> Option<u32> {
    let base = sim.action_bars.get(&slot).copied()?;
    Some(action_spell(sim, base))
}
