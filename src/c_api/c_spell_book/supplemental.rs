//! Additional spellbook queries over catalog entries, player power and supplied spell facts.
//! INFERRED: Retail SpellBookDocumentation.lua:23,100,126,511,528,545,596,648,742;
//! Forever:33,120,146,531,548,565,616,702,807.

use super::{catalog_entry, catalog_spell_id, spell_power_min_cost};
use crate::c_api::helpers::set_table_array;
use crate::lua_api::globals::{profession_data, spellbook_data};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_table};
use crate::lua_api::state::SimState;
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

fn current_level_spells(state: &mut LuaState) -> LuaResult<u32> {
    let level = u32::from_stack(state, 1)?;
    let ids = {
        let sim = borrow_state(state)?;
        (1..=3)
            .filter_map(|index| {
                spellbook_data::line_at(spellbook_data::player_catalogue(&sim), index)
            })
            .flat_map(|line| line.spells)
            .filter(|entry| {
                level != 0
                    && super::super::c_spell::spell_level_learned(&sim, entry.spell_id)
                        == f64::from(level)
            })
            .map(|entry| entry.spell_id)
            .collect::<Vec<_>>()
    };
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
    let id = catalog_spell_id(state)?;
    let flag = {
        let sim = borrow_state(state)?;
        id.is_some_and(|id| sim.spellbook_class_talents.contains(&id))
    };
    state.push(Val::Bool(flag));
    Ok(1)
}

fn is_pvp_talent(state: &mut LuaState) -> LuaResult<u32> {
    let id = catalog_spell_id(state)?;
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
    let id = catalog_spell_id(state)?;
    let flag = id == Some(borrow_state(state)?.ranged_auto_attack_spell_id);
    state.push(Val::Bool(flag));
    Ok(1)
}

fn has_range(state: &mut LuaState) -> LuaResult<u32> {
    let id = catalog_spell_id(state)?;
    let flag = {
        let sim = borrow_state(state)?;
        id.and_then(|id| sim.action_spell_ranges.get(&id))
            .is_some_and(|range| range.has_range_requirements)
    };
    state.push(Val::Bool(flag));
    Ok(1)
}

fn is_in_range(state: &mut LuaState) -> LuaResult<u32> {
    let id = catalog_spell_id(state)?;
    let unit = Option::<String>::from_stack(state, 3)?.unwrap_or_else(|| "target".into());
    let result = {
        let sim = borrow_state(state)?;
        let target = crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot(&sim, &unit);
        id.and_then(|id| sim.action_spell_ranges.get(&id))
            .filter(|range| range.has_range_requirements)
            .and_then(|range| {
                let target = target?;
                range.in_range_by_guid.get(&target.guid).copied()
            })
    };
    state.push(result.map_or(Val::Nil, Val::Bool));
    Ok(1)
}

fn is_usable(state: &mut LuaState) -> LuaResult<u32> {
    let entry = catalog_entry(state)?;
    let (usable, insufficient) = {
        let sim = borrow_state(state)?;
        match entry {
            Some((_, entry, line)) if !entry.is_passive && line.off_spec_id.is_none() => {
                let insufficient = insufficient_power(&sim, entry.spell_id);
                (!insufficient, insufficient)
            }
            _ => (false, false),
        }
    };
    state.push(Val::Bool(usable));
    state.push(Val::Bool(insufficient));
    Ok(2)
}

fn insufficient_power(sim: &SimState, spell_id: u32) -> bool {
    let Some(costs) = crate::spell_power::get_spell_power(spell_id) else {
        return false;
    };
    costs
        .iter()
        .filter(|cost| cost_applies(sim, cost))
        .any(|cost| {
            let power_type = i32::from(cost.power_type);
            let (current, maximum) = power_pool(sim, power_type);
            current < spell_power_min_cost(maximum as f32, cost)
        })
}

fn cost_applies(sim: &SimState, cost: &crate::spell_power::SpellPowerCost) -> bool {
    cost.required_aura_id == 0
        || sim
            .player
            .buffs
            .iter()
            .any(|aura| aura.spell_id as u32 == cost.required_aura_id)
}

fn power_pool(sim: &SimState, power_type: i32) -> (i32, i32) {
    if power_type == -2 {
        return (sim.player.health, sim.player.health_max);
    }
    if sim.player.power_type == power_type {
        return (sim.player.power, sim.player.power_max);
    }
    sim.player
        .secondary_powers
        .get(&power_type)
        .map_or((0, 0), |pool| (pool.current, pool.max))
}
