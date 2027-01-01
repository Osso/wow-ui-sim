//! Forever Glue name-reservation status supplied by the feature-status input.

use crate::lua_api::WowLuaEnv;
use rilua::LuaApiMut;
use rilua::Val;
use sim_system::lua_api::globals::real::name_reservation::GLOBAL_NAME;
use sim_system::lua_api::globals::real::name_reservation::is_name_reservation_only;

/// Apply the one-byte name-reservation value from Forever's Glue feature status.
pub fn set_feature_status(env: &WowLuaEnv, status_byte: u8) {
    env.state.borrow_mut().name_reservation_feature_status = status_byte;
}

pub(crate) fn update_screen_registration(env: &WowLuaEnv, is_glue: bool) {
    let mut lua = env.lua.borrow_mut();
    let registration = if is_glue {
        LuaApiMut::register_function(&mut *lua, GLOBAL_NAME, is_name_reservation_only)
    } else {
        LuaApiMut::set_global_val(&mut *lua, GLOBAL_NAME, Val::Nil)
    };
    registration.expect("register Forever Glue IsNameReservationOnly");
}
