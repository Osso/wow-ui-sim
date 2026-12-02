//! INFERRED: Retail right-click guild-bank withdrawal stores an owned item in a
//! general-purpose player bag and consumes one permitted withdrawal.
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn auto_store_guild_bank_item(state: &mut LuaState) -> LuaResult<u32> {
    let tab = i32::from_stack(state, 1)?;
    let slot = i32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(index) = usize::try_from(tab).ok().and_then(|tab| tab.checked_sub(1)) else {
        return Ok(0);
    };
    withdraw_item(&mut sim, index, (tab, slot));
    Ok(0)
}

fn withdraw_item(sim: &mut SimState, index: usize, source: (i32, i32)) {
    let permitted = sim
        .guild_bank_tabs
        .get(index)
        .is_some_and(|tab| tab.is_viewable && tab.remaining_withdrawals != 0);
    if !permitted {
        return;
    }
    let Some(item) = sim.guild_bank_items.get(&source).cloned() else {
        return;
    };
    if !sim.receive_bag_item(item) {
        return;
    }
    sim.guild_bank_items.remove(&source);
    let tab_info = &mut sim.guild_bank_tabs[index];
    if tab_info.remaining_withdrawals > 0 {
        tab_info.remaining_withdrawals -= 1;
    }
    sim.events.push_simple("GUILDBANKBAGSLOTS_CHANGED");
}
