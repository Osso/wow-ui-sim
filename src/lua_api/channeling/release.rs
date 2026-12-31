//! `ReleaseAction(slot [, target [, button]])`: the player lets go of an empowered spell. The arguments
//! are VERIFIED (clean-room answer 543). See `docs/specs/channel-empower-lifecycles.md`.

use crate::c_api::action_slot::slot_index;
use crate::c_api::action_spell_range::action_spell;
use crate::c_api::action_usability::replacement;
use crate::c_api::number_argument::truncated_integer;
use crate::lua_api::SimState;
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
use crate::lua_api::globals::targeting_verbs::unit_record;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, runtime_error};

pub(crate) fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "ReleaseAction", release_action)
}

/// It never starts a spell: only the running empowered spell of the slot ends.
fn release_action(state: &mut LuaState) -> LuaResult<u32> {
    let value = stack_val(state, 1);
    let number = coerce_number(state, value)
        .ok_or_else(|| runtime_error("Usage: ReleaseAction(slot, [, target] [, button])"))?;
    let slot = slot_index(truncated_integer(number)?.wrapping_sub(1));
    let target = Option::<String>::from_stack(state, 2)?;
    let (Some(slot), true) = (
        slot,
        names_a_unit(&*borrow_state(state)?, target.as_deref()),
    ) else {
        return Ok(0);
    };
    let (Some(spell), _) = action_spell(state, slot + 1)? else {
        return Ok(0);
    };
    let reached_stage = first_stage_reached(&*borrow_state(state)?, spell);
    if let Some(complete) = reached_stage {
        super::stop(state, complete)?;
    }
    Ok(0)
}

fn names_a_unit(sim: &SimState, target: Option<&str>) -> bool {
    target.is_none_or(|unit| unit.is_empty() || unit_record(sim, unit).is_some())
}

/// Whether the empowered spell reached its first stage, or `None` if the player does not hold it.
/// INFERRED: a release before the first stage interrupts the spell.
fn first_stage_reached(sim: &SimState, spell: u32) -> Option<bool> {
    let cast = sim.channeling.as_ref()?;
    let empower = cast.empower.as_ref()?;
    if cast.spell_id != replacement(sim, spell) {
        return None;
    }
    let held = sim.clock_elapsed().as_secs_f64() - cast.start_time;
    Some(
        empower
            .stage_durations
            .first()
            .is_some_and(|&stage| held >= stage),
    )
}
