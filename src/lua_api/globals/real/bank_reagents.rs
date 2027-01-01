use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::WowLuaEnv;
use rilua::LuaApiMut;
use rilua::Val;
use sim_items::lua_api::globals::real::bank_reagents::query;
pub(crate) use sim_items::lua_api::globals::real::bank_reagents::register;

/// Apply Forever's Game installer surface to the selected screen.
pub(crate) fn update_screen_registration(env: &WowLuaEnv, is_glue: bool) {
    if ACTIVE != ClientProfile::WowForever {
        return;
    }

    let mut lua = env.lua.borrow_mut();
    let registration = if is_glue {
        LuaApiMut::set_global_val(&mut *lua, "ReagentsFromBankAllowed", Val::Nil)
    } else {
        LuaApiMut::register_function(&mut *lua, "ReagentsFromBankAllowed", query)
    };
    registration.expect("register ReagentsFromBankAllowed for the selected screen");
}
