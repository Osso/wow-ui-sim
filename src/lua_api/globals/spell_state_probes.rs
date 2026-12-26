//! Spell-state probe globals backed by `SimState`.
//!
//! Migrates 10 entries off `GLOBAL_FALSE_STUBS`:
//!
//! - `IsCurrentSpell(id)`                 — current cast matches id
//! - `IsCurrentAction(slot)`              — action_bars[slot] matches
//!                                            the current cast
//! - `IsSpellKnown(id, isPet)`, `IsSpellKnownOrOverridesKnown(id, isPet)`
//!                                          — Wrath only: the known set, or the pet
//!                                            spellbook. The other clients have them from
//!                                            the stock Blizzard_DeprecatedSpellBook
//! - `IsSpellInRange(idOrName, unit)`     — unit in range AND spell known
//! - `IsItemInRange(itemId, unit)`        — unit in range (sim has no
//!                                            per-item range data)
//! - `IsUsableSpell(id)`                  — the shared rule of `action_usability`
//! - `IsHarmfulSpell(id)`                 — harmful_spells.contains(id)
//! - `IsHelpfulSpell(id)`                 — helpful_spells.contains(id)
//! - `HasPetSpells()`                     — the pet spellbook

use crate::c_api::item_spell::c_item_is_item_in_range;
use crate::c_api::item_spell::helpers::unit_is_reachable;
use crate::lua_api::SimState;
use crate::lua_api::globals::real::pet_spell_book::has_pet_spells;
use crate::lua_api::globals::spellbook_data::player_knows_spell;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn stack_u32(state: &LuaState, index: i32) -> Option<u32> {
    match stack_val(state, index) {
        Val::Num(n) if n >= 0.0 => Some(n as u32),
        _ => None,
    }
}

/// `IsCurrentSpell(spellId)` — true when the active cast's spell_id
/// matches. Nil cast slot returns false.
fn is_current_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_u32(state, 1) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let match_cast = borrow_state(state)?
        .casting
        .as_ref()
        .is_some_and(|c| c.spell_id == id);
    state.push(Val::Bool(match_cast));
    Ok(1)
}

/// `IsCurrentAction(slot)` — true when the action bar slot's spell id
/// matches the active cast.
fn is_current_action(state: &mut LuaState) -> LuaResult<u32> {
    let Some(slot) = stack_u32(state, 1) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let match_cast = {
        let st = borrow_state(state)?;
        st.casting
            .as_ref()
            .zip(st.action_bars.get(&slot).copied())
            .is_some_and(|(cast, bar_spell)| cast.spell_id == bar_spell)
    };
    state.push(Val::Bool(match_cast));
    Ok(1)
}

/// `IsSpellKnown(spellId, isPet)` — the known set, or a row of the pet spellbook.
#[cfg(feature = "client-wrath")]
fn is_spell_known(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_u32(state, 1) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let is_pet = !matches!(stack_val(state, 2), Val::Nil | Val::Bool(false));
    let known = {
        let st = borrow_state(state)?;
        if is_pet {
            st.pet.spell(id).is_some()
        } else {
            player_knows_spell(&st, id)
        }
    };
    state.push(Val::Bool(known));
    Ok(1)
}

/// `IsSpellKnownOrOverridesKnown(spellId, isPet)` — alias of `IsSpellKnown`.
#[cfg(feature = "client-wrath")]
fn is_spell_known_or_overrides(state: &mut LuaState) -> LuaResult<u32> {
    is_spell_known(state)
}

/// Legacy range: 1/0/nil observed in WoW 3.3.5a; name and nil policy
/// for these profiles is user-approved, not native evidence. Mists returns nothing for a name
/// that names no known spell with a book slot (answer 276 E).
fn is_spell_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let book_form =
        matches!(stack_val(state, 1), Val::Num(_)) && matches!(stack_val(state, 3), Val::Str(_));
    let unit_index = if book_form { 3 } else { 2 };
    let unit = Option::<String>::from_stack(state, unit_index)?.unwrap_or_default();
    let st = borrow_state(state)?;
    let id = range_spell_id(state, &st, book_form)?;
    let by_name = matches!(stack_val(state, 1), Val::Str(_));
    if by_name && id.is_none() && crate::client_profile::ACTIVE.has_only_known_spell_names() {
        return Ok(0);
    }
    let valid_unit = crate::lua_api::globals::group_queries::unit_exists_in_state(&st, &unit)
        && unit_is_reachable(&st, &unit);
    let result = id
        .filter(|_| valid_unit)
        .map(|_| unit_is_reachable(&st, &unit));
    drop(st);
    state.push(result.map_or(Val::Nil, |value| Val::Num(if value { 1.0 } else { 0.0 })));
    Ok(1)
}

fn range_spell_id(state: &LuaState, sim: &SimState, book_form: bool) -> LuaResult<Option<u32>> {
    let catalogue = super::spellbook_data::player_catalogue(sim);
    if book_form {
        let book = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
        if book != "spell" {
            return Ok(None);
        }
        return Ok(stack_u32(state, 1).and_then(|slot| {
            super::spellbook_data::slot_at(catalogue, slot as i32)
                .map(|(_, entry, _)| entry.spell_id)
        }));
    }
    if matches!(stack_val(state, 1), Val::Str(_)) {
        let name = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
        let ranked = super::combat_verbs::known_rank_by_name(state, &name)
            .filter(|&id| crate::c_api::action_usability::has_slot_for_range(sim, id));
        return Ok(ranked.or_else(|| find_known_range_spell(sim, &name)));
    }
    Ok(stack_u32(state, 1).filter(|id| player_knows_spell(sim, *id)))
}

fn find_known_range_spell(sim: &SimState, name: &str) -> Option<u32> {
    if crate::client_profile::ACTIVE.has_only_known_spell_names() {
        return None;
    }
    sim.known_spells
        .iter()
        .copied()
        .find(|id| {
            crate::spell_lookup::get_spell(*id)
                .is_some_and(|spell| spell.name.eq_ignore_ascii_case(name))
        })
        .or_else(|| {
            let catalogue = super::spellbook_data::player_catalogue(sim);
            super::spellbook_data::find_catalogue_spell(catalogue, name)
                .filter(|id| player_knows_spell(sim, *id))
        })
}

/// `IsUsableSpell(spellId)` → `(isUsable, insufficientPower)`.
#[cfg(not(feature = "retail-12-0-0"))]
fn is_usable_spell(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::action_usability::{ActionUsability, push_usability, spell_usability};
    let ranked = super::combat_verbs::known_rank_argument(state, 1);
    let usability = match ranked.or_else(|| stack_u32(state, 1)) {
        Some(id) => spell_usability(&*borrow_state(state)?, id),
        None => ActionUsability::Unusable,
    };
    Ok(push_usability(state, usability))
}

/// `IsHarmfulSpell(spellId)` — `harmful_spells` set membership.
fn is_harmful_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_u32(state, 1) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let harmful = {
        let st = borrow_state(state)?;
        is_harmful_spell_id(&st, id)
    };
    state.push(Val::Bool(harmful));
    Ok(1)
}

fn is_harmful_spell_id(st: &SimState, spell_id: u32) -> bool {
    st.harmful_spells.contains(&spell_id)
}

/// `IsHelpfulSpell(spellId)` — `helpful_spells` set membership.
fn is_helpful_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(id) = stack_u32(state, 1) else {
        state.push(Val::Bool(false));
        return Ok(1);
    };
    let helpful = {
        let st = borrow_state(state)?;
        is_helpful_spell_id(&st, id)
    };
    state.push(Val::Bool(helpful));
    Ok(1)
}

fn is_helpful_spell_id(st: &SimState, spell_id: u32) -> bool {
    st.helpful_spells.contains(&spell_id)
}

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "IsCurrentSpell", is_current_spell)?;
    LuaApiMut::register_function(lua, "IsCurrentAction", is_current_action)?;
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(lua, "IsSpellKnown", is_spell_known)?;
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(
        lua,
        "IsSpellKnownOrOverridesKnown",
        is_spell_known_or_overrides,
    )?;
    LuaApiMut::register_function(lua, "IsSpellInRange", is_spell_in_range)?;
    if crate::client_profile::ACTIVE.has_legacy_item_globals() {
        LuaApiMut::register_function(lua, "IsItemInRange", c_item_is_item_in_range)?;
    }
    #[cfg(not(feature = "retail-12-0-0"))]
    LuaApiMut::register_function(lua, "IsUsableSpell", is_usable_spell)?;
    LuaApiMut::register_function(lua, "IsHarmfulSpell", is_harmful_spell)?;
    LuaApiMut::register_function(lua, "IsHelpfulSpell", is_helpful_spell)?;
    LuaApiMut::register_function(lua, "HasPetSpells", has_pet_spells)?;
    Ok(())
}
