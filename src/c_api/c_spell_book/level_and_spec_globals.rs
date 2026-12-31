//! Old globals over the spell book. VERIFIED (clean-room 542) unless noted:
//! `GetCurrentLevelFeatures` and `GetSpecsForSpell`. Clean-room 651e: `GetSpecializationSpells` and
//! `IsSpellClassOrSpec`.

use super::supplemental::spells_learned_at;
use crate::c_api::c_spell::spell_level_learned;
use crate::c_api::helpers::usage_number;
use crate::c_api::number_argument::truncated_integer;
use crate::c_api::spell_overrides::replacement;
use crate::lua_api::game_data::class_info_by_index;
use crate::lua_api::globals::combat_verbs::known_macro_spell;
use crate::lua_api::globals::real::pet_spell_book::is_pet_book;
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::globals::spellbook_data;
use crate::lua_api::methods::{borrow_state, create_string, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::spec_display_spells::spells_for_spec;
use crate::specializations::{SPECS, specs_for_class};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let globals = state.global;
    table_set_rust_fn_static(state, globals, "GetCurrentLevelFeatures", level_features)?;
    table_set_rust_fn_static(state, globals, "GetSpecsForSpell", specs_for_spell)?;
    table_set_rust_fn_static(
        state,
        globals,
        "GetSpecializationSpells",
        specialization_spells,
    )?;
    table_set_rust_fn_static(state, globals, "IsSpellClassOrSpec", spell_class_or_spec)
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
    let Some(spell_id) = selected_spell(state, "GetSpecsForSpell")? else {
        return Ok(0);
    };
    let spell_id = replacement(&*borrow_state(state)?, spell_id);
    let has_spell = |spec_id| spells_for_spec(spec_id).any(|row| row.spell_id == spell_id);
    let mut count = 0;
    for spec in SPECS.iter().filter(|spec| has_spell(spec.id)) {
        let name = create_string(state, spec.name);
        state.push(name);
        count += 1;
    }
    Ok(count)
}

/// `GetSpecializationSpells(specIndex [, isInspect, isPet]) -> spellID, level, ...`.
fn specialization_spells(state: &mut LuaState) -> LuaResult<u32> {
    let usage = "Usage: GetSpecializationSpells(specIndex [, isInspect] [, isPet])";
    let index = truncated_integer(usage_number(state, 1, usage)?)?;
    let pairs: Vec<(u32, f64)> = {
        let sim = borrow_state(state)?;
        let mut specs = specs_for_class(sim.player.class_index as u32);
        let row = usize::try_from(index)
            .ok()
            .and_then(|row| row.checked_sub(1));
        let spec = row.and_then(|row| specs.nth(row));
        let rows = spec.into_iter().flat_map(|spec| spells_for_spec(spec.id));
        rows.map(|row| (row.spell_id, spell_level_learned(&sim, row.spell_id)))
            .collect()
    };
    for &(spell_id, level) in &pairs {
        state.push(Val::Num(f64::from(spell_id)));
        state.push(Val::Num(level));
    }
    Ok(2 * pairs.len() as u32)
}

/// `IsSpellClassOrSpec(slot, book)` or `IsSpellClassOrSpec(name [, subtext]) -> specName, className`,
/// each nil for a spell of no specialization or class. The order is that of the public wiki.
fn spell_class_or_spec(state: &mut LuaState) -> LuaResult<u32> {
    let Some(spell_id) = selected_spell(state, "IsSpellClassOrSpec")? else {
        return Ok(0);
    };
    let (spec, class) = {
        let sim = borrow_state(state)?;
        let class_index = sim.player.class_index;
        let class = class_info_by_index(class_index).0;
        let mut specs = specs_for_class(class_index as u32);
        let spec = specs.find(|spec| spells_for_spec(spec.id).any(|row| row.spell_id == spell_id));
        let mut lines = spellbook_data::player_catalogue(&sim).iter();
        let is_class_spell = lines.any(|line| {
            line.name == class && line.spells.iter().any(|entry| entry.spell_id == spell_id)
        });
        let class = (spec.is_some() || is_class_spell).then_some(class);
        (spec.map(|spec| spec.name), class)
    };
    for name in [spec, class] {
        let name = name.map_or(Val::Nil, |name| create_string(state, name));
        state.push(name);
    }
    Ok(2)
}

/// A number selects a slot only with a second argument; alone it is a name.
fn selected_spell(state: &LuaState, function: &str) -> LuaResult<Option<u32>> {
    let first = stack_val(state, 1);
    let qualifier = text(state, stack_val(state, 2));
    if let (Some(slot), Some(_)) = (coerce_number(state, first), &qualifier) {
        return book_slot_spell(state, truncated_integer(slot)?);
    }
    let name = text(state, first)
        .ok_or_else(|| runtime_error(format!("{function}(): Invalid spell slot")))?;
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
