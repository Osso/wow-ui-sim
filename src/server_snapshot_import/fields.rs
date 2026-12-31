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

/// The rows with a positive index, in its order.
pub(super) fn entries(table: &Value) -> Vec<(u32, &Value)> {
    let mut rows: Vec<_> = table
        .as_object()
        .into_iter()
        .flatten()
        .filter_map(|(key, row)| Some((key.parse().ok().filter(|index| *index > 0)?, row)))
        .collect();
    rows.sort_by_key(|(index, _)| *index);
    rows
}

pub(super) fn number(value: &Value) -> Option<f64> {
    value.as_f64()
}

/// A positive identifier.
pub(super) fn id(value: &Value) -> Option<u32> {
    let range = 1.0..=f64::from(u32::MAX);
    number(value)
        .filter(|number| number.fract() == 0.0 && range.contains(number))
        .map(|number| number as u32)
}

/// Text, or a number as the text that Lua makes of it (a file ID of an icon).
pub(super) fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Number(_) => number(value).map(|number| number.to_string()),
        _ => None,
    }
}

pub(super) fn flag(value: &Value) -> bool {
    value.as_bool().unwrap_or_default()
}
