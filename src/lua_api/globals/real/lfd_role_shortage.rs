//! Supplied, dungeon- and tier-specific Dungeon Finder role incentives.

use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{TableBuilder, stack_val};
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

// The selected LFDFrame.lua:168 and Shared/LFGFrame.lua:529–534 use these three tiers.
const SHORTAGE_TIERS: u8 = 3;

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Offer {
    eligible: bool,
    roles: [bool; 3],
    item_count: u32,
    money: u32,
    experience: u32,
    opaque_reward_value: u32,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFGRoleShortageRewards", query)?;
    Ok(())
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetLfgRoleShortage", set_offer)
}

fn query(state: &mut LuaState) -> LuaResult<u32> {
    let dungeon = read_query_number(state, 1)? as i32;
    let tier = read_query_number(state, 2)? as i32;
    // R88h140 (70688): the selector checks the low byte after subtracting one.
    let tier = tier.wrapping_sub(1) as u8;
    let offer = {
        let sim = borrow_state(state)?;
        if tier >= SHORTAGE_TIERS || !sim.lfd_dungeons.iter().any(|row| row.dungeon_id == dungeon) {
            return Ok(0);
        }
        sim.lfd_shortage_offers
            .get(&(dungeon, tier))
            .copied()
            .unwrap_or_default()
    };
    push_offer(state, offer);
    Ok(8)
}

fn push_offer(state: &mut LuaState, offer: Offer) {
    for value in [
        offer.eligible,
        offer.roles[0],
        offer.roles[1],
        offer.roles[2],
    ] {
        state.push(Val::Bool(value));
    }
    for value in [
        offer.item_count,
        offer.money,
        offer.experience,
        offer.opaque_reward_value,
    ] {
        state.push(Val::Num(f64::from(value)));
    }
}

fn read_query_number(state: &LuaState, index: i32) -> LuaResult<f64> {
    match stack_val(state, index) {
        Val::Num(value) if value.is_finite() => Ok(value),
        _ => Err(runtime_error(
            "GetLFGRoleShortageRewards(dungeonID, shortageIndex): expected numbers",
        )),
    }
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
