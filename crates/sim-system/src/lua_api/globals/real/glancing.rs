//! Forever 70707 weapon-skill calculations: R88h202 and PlayerScriptDocumentation.lua:467,485.

use crate::c_api::c_secrets::push_stat_number;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};
use sim_base::lua_api::globals::real::glancing::GlancingTarget;

pub(super) fn chance(state: &mut LuaState) -> LuaResult<u32> {
    publish(state, GlancingTarget::chance)
}

pub(super) fn penalty(state: &mut LuaState) -> LuaResult<u32> {
    publish(state, GlancingTarget::penalty)
}

fn publish(state: &mut LuaState, calculate: fn(&GlancingTarget) -> f64) -> LuaResult<u32> {
    let target = read_target(state)?;
    push_stat_number(state, target.as_ref().map_or(0.0, calculate))?;
    Ok(1)
}

fn read_target(state: &LuaState) -> LuaResult<Option<GlancingTarget>> {
    let override_skill = Option::<f64>::from_stack(state, 1)?;
    let defense = f64::from_stack(state, 2)?;
    let valid_defense = (0.0..=f64::from(u32::MAX)).contains(&defense) && defense.fract() == 0.0;
    if !valid_defense {
        return Err(runtime_error(
            "targetDefenseSkill must be an unsigned integer",
        ));
    }
    let sim = borrow_state(state)?;
    let player = &sim.player;
    if !player.present {
        return Ok(None);
    }
    let inputs = player.glancing_inputs;
    let skill = override_skill.unwrap_or_else(|| {
        f64::from(inputs.main_hand_or_form_base_skill)
            + f64::from(inputs.main_hand_or_form_skill_modifier)
    });
    Ok(Some(GlancingTarget {
        skill,
        defense,
        level: f64::from(player.level),
        adjusted_mode: inputs.adjusted_mode,
        class_adjusted: inputs.adjusted_mode && inputs.class_glancing_field == Some(0),
    }))
}
