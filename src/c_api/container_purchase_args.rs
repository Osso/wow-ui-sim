//! R88k.2 ordinary argument conversions. Secret access uses the VM's existing
//! untainted-access policy, not a claim about unknown native policy writers.
use super::container_purchase::USAGE;
use crate::lua_bridge::stack_val;
use rilua::table_security::unwrap_secret;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

fn argument_error(state: &LuaState, index: i32, reason: &str) -> rilua::LuaError {
    if state.call_stack.is_empty() {
        return rilua::runtime_error(format!("bad argument #{index} ({reason})"));
    }
    rilua::stdlib::arg_error(state, index as usize, reason)
}

fn required(state: &LuaState, index: i32, usage: &str) -> LuaResult<Val> {
    let original = stack_val(state, index);
    if matches!(original, Val::Nil) {
        return Err(argument_error(state, index, usage));
    }
    unwrap_secret(state, original).map_err(|_| argument_error(state, index, &format!(
        "{usage}. Secret values are only allowed during untainted execution for this argument."
    )))
}

fn numeric(state: &LuaState, index: i32, min: f64, max: f64, usage: &str) -> LuaResult<f64> {
    let value = required(state, index, usage)?;
    let number = match value {
        Val::Num(n) => Some(n),
        Val::Str(r) => state
            .gc
            .string_arena
            .get(r)
            .and_then(|s| super::parse_numeric_string(s.data())),
        _ => None,
    };
    number.filter(|n| (min..=max).contains(n)).ok_or_else(|| {
        argument_error(
            state,
            index,
            &format!("outside of expected range {min:.0} to {max:.0} - {usage}"),
        )
    })
}

pub(super) type PurchaseSlot = (i32, i32, bool);

fn read_slot(state: &LuaState, equipped_index: i32, usage: &str) -> LuaResult<PurchaseSlot> {
    let container = numeric(state, 1, f64::from(i32::MIN), f64::from(i32::MAX), usage)?;
    let container = (container.trunc() as i32).wrapping_sub(1);
    let slot = (numeric(state, 2, 0.0, f64::from(u32::MAX), usage)? - 1.0).trunc() as i64 as i32;
    let equipped = !matches!(
        required(state, equipped_index, usage)?,
        Val::Nil | Val::Bool(false)
    );
    Ok((container, slot, equipped))
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(super) fn read_refund(state: &LuaState) -> LuaResult<PurchaseSlot> {
    const USAGE: &str =
        "Usage: C_Container.ContainerRefundItemPurchase(containerIndex, slotIndex [, isEquipped])";
    let equipped = unwrap_secret(state, stack_val(state, 3))?;
    let equipped = !matches!(equipped, Val::Nil | Val::Bool(false));
    let container = if equipped && matches!(stack_val(state, 1), Val::Nil) {
        0
    } else {
        numeric(state, 1, f64::from(i32::MIN), f64::from(i32::MAX), USAGE)? as i32
    };
    let slot = numeric(state, 2, 1.0, f64::from(i32::MAX), USAGE)? as i32;
    Ok((container.wrapping_sub(1), slot - 1, equipped))
}

pub(super) fn read(state: &LuaState) -> LuaResult<PurchaseSlot> {
    read_slot(state, 3, USAGE)
}

pub(super) fn read_component(state: &LuaState, api: &str) -> LuaResult<(PurchaseSlot, usize)> {
    let usage =
        format!("Usage: C_Container.{api}(containerIndex, slotIndex, itemIndex, isEquipped)");
    let slot = read_slot(state, 4, &usage)?;
    let ordinal = numeric(state, 3, 1.0, f64::from(u32::MAX), &usage)?;
    Ok((slot, ordinal.trunc() as usize - 1))
}
