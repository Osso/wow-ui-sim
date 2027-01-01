use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// INFERRED (R88h145 and Retail audit 8): a completed bag batch queues an
/// independent recipe-list refresh in the original Retail and Forever panels. INFERRED (clean room
/// request 635): a bag change does the same for the open profession of the Classic clients.
pub fn schedule_after_bag_update(state: &LuaState, event: &str) -> LuaResult<()> {
    use crate::client_profile::ACTIVE;
    let bag_event = if ACTIVE.shares_retail_12_api() {
        "BAG_UPDATE_DELAYED"
    } else {
        "BAG_UPDATE"
    };
    if event != bag_event {
        return Ok(());
    }
    let mut sim = borrow_state_mut(state)?;
    if sim.crafting.active_base_profession_id.is_some() {
        sim.crafting.recipe_bag_update_pending = true;
    }
    Ok(())
}
