//! `C_PrototypeDialog` of Retail, PTR and Forever (clean room 649).
//!
//! VERIFIED: both functions only check their arguments. They return nothing, look up no dialog and
//! send no event.

use super::helpers::ensure_namespace;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::lua_api::globals::real::usage_errors::usage_error;

const MAX_INSTANCE_ID: f64 = u32::MAX as f64;
const MAX_OPTION_INDEX: f64 = u8::MAX as f64;

pub fn register(state: &mut LuaState) -> LuaResult<()> {
    let namespace = ensure_namespace(state, "C_PrototypeDialog")?;
    table_set_rust_fn_static(state, namespace, "EnsureRemoved", ensure_removed)?;
    table_set_rust_fn_static(state, namespace, "SelectOption", select_option)
}

fn ensure_removed(state: &mut LuaState) -> LuaResult<u32> {
    check_arguments(state, &[MAX_INSTANCE_ID], "EnsureRemoved(instanceID)")
}

fn select_option(state: &mut LuaState) -> LuaResult<u32> {
    check_arguments(
        state,
        &[MAX_INSTANCE_ID, MAX_OPTION_INDEX],
        "SelectOption(instanceID, optionIndex)",
    )
}

/// The ranges are VERIFIED. INFERRED: each argument that does not fit raises the usage text.
fn check_arguments(state: &mut LuaState, limits: &[f64], usage: &str) -> LuaResult<u32> {
    let wrong = limits.iter().zip(1..).find(|(limit, position)| {
        !matches!(stack_val(state, *position), Val::Num(number) if (0.0..=**limit).contains(&number.trunc()))
    });
    if let Some((_, position)) = wrong {
        return Err(usage_error(
            state,
            position,
            &format!("Usage: C_PrototypeDialog.{usage}"),
        ));
    }
    Ok(0)
}
