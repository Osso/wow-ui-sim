//! Integer fields in the original Retail v1 custom-set importer.

use crate::lua_api::methods::create_table;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(ACTIVE, ClientProfile::WowForever | ClientProfile::Mists) {
        // TransmogDocumentation.lua:26. INFERRED shared v1 serialization.
        let table = super::ensure_namespace(state, "C_Transmog")?;
        return crate::lua_bridge::table_set_rust_fn_static(
            state,
            table,
            "ExtractTransmogIDList",
            extract_ids,
        );
    }
    if !crate::client_profile::registers_retail_12_1_models() {
        return Ok(());
    }
    // Retail TransmogDocumentation.lua:26–38.
    super::register_namespace_function_from_r88y(
        state,
        "C_Transmog",
        "ExtractTransmogIDList",
        extract_ids,
    )
}

fn extract_ids(state: &mut LuaState) -> LuaResult<u32> {
    let text = String::from_stack(state, 1)?;
    let ids = text
        .split(',')
        .map(parse_field)
        .collect::<Result<Vec<_>, _>>();
    let result = create_table(state);
    state.push(result);
    for (index, id) in ids.unwrap_or_default().into_iter().enumerate() {
        super::helpers::set_table_array(state, result, index as i64 + 1, Val::Num(f64::from(id)));
    }
    Ok(1)
}

fn parse_field(field: &str) -> Result<i32, std::num::ParseIntError> {
    // VERIFIED (Retail 70688, R88h216): immediate hex prefix selects radix 16;
    // both forms append the low 32 bits. Malformed-input recovery is UNKNOWN.
    match field
        .strip_prefix("0x")
        .or_else(|| field.strip_prefix("0X"))
    {
        Some(hex) if hex.bytes().all(|byte| byte.is_ascii_hexdigit()) => {
            u32::from_str_radix(hex, 16).map(|id| id as i32)
        }
        _ => field.parse::<i32>(),
    }
}
