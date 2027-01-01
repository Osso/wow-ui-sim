use crate::c_api::store_vas_model::StoreVasRequest;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub fn advance_request_sequence(state: &mut LuaState) -> LuaResult<u64> {
    let mut sim = borrow_state_mut(state)?;
    let sequence = &mut sim.store_glue.request_sequence;
    *sequence = sequence
        .checked_add(1)
        .expect("Store request observation counter exhausted");
    Ok(*sequence)
}

pub fn submit_if_connected(state: &mut LuaState, request: StoreVasRequest) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if sim.store_glue.connection_present {
        sim.store_glue
            .store_secure
            .vas
            .submitted_requests
            .push(request);
    }
    Ok(())
}
