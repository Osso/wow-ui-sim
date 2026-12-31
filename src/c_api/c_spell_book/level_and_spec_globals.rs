//! Old globals over the spell book: `GetCurrentLevelFeatures` and `GetSpecsForSpell`.
//! VERIFIED (clean-room 542) unless noted.

use super::supplemental::spells_learned_at;
use crate::c_api::c_spell::effective_player_spell;
use crate::c_api::number_argument::truncated_integer;
use crate::lua_api::globals::combat_verbs::known_macro_spell;
use crate::lua_api::globals::real::pet_spell_book::is_pet_book;
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::{borrow_state, create_string, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::spec_display_spells::spells_for_spec;
use crate::specializations::SPECS;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let globals = state.global;
    table_set_rust_fn_static(state, globals, "GetCurrentLevelFeatures", level_features)?;
    table_set_rust_fn_static(state, globals, "GetSpecsForSpell", specs_for_spell)
}

/// The usage text has the name of another function in the client too.
fn level_features(state: &mut LuaState) -> LuaResult<u32> {
    let level = coerce_number(state, stack_val(state, 1))
        .ok_or_else(|| runtime_error("Usage: GetCurrentLevelSpells(level)"))?;
    let level = u32::try_from(truncated_integer(level)?).unwrap_or(0);
    let ids = spells_learned_at(&*borrow_state(state)?, level);
    for &id in &ids {
        state.push(Val::Num(f64::from(id)));
    }
    Ok(ids.len() as u32)
}

/// `GetSpecsForSpell(slot, book)` or `GetSpecsForSpell(name [, subtext]) -> specName, ...`.
/// Forever has no spell rows of its specializations, so it gives no value there.
fn specs_for_spell(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = selected_spell(state)? else {
        return Ok(0);
    };
    let spell_id = effective_player_spell(&*borrow_state(state)?, spell_id);
    let has_spell = |spec_id| spells_for_spec(spec_id).any(|row| row.spell_id == spell_id);
    let mut count = 0;
    for spec in SPECS.iter().filter(|spec| has_spell(spec.id)) {
        let name = create_string(state, spec.name);
        state.push(name);
        count += 1;
    }
    Ok(count)
}

/// A number selects a slot only with a second argument; alone it is a name.
fn selected_spell(state: &LuaState) -> LuaResult<Option<u32>> {
    let first = stack_val(state, 1);
    let qualifier = text(state, stack_val(state, 2));
    if let (Some(slot), Some(_)) = (coerce_number(state, first), &qualifier) {
        return book_slot_spell(state, truncated_integer(slot)?);
    }
    let name = text(state, first)
        .ok_or_else(|| runtime_error("GetSpecsForSpell(): Invalid spell slot"))?;
    let ranked = qualifier.and_then(|rank| known_macro_spell(state, &format!("{name}({rank})")));
    Ok(ranked.or_else(|| known_macro_spell(state, &name)))
}

fn book_slot_spell(state: &LuaState, slot: i32) -> LuaResult<Option<u32>> {
    if !is_pet_book(state, 2) {
        return Ok(spellbook_data::player_slot(state, slot).map(|(_, entry, _)| entry.spell_id));
    }
    let Some(index) = usize::try_from(slot)
        .ok()
        .and_then(|slot| slot.checked_sub(1))
    else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    Ok(sim.pet.spells.get(index).map(|spell| spell.spell_id))
}

fn text(state: &LuaState, value: Val) -> Option<String> {
    matches!(value, Val::Str(_) | Val::Num(_))
        .then(|| val_to_string(state, value))
        .flatten()
}
