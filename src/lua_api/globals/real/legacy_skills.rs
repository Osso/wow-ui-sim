//! Shared legacy skill records and projection, extracted from the Wrath model.
//! Empty/no-selection inputs are simulator policy, not native invalid-index parity.
use crate::lua_api::globals::profession_data::skill_lines::line_rank;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

#[derive(Clone, Debug, Default)]
pub struct Skill {
    pub name: String,
    pub is_header: bool,
    pub is_expanded: bool,
    pub rank: i32,
    pub temporary_points: i32,
    pub modifier: i32,
    pub max_rank: i32,
    pub abandonable: bool,
    pub step_cost: Option<i32>,
    pub rank_cost: Option<i32>,
    pub min_level: i32,
    pub cost_type: i32,
    pub description: String,
    /// Skill line of a profession: the row shows the rank of the character and goes with it.
    pub profession: Option<i32>,
}

fn is_unlearned(sim: &SimState, skill: &Skill) -> bool {
    let unlearned = &sim.crafting.unlearned_profession_ids;
    skill
        .profession
        .is_some_and(|line| unlearned.contains(&line))
}

/// A header goes with the last skill under it.
fn has_unlearned_group(sim: &SimState, header: usize) -> bool {
    let below = sim.wrath_legacy.skills[header + 1..].iter();
    let mut group = below.take_while(|skill| !skill.is_header).peekable();
    group.peek().is_some() && group.all(|skill| is_unlearned(sim, skill))
}

/// Positions of the learned skills that no collapsed header hides.
fn visible_skills(sim: &SimState) -> Vec<usize> {
    let mut expanded = true;
    let mut visible = Vec::new();
    for (position, skill) in sim.wrath_legacy.skills.iter().enumerate() {
        if skill.is_header {
            expanded = skill.is_expanded;
            if !has_unlearned_group(sim, position) {
                visible.push(position);
            }
        } else if expanded && !is_unlearned(sim, skill) {
            visible.push(position);
        }
    }
    visible
}

fn visible_skill(sim: &SimState, index: i32) -> Option<usize> {
    let row = usize::try_from(index).ok()?.checked_sub(1)?;
    visible_skills(sim).get(row).copied()
}

fn skill_at(sim: &SimState, index: i32) -> Option<Skill> {
    let mut skill = sim.wrath_legacy.skills[visible_skill(sim, index)?].clone();
    if let Some(line) = skill.profession {
        let rank = line_rank(&sim.crafting, line);
        (skill.rank, skill.max_rank) = (rank.current, rank.maximum);
    }
    Some(skill)
}

/// Skill line of the profession at a row of the list.
#[cfg(any(feature = "client-wrath", vanilla_client_api))]
pub(crate) fn profession_at(sim: &SimState, index: i32) -> Option<i32> {
    skill_at(sim, index)?.profession
}

fn get_num_skill_lines(state: &mut LuaState) -> LuaResult<u32> {
    let count = visible_skills(&*borrow_state(state)?).len();
    state.push(Val::Num(count as f64));
    Ok(1)
}
fn get_selected_skill(state: &mut LuaState) -> LuaResult<u32> {
    let selected = {
        let sim = borrow_state(state)?;
        let position = sim.wrath_legacy.selected_skill.checked_sub(1);
        position
            .and_then(|position| visible_skills(&sim).iter().position(|&row| row == position))
            .map_or(0, |row| row + 1)
    };
    state.push(Val::Num(selected as f64));
    Ok(1)
}
fn set_selected_skill(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let mut sim = borrow_state_mut(state)?;
    let selection = visible_skill(&sim, index).map(|position| position + 1);
    sim.wrath_legacy.selected_skill = selection.unwrap_or(0);
    Ok(0)
}
fn collapse_skill_header(state: &mut LuaState) -> LuaResult<u32> {
    set_expanded(state, false)
}
fn expand_skill_header(state: &mut LuaState) -> LuaResult<u32> {
    set_expanded(state, true)
}
fn set_expanded(state: &mut LuaState, expanded: bool) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        // Index 0 is the "All" button of the skill frame.
        let position = visible_skill(&sim, index);
        for (row, skill) in sim.wrath_legacy.skills.iter_mut().enumerate() {
            if skill.is_header && (index == 0 || Some(row) == position) {
                skill.is_expanded = expanded;
            }
        }
    }
    dispatch_event_now(state, "SKILL_LINES_CHANGED", &[])?;
    Ok(0)
}
/// The window of 3.3.5a calls it on hide and with its "Cancel" button. INFERRED: the ranks that the
/// player did not accept go back.
#[cfg(feature = "client-wrath")]
fn cancel_skill_ups(state: &mut LuaState) -> LuaResult<u32> {
    let cancelled = {
        let mut sim = borrow_state_mut(state)?;
        let skills = sim.wrath_legacy.skills.iter_mut();
        skills.fold(false, |any, skill| {
            std::mem::take(&mut skill.temporary_points) != 0 || any
        })
    };
    if cancelled {
        dispatch_event_now(state, "SKILL_LINES_CHANGED", &[])?;
    }
    Ok(0)
}
fn get_skill_line_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let skill = skill_at(&*borrow_state(state)?, index);
    // Consumer arithmetic precedes absent-name check. Remaining no-selection
    // slots are simulator policy, not a measured native invalid-index tuple.
    push_skill(state, &skill.unwrap_or_default());
    Ok(13)
}
fn push_skill(state: &mut LuaState, skill: &Skill) {
    let name = if skill.name.is_empty() {
        Val::Nil
    } else {
        create_string(state, &skill.name)
    };
    let description = create_string(state, &skill.description);
    state.push(name);
    state.push(Val::Bool(skill.is_header));
    state.push(Val::Bool(skill.is_expanded));
    for value in [
        skill.rank,
        skill.temporary_points,
        skill.modifier,
        skill.max_rank,
    ] {
        state.push(Val::Num(value as f64));
    }
    state.push(Val::Bool(skill.abandonable));
    state.push(skill.step_cost.map_or(Val::Nil, |n| Val::Num(n as f64)));
    state.push(skill.rank_cost.map_or(Val::Nil, |n| Val::Num(n as f64)));
    state.push(Val::Num(skill.min_level as f64));
    state.push(Val::Num(skill.cost_type as f64));
    state.push(description);
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "CollapseSkillHeader", collapse_skill_header)?;
    LuaApiMut::register_function(lua, "ExpandSkillHeader", expand_skill_header)?;
    LuaApiMut::register_function(lua, "GetNumSkillLines", get_num_skill_lines)?;
    LuaApiMut::register_function(lua, "GetSelectedSkill", get_selected_skill)?;
    LuaApiMut::register_function(lua, "SetSelectedSkill", set_selected_skill)?;
    LuaApiMut::register_function(lua, "GetSkillLineInfo", get_skill_line_info)?;
    #[cfg(feature = "client-wrath")]
    LuaApiMut::register_function(lua, "CancelSkillUps", cancel_skill_ups)?;
    Ok(())
}
