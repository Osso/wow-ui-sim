//! Per-environment click-binding profile used by secure unit interactions.
//! The initial unmodified left/right assignments are simulator policy, not native-probed defaults.

const PROFILE_LUA: &str = r#"
do
    local interaction = Enum.ClickBindingType.Interaction
    local spell = Enum.ClickBindingType.Spell
    local target = Enum.ClickBindingInteraction.Target
    local menu = Enum.ClickBindingInteraction.OpenContextMenu

    local function defaults()
        return {
            {type = interaction, actionID = target, button = "LeftButton", modifiers = 0},
            {type = interaction, actionID = menu, button = "RightButton", modifiers = 0},
        }
    end

    local profile = defaults()
    local function copy_info(info)
        return {
            type = info.type,
            actionID = info.actionID,
            button = info.button,
            modifiers = info.modifiers,
        }
    end

    local function find_binding(button, modifiers)
        for _, info in ipairs(profile) do
            if info.button == button and info.modifiers == modifiers then
                return info
            end
        end
    end

    function C_ClickBindings.GetBindingType(button, modifiers)
        local info = find_binding(button, modifiers)
        return info and info.type or Enum.ClickBindingType.None
    end

    function C_ClickBindings.GetEffectiveInteractionButton(button, modifiers)
        local info = find_binding(button, modifiers)
        if info and info.type == interaction then
            if info.actionID == target then
                return "LeftButton"
            elseif info.actionID == menu then
                return "RightButton"
            end
        end
        return button
    end

    function C_ClickBindings.GetProfileInfo()
        local result = {}
        for index, info in ipairs(profile) do
            result[index] = copy_info(info)
        end
        return result
    end

    function C_ClickBindings.SetProfileByInfo(infos)
        assert(type(infos) == "table", "ClickBindingInfo vector must be a table")
        local next_profile = {}
        for index, info in ipairs(infos) do
            assert(type(info) == "table" and type(info.type) == "number"
                and type(info.actionID) == "number" and type(info.button) == "string"
                and type(info.modifiers) == "number", "invalid ClickBindingInfo")
            next_profile[index] = copy_info(info)
        end
        profile = next_profile
    end

    function C_ClickBindings.ResetCurrentProfile()
        profile = defaults()
    end

    return function(button, modifiers)
        local info = find_binding(button, modifiers)
        if info and info.type == spell then
            return info.actionID
        end
    end
end
"#;

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    let profile = lua.load_bytes(PROFILE_LUA.as_bytes(), "=(string)")?;
    let returns = lua.call_function(&profile, &[])?;
    let Some(&lookup @ Val::Function(_)) = returns.first() else {
        return Err(
            rilua::runtime_error("click binding profile did not publish its spell lookup").into(),
        );
    };
    let state = lua.state_mut();
    if has_modeled_click_execution() {
        register_tutorial(state)?;
        register_execution(state, lookup)?;
    }
    Ok(())
}

use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::globals::{combat_verbs, real::protected_globals};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, registry_get, registry_set,
};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const LOOKUP_SPELL_BINDING: &str = "__wow_lookup_spell_click_binding";

pub(crate) fn has_modeled_click_execution() -> bool {
    matches!(ACTIVE, ClientProfile::Retail | ClientProfile::WowForever)
}

fn register_execution(state: &mut LuaState, lookup: Val) -> LuaResult<()> {
    // Retail and Forever ClickBindingsDocumentation.lua:26–36.
    registry_set(state, LOOKUP_SPELL_BINDING, lookup);
    let namespace = ensure_namespace(state, "C_ClickBindings")?;
    table_set_rust_fn_static(state, namespace, "ExecuteBinding", execute_binding)
}

fn execute_binding(state: &mut LuaState) -> LuaResult<u32> {
    if protected_globals::refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let unit = String::from_stack(state, 1)?;
    let button = rilua::table_security::unwrap_secret(state, stack_val(state, 2))?;
    let modifiers = rilua::table_security::unwrap_secret(state, stack_val(state, 3))?;
    if !matches!((button, modifiers), (Val::Str(_), Val::Num(_))) {
        return Err(rilua::runtime_error(
            "C_ClickBindings.ExecuteBinding: expected button and modifiers",
        ));
    }
    let lookup = registry_get(state, LOOKUP_SPELL_BINDING);
    if let Some(&Val::Num(id)) = call_function_state(state, lookup, &[button, modifiers])?.first()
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
