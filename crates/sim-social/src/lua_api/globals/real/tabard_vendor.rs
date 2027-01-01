use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use crate::lua_bridge::TableBuilder;
use rilua::{LuaApiMut, LuaResult, Val, vm::state::LuaState};
pub(crate) use sim_base::lua_api::globals::real::tabard_vendor::TabardVendorState;

pub fn register(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetTabardCreationCost", read_cost)
}

pub fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetTabardVendorScenario", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let guild = bool::from_stack(state, 1)?;
    let can_save = bool::from_stack(state, 2)?;
    let upper = u32::from_stack(state, 3)?;
    let lower = u32::from_stack(state, 4)?;
    let mut emblems = vec![(upper, lower)];
    if let (Some(upper), Some(lower)) = (
        Option::<u32>::from_stack(state, 5)?,
        Option::<u32>::from_stack(state, 6)?,
    ) {
        emblems.push((upper, lower));
    }
    borrow_state_mut(state)?.tabard_vendor = TabardVendorState {
        guild,
        can_save,
        emblems,
        selected: 0,
    };
    Ok(0)
}

fn read_cost(state: &mut LuaState) -> LuaResult<u32> {
    // VERIFIED R88h163: Retail and Forever return 100,000 copper. INFERRED for Mists,
    // Era, Anniversary and Wrath.
    state.push(Val::Num(100_000.0));
    Ok(1)
}
