//! Retail and Forever aura-instance tooltip input boundaries.
//! Forever lookup semantics are inferred; restricted aura output remains unmodeled.

use crate::lua_api::globals::missing_surface::tooltip_info::{
    tooltip_for_aura_instance, tooltip_for_selected_indexed_aura,
};
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::table_security::unwrap_secret;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

/// Publish getters into the profile's native `C_TooltipInfo` namespace.
pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail => {
            // Retail's verified C_TooltipInfo registration marks this getter secure-only.
            super::register_namespace_function_with_flags(
                state,
                "C_TooltipInfo",
                "GetUnitPrivateAura",
                get_private_aura,
                2,
            )?;
        }
        crate::client_profile::ClientProfile::WowForever => {
            table_set_rust_fn_static(state, namespace, "GetUnitPrivateAura", get_private_aura)?;
        }
        _ => {}
    }
    table_set_rust_fn_static(state, namespace, "GetUnitAuraByAuraInstanceID", get_aura)?;
    table_set_rust_fn_static(state, namespace, "GetUnitBuffByAuraInstanceID", get_buff)?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetUnitDebuffByAuraInstanceID",
        get_debuff,
    )?;
    Ok(())
}

// INFERRED (R88cd pending): the selected private-aura consumer supplies a unit
// token and aura instance ID; reuse the Retail unit-aura tooltip line producer.
fn get_private_aura(state: &mut LuaState) -> LuaResult<u32> {
    let api_name = "C_TooltipInfo.GetUnitPrivateAura";
    super::unit_aura_access::require_unit_aura_access(state, api_name)?;
    let unit_value = unwrap_secret(state, stack_val(state, 1))?;
    let instance_value = unwrap_secret(state, stack_val(state, 2))?;
    let unit = val_to_string(state, unit_value).ok_or_else(|| {
        rilua::runtime_error(format!("{api_name}: argument 1 requires a UTF-8 string"))
    })?;
    let instance_id = parse_instance_id(instance_value, api_name)?;
    let aura = borrow_state(state)?
        .private_aura_data
        .aura_data_by_unit
        .get(&unit)
        .and_then(|auras| auras.get(&instance_id))
        .map(|entry| entry.aura.clone());
    let tooltip = tooltip_for_selected_indexed_aura(state, aura);
    state.push(tooltip);
    Ok(1)
}

fn get_aura(state: &mut LuaState) -> LuaResult<u32> {
    push_tooltip(state, "C_TooltipInfo.GetUnitAuraByAuraInstanceID", None)
}

fn get_buff(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::auras::AuraFilter;
    push_tooltip(
        state,
        "C_TooltipInfo.GetUnitBuffByAuraInstanceID",
        Some(AuraFilter::Helpful),
    )
}

fn get_debuff(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::globals::auras::AuraFilter;
    push_tooltip(
        state,
        "C_TooltipInfo.GetUnitDebuffByAuraInstanceID",
        Some(AuraFilter::Harmful),
    )
}

fn push_tooltip(
    state: &mut LuaState,
    api_name: &str,
    filter: Option<crate::lua_api::globals::auras::AuraFilter>,
) -> LuaResult<u32> {
    super::unit_aura_access::require_unit_aura_access(state, api_name)?;
    let arguments = authenticate_arguments(state, api_name)?;
    let unit = val_to_string(state, arguments[0]).ok_or_else(|| {
        rilua::runtime_error(format!("{api_name}: argument 1 requires a UTF-8 string"))
    })?;
    let instance_id = parse_instance_id(arguments[1], api_name)?;
    // INFERRED (tooltip-317): only GetUnitAuraByAuraInstanceID declares a
    // filter argument; it restricts the selected instance through the shared
    // filter vocabulary (MAW/EXTERNAL_DEFENSIVE match no modelled aura).
    // The buff/debuff getters have no filter argument and keep their polarity.
    // A present non-string filter on the aura getter is rejected like the
    // indexed-aura reader.
    let expected_filter = match filter {
        Some(expected) => Some(expected),
        None => filter_polarity(state, arguments[2], api_name)?,
    };
    let tooltip = tooltip_for_aura_instance(state, &unit, instance_id, expected_filter);
    // The bridge returns Val; publish immediately without another VM allocation.
    state.push(tooltip);
    Ok(1)
}

fn filter_polarity(
    state: &LuaState,
    value: Val,
    api_name: &str,
) -> LuaResult<Option<crate::lua_api::globals::auras::AuraFilter>> {
    if value.is_nil() {
        return Ok(None);
    }
    let filter = val_to_string(state, value).ok_or_else(|| {
        rilua::runtime_error(format!("{api_name}: argument 3 requires a UTF-8 string"))
    })?;
    Ok(Some(crate::lua_api::globals::auras::filter_from_str(
        &filter,
    )))
}

fn authenticate_arguments(state: &LuaState, api_name: &str) -> LuaResult<[Val; 3]> {
    let mut arguments = [Val::Nil; 3];
    for (offset, argument) in arguments.iter_mut().enumerate() {
        let position = offset as i32 + 1;
        *argument = unwrap_secret(state, stack_val(state, position)).map_err(|error| {
            rilua::runtime_error(format!("{api_name}: argument {position}: {error}"))
        })?;
    }
    Ok(arguments)
}

fn parse_instance_id(value: Val, api_name: &str) -> LuaResult<i32> {
    if let Val::Num(number) = value {
        if is_exact_i32(number) {
            return Ok(number as i32);
        }
    }
    Err(rilua::runtime_error(format!(
        "{api_name}: argument 2 requires a finite integral i32 number"
    )))
}

fn is_exact_i32(number: f64) -> bool {
    number.is_finite() && f64::from(number as i32) == number
}
