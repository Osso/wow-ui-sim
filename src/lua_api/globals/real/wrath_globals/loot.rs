//! 3.3.5 loot window predicate over the loot slots that `C_Loot` reads.

use super::flag;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::LootSlot;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(super) fn loot_slot_is_item(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let is_item = usize::try_from(slot.saturating_sub(1))
        .is_ok_and(|index| matches!(sim.loot_slot_at(index), Some(LootSlot::Item(_))));
    drop(sim);
    state.push(flag(is_item));
    Ok(1)
}
