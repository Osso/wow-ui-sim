//! Additional spellbook queries over catalog entries and supplied spell facts.
//! INFERRED: Retail SpellBookDocumentation.lua:23,100,126,511,528,545,596,648,742;
//! Forever:33,120,146,531,548,565,616,702,807.

use super::{PET_SPELL_BANK, catalog_entry, catalog_spell_id, read_spell_book_item_arguments};
use crate::c_api::action_usability::{ActionUsability, member_spell_usability, push_usability};
use crate::c_api::c_spell::{known_spell_range, spell_level_learned};
use crate::c_api::helpers::set_table_array;
use crate::lua_api::SimState;
use crate::lua_api::globals::real::pet_spell_book::book_spell;
use crate::lua_api::globals::{profession_data, spellbook_data};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    for (name, function) in [
        (
            "ContainsAnyDisenchantSpell",
            contains_disenchant as rilua::RustFn,
        ),
        ("GetCurrentLevelSpells", current_level_spells),
        ("GetSkillLineIndexByID", skill_line_index),
        ("IsClassTalentSpellBookItem", is_class_talent),
        ("IsPvPTalentSpellBookItem", is_pvp_talent),
        ("IsRangedAutoAttackSpellBookItem", is_ranged_auto_attack),
        ("IsSpellBookItemInRange", is_in_range),
        ("IsSpellBookItemUsable", is_usable),
        ("SpellBookItemHasRange", has_range),
    ] {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    Ok(())
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSpellBookClassTalent", set_class_talent)
}

fn set_class_talent(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = u32::from_stack(state, 1)?;
    let is_talent = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if is_talent {
        sim.spellbook_class_talents.insert(spell_id);
    } else {
        sim.spellbook_class_talents.remove(&spell_id);
    }
    Ok(0)
}

fn contains_disenchant(state: &mut LuaState) -> LuaResult<u32> {
    // Disenchant spell 13262: Warcraft Wiki's Disenchant article and Wowhead's
    // Retail and Classic spell=13262 entries. Reusing it for Forever is inferred.
    const DISENCHANT: u32 = 13262;
    let contains = borrow_state(state)?.known_spells.iter().any(|&id| {
        id == DISENCHANT
            || crate::spells::get_spell(id).is_some_and(|spell| spell.name == "Disenchant")
    });
    state.push(Val::Bool(contains));
    Ok(1)
}

/// The spells of the book that the player learns at `level`, in book order.
pub(super) fn spells_learned_at(sim: &SimState, level: u32) -> Vec<u32> {
    (1..=3)
        .filter_map(|index| spellbook_data::line_at(spellbook_data::player_catalogue(sim), index))
        .flat_map(|line| line.spells)
        .flat_map(
            |entry| match spellbook_data::flyouts::flyout(entry.flyout_id) {
                Some(flyout) => {
                    let known = |id: &u32| spellbook_data::player_knows_spell(sim, *id);
                    flyout.spells.iter().copied().filter(known).collect()
                }
                None => vec![entry.spell_id],
            },
        )
        .filter(|&id| level != 0 && spell_level_learned(sim, id) == f64::from(level))
        .collect()
}

fn current_level_spells(state: &mut LuaState) -> LuaResult<u32> {
    let level = u32::from_stack(state, 1)?;
    let ids = spells_learned_at(&*borrow_state(state)?, level);
    let result = create_table(state);
    state.push(result);
    for (index, id) in ids.into_iter().enumerate() {
        set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    Ok(1)
}

fn skill_line_index(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let index = {
        let sim = borrow_state(state)?;
        profession_data::PROFESSIONS.iter().position(|row| {
            row.skill_line_id == id && !sim.crafting.unlearned_profession_ids.contains(&id)
        })
    };
    state.push(index.map_or(Val::Nil, |index| Val::Num((index + 1) as f64)));
    Ok(1)
}

fn is_class_talent(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str =
        "Usage: local isClassTalent = C_SpellBook.IsClassTalentSpellBookItem(spellBookItem)";
    let id = catalog_spell_id(state, USAGE)?;
    let flag = {
        let sim = borrow_state(state)?;
        id.is_some_and(|id| sim.spellbook_class_talents.contains(&id))
    };
    state.push(Val::Bool(flag));
    Ok(1)
}

fn is_pvp_talent(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str =
        "Usage: local isPvPTalent = C_SpellBook.IsPvPTalentSpellBookItem(spellBookItem)";
    let id = catalog_spell_id(state, USAGE)?;
    let flag = {
        let sim = borrow_state(state)?;
        id.is_some_and(|id| {
            sim.pvp_talents
                .info_by_id
                .values()
                .any(|record| record.spell_id == id)
        })
    };
    state.push(Val::Bool(flag));
    Ok(1)
}

fn is_ranged_auto_attack(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local isRangedAutoAttack = C_SpellBook.IsRangedAutoAttackSpellBookItem(spellBookItem)";
    let id = catalog_spell_id(state, USAGE)?;
    let flag = id == Some(borrow_state(state)?.ranged_auto_attack_spell_id);
    state.push(Val::Bool(flag));
    Ok(1)
}

fn has_range(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local hasRange = C_SpellBook.SpellBookItemHasRange(spellBookItem)";
    let id = catalog_spell_id(state, USAGE)?;
    let flag = {
        let sim = borrow_state(state)?;
        id.and_then(|id| sim.action_spell_ranges.get(&id))
            .is_some_and(|range| range.has_range_requirements)
    };
    state.push(Val::Bool(flag));
    Ok(1)
}

/// Nil for an empty slot, a future spell, a spell of another specialization and a pet command (VERIFIED
/// on Retail, PTR and Forever, clean room answers 328, D and 329, A; INFERRED: the name of the flag of
/// the specialization). The catalogue has no flyout.
fn is_in_range(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str =
        "Usage: local inRange = C_SpellBook.IsSpellBookItemInRange(spellBookItem [, targetUnit])";
    let (slot, bank) = read_spell_book_item_arguments(state, USAGE)?;
    let id = if bank == PET_SPELL_BANK {
        book_spell(&*borrow_state(state)?, slot)
    } else {
        catalog_entry(state, USAGE)?
            .filter(|(_, entry, line)| !entry.is_future() && line.off_spec_id.is_none())
            .map(|(_, entry, _)| entry.spell_id)
    };
    let unit = Option::<String>::from_stack(state, 3)?;
    let result = known_spell_range(state, id, unit)?;
    state.push(result.map_or(Val::Nil, Val::Bool));
    Ok(1)
}

fn is_usable(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: local isUsable, insufficientPower = C_SpellBook.IsSpellBookItemUsable(spellBookItem)";
    let entry = catalog_entry(state, USAGE)?;
    let usability = match entry {
        Some((_, entry, line)) if !entry.is_passive && line.off_spec_id.is_none() => {
            member_spell_usability(&*borrow_state(state)?, entry.spell_id)
        }
        _ => ActionUsability::Unusable,
    };
    Ok(push_usability(state, usability))
}
