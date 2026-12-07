//! Forever 70707 weapon-skill calculations: R88h202 and PlayerScriptDocumentation.lua:467,485.

use crate::c_api::c_secrets::push_stat_number;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};

#[derive(Debug, Clone, Copy, Default)]
pub struct GlancingInputs {
    pub main_hand_or_form_base_skill: u32,
    pub main_hand_or_form_skill_modifier: i32,
    pub adjusted_mode: bool,
    // None represents a missing class record; no class IDs are inferred.
    pub class_glancing_field: Option<i32>,
}

struct GlancingTarget {
    skill: f64,
    defense: f64,
    level: f64,
    adjusted_mode: bool,
    class_adjusted: bool,
}

impl GlancingTarget {
    fn capped_difference(&self) -> f64 {
        self.defense - self.skill.min(5.0 * self.level)
    }

    fn chance(&self) -> f64 {
        let mut chance = 0.10 + 0.02 * self.capped_difference();
        if self.class_adjusted && self.level > 10.0 {
            chance += (0.03 * (self.level - 10.0)).min(0.60);
        }
        chance.clamp(0.0, 1.0)
    }

    fn penalty(&self) -> f64 {
        let difference = if self.adjusted_mode {
            self.defense - self.skill
        } else {
            self.capped_difference()
        };
        let (mut low, mut high) = (1.30 - 0.05 * difference, 1.20 - 0.03 * difference);
        let low_ceiling = if self.class_adjusted {
            low -= 0.70;
            high -= 0.30;
            0.60
        } else {
            0.91
        };
        if !self.adjusted_mode && difference > 10.0 {
            low += 0.10;
            high += 0.10;
        }
        1.0 - (low.clamp(0.01, low_ceiling) + high.clamp(0.20, 0.99)) / 2.0
    }
}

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
