//! Retail, PTR and Forever aura-instance tooltip input boundaries.
//! Forever lookup semantics are inferred; restricted aura output remains unmodeled.

use crate::lua_api::globals::missing_surface::tooltip_info::{
    tooltip_for_aura_instance, tooltip_for_selected_indexed_aura,
};
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_bridge::{stack_val, table_set_rust_fn_static, table_set_rust_fn_unpaired};
use rilua::table_security::unwrap_secret;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};

/// Give PTR a secure `C_TooltipInfo` of its own. Each getter that registers after this call
/// reaches both tables; `GetUnitPrivateAura` is only in the secure one, as in PTR 12.1.7.
/// Remove this, and its exception in `secure_env_global_snapshot`, when PTR has the full secure
/// publication of Retail.
#[cfg(feature = "client-ptr")]
pub(crate) fn link_ptr_secure_table(state: &mut LuaState, ordinary: GcRef<Table>) -> LuaResult<()> {
    let secure = super::ensure_secure_namespace(state, "C_TooltipInfo")?;
    crate::lua_bridge::set_namespace_peer(state, ordinary, secure)
}

/// Publish getters into the profile's native `C_TooltipInfo` namespace.
pub(crate) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Retail => {
            // VERIFIED on Retail and PTR 12.1.7: the registration marks this getter secure-only.
            super::register_namespace_function_with_flags(
                state,
                "C_TooltipInfo",
                "GetUnitPrivateAura",
                get_private_aura,
                2,
            )?;
        }
        crate::client_profile::ClientProfile::Ptr => {
            let secure = super::ensure_secure_namespace(state, "C_TooltipInfo")?;
            table_set_rust_fn_unpaired(state, secure, "GetUnitPrivateAura", get_private_aura)?;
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
    push_tooltip(
        state,
        "C_TooltipInfo.GetUnitBuffByAuraInstanceID",
        Some(true),
    )
}

fn get_debuff(state: &mut LuaState) -> LuaResult<u32> {
    push_tooltip(
        state,
        "C_TooltipInfo.GetUnitDebuffByAuraInstanceID",
        Some(false),
    )
}

fn push_tooltip(state: &mut LuaState, api_name: &str, helpful: Option<bool>) -> LuaResult<u32> {
    super::unit_aura_access::require_unit_aura_access(state, api_name)?;
    let arguments = authenticate_arguments(state, api_name)?;
    let unit = val_to_string(state, arguments[0]).ok_or_else(|| {
        rilua::runtime_error(format!("{api_name}: argument 1 requires a UTF-8 string"))
    })?;
    let instance_id = parse_instance_id(arguments[1], api_name)?;
    // VERIFIED (private-tooltipQ24-20261212/answer.md:17): arg3 is read into
    // arguments.filter and passed to the native builder. Forward the
    // authenticated filter to the builder; mismatch effect stays UNKNOWN
    // (answer.md:19) and both-polarity generic results are preserved, so
    // forwarding changes no behavior.
    let forwarded_filter = val_to_string(state, arguments[2]);
    let tooltip = tooltip_for_aura_instance(
        state,
        &unit,
        instance_id,
        helpful,
        forwarded_filter.as_deref(),
    );
    // The bridge returns Val; publish immediately without another VM allocation.
    state.push(tooltip);
    Ok(1)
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
