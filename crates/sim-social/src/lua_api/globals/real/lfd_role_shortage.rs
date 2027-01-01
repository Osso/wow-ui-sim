//! Supplied, dungeon- and tier-specific Dungeon Finder role incentives.

use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{TableBuilder, stack_val};
use rilua::LuaResult;
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::real::lfd_role_shortage::Offer;
use sim_base::lua_api::globals::real::lfd_role_shortage::SHORTAGE_TIERS;
pub(crate) use sim_base::lua_api::globals::real::lfd_role_shortage::register;

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetLfgRoleShortage", set_offer)
}

fn set_offer(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon = read_unsigned(state, 1)?;
    let dungeon = i32::try_from(dungeon)
        .map_err(|_| runtime_error("SetLfgRoleShortage: invalid dungeon ID"))?;
    let tier = read_unsigned(state, 2)?;
    if !(1..=u32::from(SHORTAGE_TIERS)).contains(&tier) {
        return Err(runtime_error(
            "SetLfgRoleShortage: expected a shortage tier from 1 to 3",
        ));
    }
    let offer = read_offer(state)?;
    let mut sim = borrow_state_mut(state)?;
    if !sim.lfd_dungeons.iter().any(|row| row.dungeon_id == dungeon) {
        return Err(runtime_error("SetLfgRoleShortage: unknown dungeon"));
    }
    sim.lfd_shortage_offers
        .insert((dungeon, (tier - 1) as u8), offer);
    Ok(0)
}

fn read_offer(state: &LuaState) -> LuaResult<Offer> {
    let [
        Val::Bool(eligible),
        Val::Bool(tank),
        Val::Bool(healer),
        Val::Bool(damage),
    ] = [3, 4, 5, 6].map(|index| stack_val(state, index))
    else {
        return Err(runtime_error(
            "SetLfgRoleShortage: expected eligibility and three role flags",
        ));
    };
    let opaque_reward_value = match stack_val(state, 10) {
        Val::Nil => 0,
        _ => read_unsigned(state, 10)?,
    };
    Ok(Offer {
        eligible,
        roles: [tank, healer, damage],
        item_count: read_unsigned(state, 7)?,
        money: read_unsigned(state, 8)?,
        experience: read_unsigned(state, 9)?,
        opaque_reward_value,
    })
}

fn read_unsigned(state: &LuaState, index: i32) -> LuaResult<u32> {
    match stack_val(state, index) {
        Val::Num(value) if (0.0..=f64::from(u32::MAX)).contains(&value) && value.fract() == 0.0 => {
            Ok(value as u32)
        }
        _ => Err(runtime_error(format!(
            "SetLfgRoleShortage: argument {index} must be an unsigned integer"
        ))),
    }
}
