//! Admin inputs of heal prediction: the server sends these values to the client.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, runtime_error};
use sim_base::lua_api::globals::real::heal_prediction::{IncomingHeal, fire_for_unit};
use sim_base::lua_api::globals::unit_misc::existing_guid_for_unit;

fn unit_argument(state: &LuaState, index: i32) -> LuaResult<String> {
    let unit = String::from_stack(state, index)?;
    existing_guid_for_unit(&*borrow_state(state)?, &unit)
        .ok_or_else(|| runtime_error(format!("unit {unit} does not exist")))
}

fn amount_argument(state: &LuaState, index: i32) -> LuaResult<f64> {
    let amount = f64::from_stack(state, index)?;
    if amount.is_finite() && amount >= 0.0 {
        Ok(amount)
    } else {
        Err(runtime_error("the amount must be a number from 0"))
    }
}

/// `SetIncomingHeal(unit, healer, amount)`; the amount 0 removes the heal.
fn set_incoming_heal(state: &mut LuaState) -> LuaResult<u32> {
    let heal = IncomingHeal {
        unit_guid: unit_argument(state, 1)?,
        healer_guid: unit_argument(state, 2)?,
        amount: amount_argument(state, 3)?,
    };
    let unit_guid = heal.unit_guid.clone();
    {
        let mut sim = borrow_state_mut(state)?;
        let heals = &mut sim.heal_prediction.supplied_heals;
        heals.retain(|old| old.unit_guid != unit_guid || old.healer_guid != heal.healer_guid);
        if heal.amount > 0.0 {
            heals.push(heal);
        }
    }
    fire_for_unit(state, "UNIT_HEAL_PREDICTION", &unit_guid)?;
    Ok(0)
}

/// `SetUnitAbsorbs(unit, damageAbsorb, healAbsorb)`.
fn set_unit_absorbs(state: &mut LuaState) -> LuaResult<u32> {
    let guid = unit_argument(state, 1)?;
    let damage = amount_argument(state, 2)?;
    let heal = amount_argument(state, 3)?;
    {
        let mut sim = borrow_state_mut(state)?;
        let absorbs = &mut sim.heal_prediction;
        absorbs.damage_absorbs.insert(guid.clone(), damage);
        absorbs.heal_absorbs.insert(guid.clone(), heal);
    }
    fire_for_unit(state, "UNIT_ABSORB_AMOUNT_CHANGED", &guid)?;
    fire_for_unit(state, "UNIT_HEAL_ABSORB_AMOUNT_CHANGED", &guid)?;
    Ok(0)
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetIncomingHeal", set_incoming_heal)?
        .set_function("SetUnitAbsorbs", set_unit_absorbs)
}
