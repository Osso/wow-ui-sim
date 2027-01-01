//! GamePadDocumentation.lua:348–459 (Forever): configuration record shapes.
use super::ConfigId;
use crate::lua_api::methods::{table_get, val_to_string};
use rilua::table_security::{TableAccess, check_table_access, unwrap_secret};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val, runtime_error};
use serde_json::{Map, Value};

fn expect_table(state: &LuaState, value: Val) -> LuaResult<GcRef<Table>> {
    let Val::Table(table) = unwrap_secret(state, value)? else {
        return Err(runtime_error("expected gamepad configuration table"));
    };
    check_table_access(state, table, None, TableAccess::Index)?;
    Ok(table)
}

fn field(state: &mut LuaState, table: GcRef<Table>, name: &str) -> LuaResult<Val> {
    let value = table_get(state, Val::Table(table), name);
    unwrap_secret(state, value)
}

pub(super) fn read_string(state: &LuaState, value: Val) -> LuaResult<String> {
    let value = unwrap_secret(state, value)?;
    if matches!(value, Val::Str(_)) {
        if let Some(text) = val_to_string(state, value) {
            return Ok(text);
        }
    }
    Err(runtime_error("expected gamepad string"))
}

pub(super) fn read_number(state: &LuaState, value: Val) -> LuaResult<f64> {
    match unwrap_secret(state, value)? {
        Val::Num(value) if value.is_finite() => Ok(value),
        _ => Err(runtime_error("expected finite gamepad number")),
    }
}

fn optional_id(state: &LuaState, value: Val) -> LuaResult<Option<u32>> {
    if value == Val::Nil {
        return Ok(None);
    }
    let number = read_number(state, value)?;
    if number.fract() != 0.0 || !(0.0..=f64::from(u32::MAX)).contains(&number) {
        return Err(runtime_error("invalid gamepad configuration ID"));
    }
    Ok(Some(number as u32))
}

pub(super) fn read_id(state: &mut LuaState, value: Val) -> LuaResult<ConfigId> {
    let table = expect_table(state, value)?;
    let vendor = field(state, table, "vendorID")?;
    let product = field(state, table, "productID")?;
    Ok(ConfigId {
        vendor_id: optional_id(state, vendor)?,
        product_id: optional_id(state, product)?,
    })
}

pub(super) fn read_color(state: &mut LuaState, value: Val) -> LuaResult<[f64; 3]> {
    let table = expect_table(state, value)?;
    let mut result = [0.0; 3];
    for (channel, name) in result.iter_mut().zip(["r", "g", "b"]) {
        let value = field(state, table, name)?;
        *channel = read_number(state, value)?;
    }
    Ok(result)
}

#[derive(Clone, Copy)]
enum FieldType {
    String,
    Number,
}

use FieldType::{Number, String as Text};
type Fields = &'static [(&'static str, FieldType, bool)];

const CONFIG_FIELDS: Fields = &[
    ("name", Text, false),
    ("comment", Text, false),
    ("labelStyle", Text, false),
];
const RAW_BUTTON: Fields = &[
    ("rawIndex", Number, true),
    ("button", Text, false),
    ("axis", Text, false),
    ("axisValue", Number, false),
    ("comment", Text, false),
];
const RAW_AXIS: Fields = &[
    ("rawIndex", Number, true),
    ("axis", Text, false),
    ("comment", Text, false),
];
const AXIS: Fields = &[
    ("axis", Text, true),
    ("shift", Number, false),
    ("scale", Number, false),
    ("deadzone", Number, false),
    ("buttonThreshold", Number, false),
    ("buttonPos", Text, false),
    ("buttonNeg", Text, false),
    ("comment", Text, false),
];
const STICK: Fields = &[
    ("stick", Text, true),
    ("axisX", Text, false),
    ("axisY", Text, false),
    ("deadzone", Number, false),
    ("deadzoneX", Number, false),
    ("deadzoneY", Number, false),
    ("comment", Text, false),
];

pub(super) fn read_config(state: &mut LuaState, value: Val) -> LuaResult<(ConfigId, Value)> {
    let table = expect_table(state, value)?;
    let id_value = field(state, table, "configID")?;
    let id = read_id(state, id_value)?;
    let mut record = read_fields(state, table, CONFIG_FIELDS)?;
    let mut id_fields = Map::new();
    if let Some(vendor) = id.vendor_id {
        id_fields.insert("vendorID".into(), vendor.into());
    }
    if let Some(product) = id.product_id {
        id_fields.insert("productID".into(), product.into());
    }
    record.insert("configID".into(), Value::Object(id_fields));
    for (name, fields) in [
        ("rawButtonMappings", RAW_BUTTON),
        ("rawAxisMappings", RAW_AXIS),
        ("axisConfigs", AXIS),
        ("stickConfigs", STICK),
    ] {
        let array = field(state, table, name)?;
        let rows = read_array(state, array, fields)?;
        record.insert(name.into(), Value::Array(rows));
    }
    Ok((id, Value::Object(record)))
}

fn read_fields(
    state: &mut LuaState,
    table: GcRef<Table>,
    fields: Fields,
) -> LuaResult<Map<String, Value>> {
    let mut result = Map::new();
    for &(name, kind, required) in fields {
        let value = field(state, table, name)?;
        if value == Val::Nil && !required {
            continue;
        }
        let decoded = match kind {
            FieldType::String => Value::String(read_string(state, value)?),
            FieldType::Number => Value::from(read_number(state, value)?),
        };
        result.insert(name.into(), decoded);
    }
    Ok(result)
}

fn read_array(state: &mut LuaState, value: Val, fields: Fields) -> LuaResult<Vec<Value>> {
    let table = expect_table(state, value)?;
    let mut result = Vec::new();
    for index in 1_i64.. {
        let value = state
            .gc
            .tables
            .get(table)
            .ok_or_else(|| runtime_error("gamepad table has been collected"))?
            .get_int(index);
        if value == Val::Nil {
            break;
        }
        let row = expect_table(state, value)?;
        result.push(Value::Object(read_fields(state, row, fields)?));
    }
    Ok(result)
}
