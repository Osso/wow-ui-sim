//! Server-supplied quest reward spell candidates and current detail slots.

use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set_static};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// INFERRED supplied quest-specific reward presentation (not generic spell metadata).
#[derive(Clone, Debug)]
pub struct QuestRewardSpellInfo {
    pub texture: u32,
    pub name: String,
    pub garrison_follower_id: Option<u32>,
    pub is_trade_skill: bool,
    pub is_spell_learned: bool,
    pub hide_spell_learn_text: bool,
    pub is_boost_spell: bool,
    pub generic_unlock: bool,
    pub reward_type: u32,
}

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    if !matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
        return Ok(());
    }
    let namespace = super::ensure_namespace(state, "C_QuestInfoSystem")?;
    // Retail/Forever QuestInfoSystemDocumentation.lua:90-104.
    table_set_rust_fn_static(state, namespace, "GetQuestRewardSpells", get_reward_spells)?;
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever) {
        // Retail/Forever QuestInfoSystemDocumentation.lua:136-148.
        table_set_rust_fn_static(state, namespace, "HasQuestRewardSpells", has_reward_spells)?;
        // Retail/Forever QuestInfoSystemDocumentation.lua:74-87;
        // QuestRewardsDocumentation.lua:30-43.
        table_set_rust_fn_static(
            state,
            namespace,
            "GetQuestRewardSpellInfo",
            get_reward_spell_info,
        )?;
    }
    Ok(())
}

fn read_quest_id(state: &LuaState) -> LuaResult<Option<u32>> {
    let input = unwrap_secret(state, stack_val(state, 1))?;
    let explicit = match input {
        Val::Nil => None,
        Val::Num(number)
            if number.is_finite()
                && number.fract() == 0.0
                && (0.0..=f64::from(u32::MAX)).contains(&number) =>
        {
            Some(number as u32)
        }
        _ => {
            return Err(rilua::runtime_error(
                "GetQuestRewardSpells: questID must be a finite integral u32 or nil",
            ));
        }
    };
    Ok(explicit)
}

fn select_rewards(state: &LuaState, explicit: Option<u32>) -> LuaResult<Option<Vec<u32>>> {
    let sim = borrow_state(state)?;
    let quest = explicit.or(sim.selected_quest_log_id);
    let rewards = cached_rewards(&sim, quest).or_else(|| detail_rewards(&sim, explicit));
    Ok(rewards)
}

fn cached_rewards(sim: &crate::lua_api::SimState, quest: Option<u32>) -> Option<Vec<u32>> {
    let candidates = quest.and_then(|id| sim.quest_reward_spell_cache.get(&id))?;
    let mut selected = Vec::new();
    for &id in candidates {
        if id != 0 && !selected.contains(&id) {
            selected.push(id);
            if selected.len() == 3 {
                break;
            }
        }
    }
    Some(selected)
}

fn detail_rewards(sim: &crate::lua_api::SimState, explicit: Option<u32>) -> Option<Vec<u32>> {
    sim.quest_detail_reward_spells
        .as_ref()
        .filter(|(id, _)| Some(*id) == explicit)
        .map(|(_, slots)| slots.iter().copied().filter(|id| *id != 0).collect())
}

fn has_reward_spells(state: &mut LuaState) -> LuaResult<u32> {
    let quest = read_quest_id(state)?;
    let has = select_rewards(state, quest)?.is_some_and(|rewards| !rewards.is_empty());
    state.push(Val::Bool(has));
    Ok(1)
}

fn get_reward_spell_info(state: &mut LuaState) -> LuaResult<u32> {
    let quest = read_quest_id(state)?;
    let spell = unwrap_secret(state, stack_val(state, 2))?;
    let Val::Num(spell) = spell else {
        return Err(rilua::runtime_error("spellID must be a number"));
    };
    if !spell.is_finite() || spell.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&spell) {
        return Err(rilua::runtime_error("spellID must be an integral u32"));
    }
    let info = {
        let sim = borrow_state(state)?;
        quest.or(sim.selected_quest_log_id).and_then(|id| {
            sim.quest_reward_spell_info
                .get(&(id, spell as u32))
                .cloned()
        })
    };
    let result = info.map_or(Val::Nil, |info| publish_spell_info(state, &info));
    state.push(result);
    Ok(1)
}

fn publish_spell_info(state: &mut LuaState, info: &QuestRewardSpellInfo) -> Val {
    let table = create_table(state);
    let name = create_string(state, &info.name);
    table_set_static(state, table, "name", name);
    table_set_static(state, table, "texture", Val::Num(f64::from(info.texture)));
    if let Some(id) = info.garrison_follower_id {
        table_set_static(state, table, "garrFollowerID", Val::Num(f64::from(id)));
    }
    for (key, value) in [
        ("isTradeskill", info.is_trade_skill),
        ("isSpellLearned", info.is_spell_learned),
        ("hideSpellLearnText", info.hide_spell_learn_text),
        ("isBoostSpell", info.is_boost_spell),
        ("genericUnlock", info.generic_unlock),
    ] {
        table_set_static(state, table, key, Val::Bool(value));
    }
    table_set_static(state, table, "type", Val::Num(f64::from(info.reward_type)));
    table
}

fn get_reward_spells(state: &mut LuaState) -> LuaResult<u32> {
    let quest = read_quest_id(state)?;
    let Some(rewards) = select_rewards(state, quest)? else {
        return Ok(0);
    };
    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        return Ok(0);
    };
    for (index, id) in rewards.iter().enumerate() {
        if let Some(table) = state.gc.tables.get_mut(table_ref) {
            let _ = table.raw_set(
                Val::Num((index + 1) as f64),
                Val::Num(f64::from(*id)),
                &state.gc.string_arena,
            );
        }
        state.gc.barrier_back(table_ref);
    }
    state.push(table);
    Ok(1)
}
