use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_system::c_api::ptr_functions::register;

/// The answers of the server and of the shop to the requests before this call.
pub(crate) fn deliver_replies(state: &mut LuaState) -> LuaResult<()> {
    super::talebound::deliver_replies(state)?;
    super::c_catalog_shop_products::deliver_balances(state)
}
