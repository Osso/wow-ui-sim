//! Values of a captured Lua table. An absent field and a field of another type are the same.

use crate::lua_api::WowLuaEnv;
use crate::lua_api::globals::missing_surface::encoding_util::lua_value_to_json;
use rilua::LuaApiMut;
use serde_json::Value;

pub(super) fn read_domain(env: &WowLuaEnv, name: &str) -> crate::Result<Value> {
    let value = super::snapshot_domain(env, name)?;
    lua_value_to_json(env.rilua_mut().state_mut(), value)
        .ok_or_else(|| crate::Error::Other(format!("ServerSnapshot {name}: unreadable value")))
}
