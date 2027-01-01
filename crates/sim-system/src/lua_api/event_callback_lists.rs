#[cfg(not(feature = "client-wrath"))]
use rilua::Val;
#[cfg(not(feature = "client-wrath"))]
use rilua::vm::state::LuaState;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::event_callback_lists::CallbackList;
#[cfg(not(feature = "client-wrath"))]
use sim_base::lua_api::event_callback_lists::Change;
#[cfg(not(feature = "client-wrath"))]
use sim_base::lua_api::event_callback_lists::change_list;
#[cfg(not(feature = "client-wrath"))]
use sim_base::lua_api::event_callback_lists::find_list;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::event_callback_lists::is_event_callback;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::lua_api::event_callback_lists::register;

#[cfg(not(feature = "client-wrath"))]
pub(crate) fn unregister(state: &mut LuaState, target: &CallbackList<'_>, callback: Val) {
    if let Some(list) = find_list(state, target) {
        change_list(state, list, Change::Remove(callback));
    }
}
