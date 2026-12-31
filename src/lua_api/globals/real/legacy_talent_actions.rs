//! Learn, preview and link globals of the legacy talent frames.
//!
//! Talent index arguments select rows of the player class catalog. Scenario
//! supplied Wrath rows and pet talents have no learn rules and do not change.

use crate::c_api::classic_talents::{self, catalog};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(super) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "LearnTalent", learn_talent)?;
    LuaApiMut::register_function(lua, "AddPreviewTalentPoints", add_preview_points)?;
    LuaApiMut::register_function(lua, "LearnPreviewTalents", learn_preview_talents)?;
    LuaApiMut::register_function(lua, "ResetGroupPreviewTalentPoints", reset_preview_points)?;
    LuaApiMut::register_function(lua, "GetTalentLink", get_talent_link)
}

fn number(state: &LuaState, index: i32) -> Option<f64> {
    match stack_val(state, index) {
        Val::Num(value) => Some(value),
        _ => None,
    }
}

fn flag(state: &LuaState, index: i32) -> bool {
    !matches!(stack_val(state, index), Val::Nil | Val::Bool(false))
}

/// `(tab index, talent index)` of the first two arguments.
fn talent_arguments(state: &LuaState) -> Option<(u32, u32)> {
    let tab = number(state, 1).filter(|value| *value >= 1.0)?;
    let talent = number(state, 2).filter(|value| *value >= 1.0)?;
    Some((tab as u32, talent as u32))
}

fn group_argument(state: &LuaState, sim: &SimState, index: i32) -> u32 {
    number(state, index).map_or_else(|| classic_talents::active_group(sim), |group| group as u32)
}

/// `points` is negative for spent points and positive for points that are free again.
pub(super) fn publish_points_change(state: &mut LuaState, points: f64) {
    let talent_change = Val::Num(points);
    // The Wrath chat frame compares a second number, the skill point change.
    let changes: &[Val] = if cfg!(feature = "client-wrath") {
        &[talent_change, Val::Num(0.0)]
    } else {
        &[talent_change]
    };
    fire_named_event_state(state, "CHARACTER_POINTS_CHANGED", changes);
    fire_named_event_state(state, "PLAYER_TALENT_UPDATE", &[]);
}

fn publish_preview(state: &mut LuaState, tab: u32, talent: u32, group: u32, delta: i32) {
    let arguments = [
        Val::Num(f64::from(talent)),
        Val::Num(f64::from(tab)),
        Val::Num(f64::from(group)),
        Val::Num(f64::from(delta)),
    ];
    fire_named_event_state(state, "PREVIEW_TALENT_POINTS_CHANGED", &arguments);
}

/// `LearnTalent(tabIndex, talentIndex, isPet, talentGroup)`.
fn learn_talent(state: &mut LuaState) -> LuaResult<u32> {
    let (Some((tab, talent)), false) = (talent_arguments(state), flag(state, 3)) else {
        return Ok(0);
    };
    let learned = {
        let mut sim = borrow_state_mut(state)?;
        let group = group_argument(state, &sim, 4);
        classic_talents::learn(&mut sim, group, tab, talent)
    };
    if learned {
        publish_points_change(state, -1.0);
    }
    Ok(0)
}

/// `AddPreviewTalentPoints(tabIndex, talentIndex, points, isPet, talentGroup)`.
fn add_preview_points(state: &mut LuaState) -> LuaResult<u32> {
    let points = number(state, 3).unwrap_or(0.0) as i32;
    let (Some((tab, talent)), false) = (talent_arguments(state), flag(state, 4)) else {
        return Ok(0);
    };
    let (changed, group) = {
        let mut sim = borrow_state_mut(state)?;
        let group = group_argument(state, &sim, 5);
        let changed = classic_talents::add_preview(&mut sim, group, tab, talent, points);
        (changed, group)
    };
    if changed {
        publish_preview(state, tab, talent, group, points);
    }
    Ok(0)
}

/// `LearnPreviewTalents(isPet)` learns the preview points of the active group.
fn learn_preview_talents(state: &mut LuaState) -> LuaResult<u32> {
    if flag(state, 1) {
        return Ok(0);
    }
    let points = {
        let mut sim = borrow_state_mut(state)?;
        let group = classic_talents::active_group(&sim);
        classic_talents::learn_preview(&mut sim, group)
    };
    if points > 0 {
        publish_points_change(state, -f64::from(points));
    }
    Ok(0)
}

/// `ResetGroupPreviewTalentPoints(isPet, talentGroup)`.
fn reset_preview_points(state: &mut LuaState) -> LuaResult<u32> {
    if flag(state, 1) {
        return Ok(0);
    }
    let (changed, group) = {
        let mut sim = borrow_state_mut(state)?;
        let group = group_argument(state, &sim, 2);
        (classic_talents::reset_preview(&mut sim, group), group)
    };
    if changed {
        publish_preview(state, 0, 0, group, 0);
    }
    Ok(0)
}

/// `GetTalentLink(tabIndex, talentIndex, isInspect, isPet, talentGroup)`.
fn get_talent_link(state: &mut LuaState) -> LuaResult<u32> {
    let link = match talent_arguments(state) {
        Some((tab, talent)) if !flag(state, 3) && !flag(state, 4) => {
            let sim = borrow_state(state)?;
            let group = group_argument(state, &sim, 5);
            catalog::class_tab(classic_talents::class_id(&sim), tab)
                .and_then(|tab| tab.talents.get(talent as usize - 1))
                .and_then(|row| classic_talents::talent_link(&sim.classic_talents, group, row.id))
        }
        _ => None,
    };
    let value = link.map_or(Val::Nil, |link| create_string(state, &link));
    state.push(value);
    Ok(1)
}
