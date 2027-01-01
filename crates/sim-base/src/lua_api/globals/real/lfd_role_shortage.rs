//! Supplied, dungeon- and tier-specific Dungeon Finder role incentives.

use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::stack_val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

// The selected LFDFrame.lua:168 and Shared/LFGFrame.lua:529–534 use these three tiers.
pub const SHORTAGE_TIERS: u8 = 3;

#[derive(Clone, Copy, Debug, Default)]
pub struct Offer {
    pub eligible: bool,
    pub roles: [bool; 3],
    pub item_count: u32,
    pub money: u32,
    pub experience: u32,
    pub opaque_reward_value: u32,
}

pub fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLFGRoleShortageRewards", query)?;
    Ok(())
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
