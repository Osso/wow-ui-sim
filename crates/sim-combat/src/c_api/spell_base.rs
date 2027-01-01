use crate::lua_api::globals::missing_surface::traits::player_spec_id;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use sim_base::c_api::spell_base::base_for_spec;
#[cfg(modern_retail_api)]
pub(super) use sim_base::c_api::spell_base::player_base_spell;

fn public_argument(state: &LuaState, index: i32) -> LuaResult<Val> {
    let value = stack_val(state, index);
    if rilua::table_security::is_secret_value(state, value) {
        return Err(runtime_error(
            "C_Spell.GetBaseSpell secret arguments are not modeled",
        ));
    }
    Ok(value)
}

fn valid_id(number: f64) -> bool {
    number.is_finite() && number.fract() == 0.0 && number > 0.0 && number <= f64::from(u32::MAX)
}

fn read_spell_id(state: &LuaState) -> LuaResult<u32> {
    let value = public_argument(state, 1)?;
    let valid_kind = match value {
        Val::Num(number) => valid_id(number),
        Val::Str(_) => true,
        _ => false,
    };
    if valid_kind {
        if let Some(id) = super::c_spell::resolve_spell_argument(state, 1).filter(|id| *id != 0) {
            return Ok(id);
        }
    }
    Err(runtime_error(
        "C_Spell.GetBaseSpell expects a positive spell ID or known spell name",
    ))
}

fn read_requested_spec(state: &LuaState) -> LuaResult<u32> {
    match public_argument(state, 2)? {
        Val::Nil | Val::Num(0.0) => Ok(0),
        Val::Num(number) if valid_id(number) => Ok(number as u32),
        _ => Err(runtime_error(
            "C_Spell.GetBaseSpell spec must be a non-negative integer",
        )),
    }
}

pub(super) fn get_base_spell(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "retail-12-0-5")]
    if rilua::table_security::is_secret_value(state, stack_val(state, 2)) {
        return Err(runtime_error(
            "C_Spell.GetBaseSpell argument 2 is NeverSecret",
        ));
    }
    let spell_id = read_spell_id(state)?;
    let requested_spec = read_requested_spec(state)?;
    let base = {
        let sim = borrow_state(state)?;
        let spec_id = if requested_spec == 0 {
            player_spec_id(&sim)
                .ok_or_else(|| runtime_error("player has no active specialization"))?
        } else {
            requested_spec
        };
        base_for_spec(&sim, spec_id, spell_id)
    };
    state.push(Val::Num(f64::from(base)));
    Ok(1)
}
