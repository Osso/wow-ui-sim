//! Client catalog and display observations with no inferred unlock or availability rules.
use super::borrow_state;
use super::borrow_state_mut;
use super::create_string;
use super::numbers;
use super::read_input;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let catalog = read_input(state)?;
    borrow_state_mut(state)?
        .scenario_observations
        .client_catalog = catalog;
    Ok(0)
}

pub fn equipped_relic_slots(state: &mut LuaState) -> LuaResult<u32> {
    let only_unlocked = Option::<bool>::from_stack(state, 1)?.unwrap_or(false);
    let count = borrow_state(state)?
        .scenario_observations
        .client_catalog
        .equipped_artifact_relic_slots
        .iter()
        .filter(|slot| !only_unlocked || slot.unlocked)
        .count();
    state.push(Val::Num(count as f64));
    Ok(1)
}

pub fn equipped_relic_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1)?;
    let info = borrow_state(state)?
        .scenario_observations
        .client_catalog
        .equipped_artifact_relic_slots
        .get(index.wrapping_sub(1) as usize)
        .and_then(|slot| slot.info.clone());
    let Some(info) = info else { return Ok(0) };
    let name = create_string(state, &info.name);
    let slot_type = create_string(state, &info.slot_type_name);
    let link = create_string(state, &info.link);
    state.push(name);
    state.push(Val::Num(f64::from(info.icon)));
    state.push(slot_type);
    state.push(link);
    Ok(4)
}

pub fn relic_item_level_increase(state: &mut LuaState) -> LuaResult<u32> {
    let Some(item) = crate::c_api::item_spell::parse_item_id_key(state, stack_val(state, 1)) else {
        return Ok(0);
    };
    let increase = borrow_state(state)?
        .scenario_observations
        .client_catalog
        .relic_item_level_increases
        .get(&item)
        .copied();
    let Some(increase) = increase else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(increase)));
    Ok(1)
}

pub fn notch_region(state: &mut LuaState) -> LuaResult<u32> {
    let values = {
        let sim = borrow_state(state)?;
        let region = &sim
            .scenario_observations
            .client_catalog
            .top_right_notch_region;
        [region.left, region.right, region.top, region.bottom]
    };
    for value in values {
        state.push(Val::Num(value));
    }
    Ok(4)
}

pub fn profession_spells(state: &mut LuaState) -> LuaResult<u32> {
    let profession = u32::from_stack(state, 1)?;
    let skill_line = Option::<u32>::from_stack(state, 2)?;
    let spells = {
        let sim = borrow_state(state)?;
        let records = &sim.scenario_observations.client_catalog.profession_spells;
        records
            .get(&profession)
            .and_then(|record| match skill_line {
                Some(skill_line) => record.by_skill_line.get(&skill_line),
                None => Some(&record.all),
            })
            .cloned()
            .unwrap_or_default()
    };
    numbers(state, spells)
}

pub fn gamepad_power(state: &mut LuaState) -> LuaResult<u32> {
    let device = Option::<u32>::from_stack(state, 1)?;
    let power = {
        let sim = borrow_state(state)?;
        let catalog = &sim.scenario_observations.client_catalog;
        match device {
            Some(device) => catalog
                .gamepad_power
                .get(&device)
                .copied()
                .unwrap_or_default(),
            None => catalog.current_gamepad_power,
        }
    };
    state.push(Val::Num(power as u32 as f64));
    Ok(1)
}

pub fn recipe_link(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let link = borrow_state(state)?
        .spell_trade_skill_links
        .get(&id)
        .cloned();
    let link = link.or_else(|| modeled_forever_recipe_link(id));
    let Some(link) = link else {
        return Ok(0);
    };
    let value = create_string(state, &link);
    state.push(value);
    Ok(1)
}

fn modeled_forever_recipe_link(id: u32) -> Option<String> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    use crate::lua_api::globals::profession_data;
    if ACTIVE != ClientProfile::WowForever {
        return None;
    }
    let recipe = profession_data::get_recipe(i32::try_from(id).ok()?)?;
    Some(profession_data::recipe_chat_link(recipe))
}

pub fn recipe_skill_line(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let Some(line) = crate::lua_api::globals::profession_data::get_line_for_recipe(id) else {
        return Ok(0);
    };
    let name = create_string(state, line.name);
    let parent = line.parent().map(|parent| parent.skill_line_id);
    state.push(Val::Num(f64::from(line.id)));
    state.push(name);
    state.push(parent.map_or(Val::Nil, |id| Val::Num(f64::from(id))));
    Ok(3)
}
