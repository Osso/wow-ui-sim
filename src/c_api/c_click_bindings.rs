//! Per-environment click-binding profile used by secure unit interactions.

use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::{combat_verbs, real::protected_globals};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, create_table_with_fields,
    table_get_static, val_to_string,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val, runtime_error};

// Retail/Forever ClickBindingsConstantsDocumentation.lua:6–31.
const TYPE_NONE: f64 = 0.0;
const TYPE_SPELL: f64 = 1.0;
const TYPE_INTERACTION: f64 = 3.0;
const INTERACTION_TARGET: f64 = 1.0;
const INTERACTION_MENU: f64 = 2.0;
const TARGET_BUTTON: &str = "LeftButton";
const MENU_BUTTON: &str = "RightButton";

#[derive(Clone, Debug)]
pub struct ClickBindingInfo {
    pub binding_type: f64,
    pub action_id: f64,
    pub button: String,
    pub modifiers: f64,
}

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let state = lua.state_mut();
    reset_profile(state)?;
    register_profile(state)?;
    if has_modeled_click_execution() {
        register_tutorial(state)?;
        // Retail/Forever ClickBindingsDocumentation.lua:26–36.
        let namespace = ensure_namespace(state, "C_ClickBindings")?;
        table_set_rust_fn_static(state, namespace, "ExecuteBinding", execute_binding)?;
    }
    Ok(())
}

fn register_profile(state: &mut LuaState) -> LuaResult<()> {
    // Retail/Forever ClickBindingsDocumentation.lua:39–77, 89–103.
    let ns = ensure_namespace(state, "C_ClickBindings")?;
    table_set_rust_fn_static(state, ns, "GetBindingType", query_binding_type)?;
    table_set_rust_fn_static(state, ns, "GetEffectiveInteractionButton", resolve_button)?;
    table_set_rust_fn_static(state, ns, "GetProfileInfo", copy_profile)?;
    table_set_rust_fn_static(state, ns, "SetProfileByInfo", replace_profile)?;
    table_set_rust_fn_static(state, ns, "ResetCurrentProfile", reset_profile)
}

pub(crate) fn has_modeled_click_execution() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

fn reset_profile(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED simulator defaults; the native initial profile is unknown.
    borrow_state_mut(state)?.click_binding_profile = [
        (TARGET_BUTTON, INTERACTION_TARGET),
        (MENU_BUTTON, INTERACTION_MENU),
    ]
    .into_iter()
    .map(|(button, action_id)| ClickBindingInfo {
        binding_type: TYPE_INTERACTION,
        action_id,
        button: button.into(),
        modifiers: 0.0,
    })
    .collect();
    Ok(0)
}

fn lookup_binding(state: &LuaState) -> LuaResult<Option<(f64, f64)>> {
    let button = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let modifiers = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let (Val::Str(button), Val::Num(modifiers)) = (button, modifiers) else {
        return Ok(None);
    };
    lookup_by_key(state, button, modifiers)
}

fn lookup_by_key(
    state: &LuaState,
    button: rilua::vm::gc::arena::GcRef<rilua::vm::string::LuaString>,
    modifiers: f64,
) -> LuaResult<Option<(f64, f64)>> {
    let Some(button) = state.gc.string_arena.get(button).map(|text| text.data()) else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    Ok(sim
        .click_binding_profile
        .iter()
        .find(|info| info.button.as_bytes() == button && info.modifiers == modifiers)
        .map(|info| (info.binding_type, info.action_id)))
}

fn query_binding_type(state: &mut LuaState) -> LuaResult<u32> {
    let binding_type = lookup_binding(state)?.map_or(TYPE_NONE, |(kind, _)| kind);
    state.push(Val::Num(binding_type));
    Ok(1)
}

fn resolve_button(state: &mut LuaState) -> LuaResult<u32> {
    let button = match lookup_binding(state)? {
        Some((TYPE_INTERACTION, INTERACTION_TARGET)) => create_string(state, TARGET_BUTTON),
        Some((TYPE_INTERACTION, INTERACTION_MENU)) => create_string(state, MENU_BUTTON),
        _ => stack_val(state, 1),
    };
    state.push(button);
    Ok(1)
}

fn copy_profile(state: &mut LuaState) -> LuaResult<u32> {
    let profile = borrow_state(state)?.click_binding_profile.clone();
    let list = create_table(state);
    state.push(list);
    for (index, info) in profile.iter().enumerate() {
        let button = create_string(state, &info.button);
        let row = create_table_with_fields(
            state,
            &[
                ("type", Val::Num(info.binding_type)),
                ("actionID", Val::Num(info.action_id)),
                ("button", button),
                ("modifiers", Val::Num(info.modifiers)),
            ],
        );
        set_table_array(state, list, (index + 1) as i64, row);
    }
    Ok(1)
}

fn replace_profile(state: &mut LuaState) -> LuaResult<u32> {
    let entry = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let Val::Table(list) = entry else {
        return Err(runtime_error("ClickBindingInfo vector must be a table"));
    };
    let mut profile = Vec::new();
    for index in 1.. {
        let row = state
            .gc
            .tables
            .get(list)
            .map_or(Val::Nil, |t| t.get_int(index));
        if row == Val::Nil {
            break;
        }
        profile.push(read_binding(state, row)?);
    }
    borrow_state_mut(state)?.click_binding_profile = profile;
    Ok(0)
}

fn read_binding(state: &mut LuaState, row: Val) -> LuaResult<ClickBindingInfo> {
    let (Val::Num(binding_type), Val::Num(action_id), Val::Str(button), Val::Num(modifiers)) = (
        table_get_static(state, row, "type"),
        table_get_static(state, row, "actionID"),
        table_get_static(state, row, "button"),
        table_get_static(state, row, "modifiers"),
    ) else {
        return Err(runtime_error("invalid ClickBindingInfo"));
    };
    let button = val_to_string(state, Val::Str(button))
        .ok_or_else(|| runtime_error("invalid ClickBindingInfo button"))?;
    Ok(ClickBindingInfo {
        binding_type,
        action_id,
        button,
        modifiers,
    })
}

fn execute_binding(state: &mut LuaState) -> LuaResult<u32> {
    if protected_globals::refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let unit = String::from_stack(state, 1)?;
    let button = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let modifiers = rilua::table_security::unwrap_secret(state, stack_val(state, 3))?;
    let (Val::Str(button), Val::Num(modifiers)) = (button, modifiers) else {
        return Err(runtime_error(
            "C_ClickBindings.ExecuteBinding: expected button and modifiers",
        ));
    };
    if let Some((TYPE_SPELL, id)) = lookup_by_key(state, button, modifiers)?
        && id == f64::from(id as u32)
    {
        combat_verbs::execute_spell_on_unit(state, id as u32, &unit)?;
    }
    Ok(0)
}

fn register_tutorial(state: &mut LuaState) -> LuaResult<()> {
    // Retail/Forever ClickBindingsDocumentation.lua:80–86, 105–107.
    let namespace = ensure_namespace(state, "C_ClickBindings")?;
    table_set_rust_fn_static(state, namespace, "GetTutorialShown", get_tutorial_shown)?;
    table_set_rust_fn_static(state, namespace, "SetTutorialShown", set_tutorial_shown)
}

fn get_tutorial_shown(state: &mut LuaState) -> LuaResult<u32> {
    let shown = borrow_state(state)?.click_binding_tutorial_shown;
    state.push(Val::Bool(shown));
    Ok(1)
}

fn set_tutorial_shown(state: &mut LuaState) -> LuaResult<u32> {
    // INFERRED: the original tutorial's OnHide marks it as seen.
    borrow_state_mut(state)?.click_binding_tutorial_shown = true;
    Ok(0)
}
