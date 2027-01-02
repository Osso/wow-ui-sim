//! `UnitDefenseSkill(unit)` of PTR and Forever (clean-room answer 274, part A). Retail
//! 12.1.5 does not have the name. See `docs/specs/weapon-defense-skills.md`.

use super::lookup_unit_stats;
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
use crate::lua_api::methods::{borrow_state, val_to_string};
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
use crate::lua_api::state::SimState;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::usage_error;

/// Base and modifier.
pub(super) fn unit_defense_skill(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    if !matches!(value, Val::Str(_) | Val::Num(_)) {
        return Err(usage_error(
            state,
            1,
            "Usage: local base, modifier = UnitDefenseSkill(unit)",
        ));
    }
    let unit = val_to_string(state, value).unwrap_or_default();
    let (base, modifier) = {
        let sim = borrow_state(state)?;
        let guid = existing_guid_for_unit(&sim, &unit);
        if guid.as_deref() == Some(sim.player.guid.as_str()) {
            player_defense(&sim)
        } else {
            let level = lookup_unit_stats(&sim, &unit).level;
            (f64::from((level * 5).max(0)), 0.0)
        }
    };
    state.push(Val::Num(base));
    state.push(Val::Num(modifier));
    Ok(2)
}

/// The skill line 95 and the supplied modifier, which stands for the rating bonus.
#[cfg(feature = "client-wowforever")]
fn player_defense(sim: &SimState) -> (f64, f64) {
    const DEFENSE_SKILL_LINE: i32 = 95;
    let supplied = sim.player.stats.defense_modifier.unwrap_or(0.0);
    let lines = &sim.skill_info.lines;
    let Some(line) = lines.iter().find(|line| line.id == DEFENSE_SKILL_LINE) else {
        return (0.0, supplied);
    };
    let base = match line.rank {
        0 => 0,
        rank => rank + line.temp_points,
    };
    (f64::from(base), f64::from(line.modifier) + supplied)
}

/// INFERRED: a PTR character has no Defense skill line. The simulator has no skill lines and
/// no defense rating on PTR.
#[cfg(feature = "client-ptr")]
fn player_defense(_sim: &SimState) -> (f64, f64) {
    (0.0, 0.0)
}
