//! Secret, protected, and anchoring restriction methods.
//!
//! Explicit masks track declarations. Forever's context-access query uses the
//! ObjectSecurity mask for its return, but does not enforce other methods.

use crate::lua_api::frame::methods::methods_helpers::frame_blocks_protected_state;
#[cfg(any(feature = "forbidden-aspects", not(feature = "retail-12-0-5")))]
#[cfg(any(feature = "forbidden-aspects", not(feature = "retail-12-0-5")))]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::{borrow_state, frame_id_from_stack};
#[cfg(any(feature = "forbidden-aspects", not(feature = "retail-12-0-5")))]
#[cfg(any(feature = "forbidden-aspects", not(feature = "retail-12-0-5")))]
use crate::lua_bridge::FromStack;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
#[cfg(feature = "forbidden-aspects")]
use rilua::runtime_error;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
use rilua::{LuaResult, Val};
pub(crate) use sim_base::lua_api::frame::methods::misc::secret::BAR_VALUE_SECRET_ASPECT;

const OBJECT_SECRET_ASPECT: u32 = 1;
pub(crate) const TEXT_SECRET_ASPECT: u32 = 8;

pub fn register(state: &mut LuaState, mt: GcRef<Table>) -> LuaResult<()> {
    #[cfg(feature = "forbidden-aspects")]
    table_set_rust_fn_static(state, mt, "AddSecretAspect", add_secret_aspect)?;
    table_set_rust_fn_static(state, mt, "HasAnySecretAspect", has_any_secret_aspect)?;
    table_set_rust_fn_static(state, mt, "HasSecretAspect", has_secret_aspect)?;
    table_set_rust_fn_static(state, mt, "HasSecretValues", has_secret_values)?;
    table_set_rust_fn_static(state, mt, "IsAnchoringRestricted", is_anchoring_restricted)?;
    table_set_rust_fn_static(state, mt, "IsAnchoringSecret", is_anchoring_secret)?;
    table_set_rust_fn_static(
        state,
        mt,
        "IsPreventingSecretValues",
        is_preventing_secret_values,
    )?;
    table_set_rust_fn_static(state, mt, "IsProtected", is_protected)?;
    #[cfg(feature = "client-wowforever")]
    table_set_rust_fn_static(
        state,
        mt,
        "CanBeAccessedInContext",
        can_be_accessed_in_context,
    )?;
    #[cfg(not(feature = "retail-12-0-5"))]
    table_set_rust_fn_static(
        state,
        mt,
        "SetPreventSecretValues",
        set_prevent_secret_values,
    )?;
    Ok(())
}

#[cfg(feature = "forbidden-aspects")]
pub fn add_secret_aspect(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let aspect = u32::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    let frame = sim
        .widgets
        .get_mut(id)
        .ok_or_else(|| runtime_error("invalid frame"))?;
    #[cfg(all(feature = "retail-12-1-5", feature = "retail-12-1-0"))]
    if frame.prevent_secret_values {
        // VERIFIED WM61 S6: Retail prevention blocks a new recorded aspect mark.
        return Ok(0);
    }
    frame.explicit_secret_aspects |= aspect;
    Ok(0)
}

pub fn has_any_secret_aspect(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let val = frame_secret_aspects(&borrow_state(state)?.widgets, id) != 0;
    state.push(Val::Bool(val));
    Ok(1)
}

pub fn has_secret_aspect(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let aspect = match stack_val(state, 2) {
        Val::Num(n) => u32::try_from(n as i64).ok(),
        _ => None,
    };
    let mask = frame_secret_aspects(&borrow_state(state)?.widgets, id);
    let result = aspect.is_some_and(|aspect| mask & aspect != 0);
    state.push(Val::Bool(result));
    Ok(1)
}

pub fn has_secret_values(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let val = borrow_state(state)?
        .widgets
        .get(id)
        .is_some_and(|frame| frame.prevent_secret_values || frame.explicit_secret_aspects != 0);
    state.push(Val::Bool(val));
    Ok(1)
}

pub fn is_anchoring_restricted(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let val = { frame_is_anchoring_restricted(&borrow_state(state)?.widgets, id) };
    state.push(Val::Bool(val));
    Ok(1)
}

pub fn is_anchoring_secret(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let val = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).is_some_and(|frame| {
            if uses_recorded_secret_state() {
                frame.is_anchoring_secret
            } else {
                frame.prevent_secret_values
            }
        })
    };
    state.push(Val::Bool(val));
    Ok(1)
}

pub fn is_preventing_secret_values(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let val = {
        borrow_state(state)?
            .widgets
            .get(id)
            .map(|f| f.prevent_secret_values)
            .unwrap_or(false)
    };
    state.push(Val::Bool(val));
    Ok(1)
}

/// IsProtected() -> broad, explicit
pub fn is_protected(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (protected, explicit) = {
        let sim = borrow_state(state)?;
        (
            frame_blocks_protected_state(&sim.widgets, id),
            sim.widgets.get(id).is_some_and(|frame| frame.is_protected),
        )
    };
    state.push(Val::Bool(protected));
    state.push(Val::Bool(explicit));
    Ok(2)
}

#[cfg(not(feature = "retail-12-0-5"))]
pub fn set_prevent_secret_values(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let prevent = bool::from_stack(state, 2)?;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut(id) {
        frame.prevent_secret_values = prevent;
    }
    Ok(0)
}

#[cfg(feature = "client-wowforever")]
fn can_be_accessed_in_context(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::lua_api::methods::frame_id_from_stack_unrestricted(state, 1)?;
    let secure = rilua::api::state_is_secure(state);
    let (accessible, secret) = {
        let sim = borrow_state(state)?;
        let frame = sim
            .widgets
            .get(id)
            .ok_or_else(|| rilua::runtime_error("invalid frame"))?;
        let aura_restriction_active = crate::c_api::unit_aura_access::aura_access_mask_active(
            &sim,
            frame.access_restrictions,
        );
        let frame_denies_access = frame.forbidden || aura_restriction_active;
        let accessible = secure || !frame_denies_access;
        (
            accessible,
            frame_secret_aspects(&sim.widgets, id) & OBJECT_SECRET_ASPECT != 0,
        )
    };
    let result = if secret {
        rilua::table_security::wrap_host_secret_bool(state, accessible)
    } else {
        Val::Bool(accessible)
    };
    state.push(result);
    Ok(1)
}

fn frame_secret_aspects(widgets: &crate::widget::WidgetRegistry, id: u64) -> u32 {
    let Some(frame) = widgets.get(id) else {
        return 0;
    };
    // WM61 S6: prevention/protection are not recorded secret aspects.
    if uses_recorded_secret_state() {
        return frame.explicit_secret_aspects;
    }
    let derived = if frame.prevent_secret_values || frame.forbidden || frame.is_protected {
        OBJECT_SECRET_ASPECT
    } else {
        0
    };
    frame.explicit_secret_aspects | derived
}

/// A secret argument marks the aspect of the widget (`SecretArgumentsAddAspect`).
pub(crate) fn mark_secret_aspect(state: &LuaState, id: u64, aspect: u32) -> LuaResult<()> {
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    let frame = sim
        .widgets
        .get_mut(id)
        .ok_or_else(|| rilua::runtime_error("invalid frame"))?;
    if frame.prevent_secret_values {
        return Err(rilua::runtime_error("object prevents secret values"));
    }
    frame.explicit_secret_aspects |= aspect;
    Ok(())
}

pub(crate) fn uses_recorded_secret_state() -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr)
}

fn frame_is_anchoring_restricted(widgets: &crate::widget::WidgetRegistry, id: u64) -> bool {
    widgets
        .get(id)
        .map(|f| f.forbidden || f.is_protected)
        .unwrap_or(false)
}
