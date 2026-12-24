//! Script-object state for Fonts, which are tables but have no widget ID.

use super::{FontTableRef, reset_font_style};
use crate::lua_api::frame::methods::button_anchor_hierarchy::update_font_dependents;
use crate::lua_api::frame::methods::forbidden_aspects::{
    ensure_mask_allows_aspect, resolve_aspect,
};
use crate::lua_api::methods::{borrow_state, table_set_num};
use crate::lua_bridge::{FromStack, IntoStack, stack_val, table_set_rust_fn_static};
use crate::widget::FontProperties;
use rilua::vm::state::LuaState;
use rilua::vm::value::Userdata;
use rilua::{LuaResult, RustFn, Val, runtime_error};

const STATE_SLOT: f64 = 0.0;
const OBJECT_SECRETS: u32 = 1;

#[derive(Clone, Copy, Default)]
struct FontObjectState {
    access: u32,
    forbidden_aspects: u64,
    secret_aspects: u32,
    forbidden: bool,
}

pub(super) fn attach(state: &mut LuaState, font: FontTableRef) {
    let backing = Userdata::new(Box::new(FontObjectState::default()));
    let token = Val::Userdata(state.gc.alloc_userdata(backing));
    table_set_num(state, font, STATE_SLOT, token);
}

fn backing(state: &mut LuaState) -> LuaResult<&mut FontObjectState> {
    let Val::Table(font) = stack_val(state, 1) else {
        return Err(runtime_error("Font expected"));
    };
    let Some(Val::Userdata(token)) = state
        .gc
        .tables
        .get(font)
        .map(|table| table.get_int(STATE_SLOT as i64))
    else {
        return Err(runtime_error("Font expected"));
    };
    state
        .gc
        .userdata
        .get_mut(token)
        .and_then(|object| object.downcast_mut::<FontObjectState>())
        .ok_or_else(|| runtime_error("Font expected"))
}

pub(super) fn register(state: &mut LuaState, methods: FontTableRef) -> LuaResult<()> {
    let entries: &[(&str, RustFn)] = &[
        ("AddAccessRestrictions", add_access_restrictions),
        ("AddForbiddenAspects", add_forbidden_aspects),
        ("AddSecretAspect", add_secret_aspect),
        ("CanBeAccessedInContext", can_be_accessed_in_context),
        ("GetAccessRestrictions", get_access_restrictions),
        ("GetForbiddenAspects", get_forbidden_aspects),
        (
            "GetInheritableForbiddenAspects",
            get_inheritable_forbidden_aspects,
        ),
        ("GetObjectTable", get_object_table),
        ("HasAccessConstraints", has_access_constraints),
        ("HasAnyAccessRestrictions", has_any_access_restrictions),
        ("HasAnyForbiddenAspects", has_any_forbidden_aspects),
        ("HasAnySecretAspect", has_any_secret_aspect),
        ("HasSecretAspect", has_secret_aspect),
        ("HasSecretValues", has_secret_values),
        ("IsForbidden", is_forbidden),
        ("IsPreventingSecretValues", is_preventing_secret_values),
        ("SetForbidden", set_forbidden),
        ("SetToDefaults", set_to_defaults),
    ];
    for &(name, method) in entries {
        table_set_rust_fn_static(state, methods, name, method)?;
    }
    Ok(())
}

fn add_access_restrictions(state: &mut LuaState) -> LuaResult<u32> {
    let mask = u32::from_stack(state, 2)?;
    if rilua::api::state_is_secure(state) {
        backing(state)?.access |= mask;
    }
    Ok(0)
}

fn add_forbidden_aspects(state: &mut LuaState) -> LuaResult<u32> {
    let mask = u64::from(u32::from_stack(state, 2)?);
    if mask != 0 && rilua::api::state_is_secure(state) {
        let reset = resolve_aspect(state, "SetToDefaults")?;
        backing(state)?.forbidden_aspects |= mask | reset;
    }
    Ok(0)
}

fn add_secret_aspect(state: &mut LuaState) -> LuaResult<u32> {
    let aspect = u32::from_stack(state, 2)?;
    if rilua::api::state_is_secure(state) {
        backing(state)?.secret_aspects |= aspect;
    }
    Ok(0)
}

fn can_be_accessed_in_context(state: &mut LuaState) -> LuaResult<u32> {
    let font = *backing(state)?;
    let aura_denied = {
        let sim = borrow_state(state)?;
        crate::c_api::unit_aura_access::aura_access_mask_active(&sim, font.access)
    };
    let accessible = rilua::api::state_is_secure(state) || !(font.forbidden || aura_denied);
    return_security_value(state, Val::Bool(accessible))
}

fn return_security_value(state: &mut LuaState, value: Val) -> LuaResult<u32> {
    let aspects = effective_secret_aspects(state)?;
    let value = if aspects & OBJECT_SECRETS != 0 {
        rilua::table_security::wrap_secret(state, value)?
    } else {
        value
    };
    value.into_stack(state)
}

fn effective_secret_aspects(state: &mut LuaState) -> LuaResult<u32> {
    let font = backing(state)?;
    let implicit = cfg!(feature = "client-wowforever") && font.forbidden;
    Ok(font.secret_aspects | if implicit { OBJECT_SECRETS } else { 0 })
}

fn get_access_restrictions(state: &mut LuaState) -> LuaResult<u32> {
    let mask = backing(state)?.access;
    return_security_value(state, Val::Num(f64::from(mask)))
}

fn get_forbidden_aspects(state: &mut LuaState) -> LuaResult<u32> {
    let mask = backing(state)?.forbidden_aspects;
    return_security_value(state, Val::Num(mask as f64))
}

fn get_inheritable_forbidden_aspects(state: &mut LuaState) -> LuaResult<u32> {
    let path = u32::from_stack(state, 2)?;
    let layout = resolve_aspect(state, "UntrustedLayoutScriptExecution")?;
    let inheritable = match path {
        0 => {
            layout
                | resolve_aspect(state, "UntrustedScriptExecution")?
                | resolve_aspect(state, "AlwaysPropagateInput")?
        }
        1 => layout,
        _ => return Err(runtime_error("invalid ScriptObjectPropagationPath")),
    };
    let mask = backing(state)?.forbidden_aspects & inheritable;
    return_security_value(state, Val::Num(mask as f64))
}

fn get_object_table(state: &mut LuaState) -> LuaResult<u32> {
    backing(state)?;
    stack_val(state, 1).into_stack(state)
}

fn has_access_constraints(state: &mut LuaState) -> LuaResult<u32> {
    let font = backing(state)?;
    let constrained = font.forbidden || font.access != 0;
    return_security_value(state, Val::Bool(constrained))
}

fn has_any_access_restrictions(state: &mut LuaState) -> LuaResult<u32> {
    let filter = Option::<u32>::from_stack(state, 2)?.unwrap_or(u32::MAX);
    let found = backing(state)?.access & filter != 0;
    return_security_value(state, Val::Bool(found))
}

fn has_any_forbidden_aspects(state: &mut LuaState) -> LuaResult<u32> {
    let filter = u64::from(Option::<u32>::from_stack(state, 2)?.unwrap_or(u32::MAX));
    let found = backing(state)?.forbidden_aspects & filter != 0;
    return_security_value(state, Val::Bool(found))
}

fn has_any_secret_aspect(state: &mut LuaState) -> LuaResult<u32> {
    let found = effective_secret_aspects(state)? != 0;
    return_security_value(state, Val::Bool(found))
}

fn has_secret_aspect(state: &mut LuaState) -> LuaResult<u32> {
    let filter = u32::from_stack(state, 2)?;
    let found = effective_secret_aspects(state)? & filter != 0;
    return_security_value(state, Val::Bool(found))
}

fn has_secret_values(state: &mut LuaState) -> LuaResult<u32> {
    let found = backing(state)?.secret_aspects != 0;
    return_security_value(state, Val::Bool(found))
}

fn is_forbidden(state: &mut LuaState) -> LuaResult<u32> {
    let forbidden = backing(state)?.forbidden;
    return_security_value(state, Val::Bool(forbidden))
}

fn is_preventing_secret_values(state: &mut LuaState) -> LuaResult<u32> {
    backing(state)?;
    // Font does not expose SetPreventSecretValues or accept secret style values.
    return_security_value(state, Val::Bool(false))
}

fn set_forbidden(state: &mut LuaState) -> LuaResult<u32> {
    if !crate::lua_api::globals::real::protected_globals::refuse_tainted_set_forbidden(state)? {
        backing(state)?.forbidden = true;
    }
    Ok(0)
}

fn set_to_defaults(state: &mut LuaState) -> LuaResult<u32> {
    let mask = backing(state)?.forbidden_aspects;
    ensure_mask_allows_aspect(state, mask, "SetToDefaults")?;
    ensure_mask_allows_aspect(state, mask, "RemoveSecretAspects")?;
    backing(state)?.secret_aspects = 0;
    let font = stack_val(state, 1);
    reset_font_style(state, font);
    update_font_dependents(state, font, FontProperties::ALL)?;
    Ok(0)
}
