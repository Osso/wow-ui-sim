//! Modifier-key probes backed by `SimState::modifier_keys`.
//!
//! WoW exposes five globals: `IsShiftKeyDown` / `IsControlKeyDown` /
//! `IsAltKeyDown` / `IsMetaKeyDown` read individual keys; `IsModifierKeyDown`
//! returns true iff any of shift/control/alt is held (meta is *not* included
//! — Blizzard keeps that on its own probe).
//!
//! All keys default to `false` in the sim because no physical keyboard state
//! is captured in headless tests. Admin API
//! `A_Admin.SetShiftKeyDown(b)` / `SetControlKeyDown` / `SetAltKeyDown` /
//! `SetMetaKeyDown` toggles them for tests that want to exercise
//! modifier-aware UI paths (e.g. `IsModifiedClick("CHATLINK")`).

#[cfg(modern_retail_api)]
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::sim_substates::ModifierKeys;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

fn make_modifiers(state: &mut LuaState) -> LuaResult<u32> {
    let modifiers = {
        let sim = borrow_state(state)?;
        u8::from(sim.modifier_keys.shift)
            | (u8::from(sim.modifier_keys.control) << 1)
            | (u8::from(sim.modifier_keys.alt) << 2)
    };
    state.push(Val::Num(f64::from(modifiers)));
    Ok(1)
}

// INFERRED: use the existing MakeModifiers mask and localized key names.
fn modifier_string(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::{create_string, table_get_static, val_to_string};
    let modifiers = u32::from_stack(state, 1)?;
    let mut names = Vec::new();
    for (mask, key) in [
        (1, "SHIFT_KEY_TEXT"),
        (2, "CTRL_KEY_TEXT"),
        (4, "ALT_KEY_TEXT"),
    ] {
        if modifiers & mask != 0 {
            let value = table_get_static(state, Val::Table(state.global), key);
            let name = val_to_string(state, value)
                .ok_or_else(|| rilua::runtime_error(format!("missing modifier label {key}")))?;
            names.push(name);
        }
    }
    let value = create_string(state, &names.join("-"));
    state.push(value);
    Ok(1)
}

pub fn is_key_down(state: &mut LuaState) -> LuaResult<u32> {
    let key = String::from_stack(state, 1)?;
    let key = crate::lua_api::key_dispatch::normalized_key_name(&key);
    let down = {
        let sim = borrow_state(state)?;
        match key.as_str() {
            "SHIFT" | "LSHIFT" | "RSHIFT" => sim.modifier_keys.shift,
            "CTRL" | "CONTROL" | "LCTRL" | "RCTRL" => sim.modifier_keys.control,
            "ALT" | "LALT" | "RALT" => sim.modifier_keys.alt,
            "META" | "LMETA" | "RMETA" => sim.modifier_keys.meta,
            "LEFTBUTTON" | "RIGHTBUTTON" | "MIDDLEBUTTON" | "BUTTON4" | "BUTTON5" => {
                sim.mouse_buttons.is_down(Some(&key))
            }
            _ => sim.pressed_keys.contains(&key),
        }
    };
    state.push(if key.is_empty() {
        Val::Nil
    } else {
        Val::Bool(down)
    });
    Ok(1)
}

pub fn is_shift_key_down(state: &mut LuaState) -> LuaResult<u32> {
    let down = borrow_state(state)?.modifier_keys.shift;
    state.push(Val::Bool(down));
    Ok(1)
}

pub fn is_control_key_down(state: &mut LuaState) -> LuaResult<u32> {
    let down = borrow_state(state)?.modifier_keys.control;
    state.push(Val::Bool(down));
    Ok(1)
}

pub fn is_alt_key_down(state: &mut LuaState) -> LuaResult<u32> {
    let down = borrow_state(state)?.modifier_keys.alt;
    state.push(Val::Bool(down));
    Ok(1)
}

fn push_modifier_side(
    state: &mut LuaState,
    accessor: impl FnOnce(&crate::lua_api::SimState) -> bool,
) -> LuaResult<u32> {
    let down = {
        let sim = borrow_state(state)?;
        accessor(&sim)
    };
    state.push(Val::Bool(down));
    Ok(1)
}

pub fn is_left_shift_key_down(state: &mut LuaState) -> LuaResult<u32> {
    push_modifier_side(state, |sim| sim.modifier_keys.shift)
}

pub fn is_right_shift_key_down(state: &mut LuaState) -> LuaResult<u32> {
    push_modifier_side(state, |sim| sim.modifier_keys.shift)
}

pub fn is_left_control_key_down(state: &mut LuaState) -> LuaResult<u32> {
    push_modifier_side(state, |sim| sim.modifier_keys.control)
}

pub fn is_right_control_key_down(state: &mut LuaState) -> LuaResult<u32> {
    push_modifier_side(state, |sim| sim.modifier_keys.control)
}

pub fn is_left_alt_key_down(state: &mut LuaState) -> LuaResult<u32> {
    push_modifier_side(state, |sim| sim.modifier_keys.alt)
}

pub fn is_right_alt_key_down(state: &mut LuaState) -> LuaResult<u32> {
    push_modifier_side(state, |sim| sim.modifier_keys.alt)
}

/// Like the other sided probes, both meta sides read the single modeled meta key.
fn is_left_meta_key_down(state: &mut LuaState) -> LuaResult<u32> {
    push_modifier_side(state, |sim| sim.modifier_keys.meta)
}

fn is_right_meta_key_down(state: &mut LuaState) -> LuaResult<u32> {
    push_modifier_side(state, |sim| sim.modifier_keys.meta)
}

pub fn is_meta_key_down(state: &mut LuaState) -> LuaResult<u32> {
    let down = borrow_state(state)?.modifier_keys.meta;
    state.push(Val::Bool(down));
    Ok(1)
}

pub fn is_modifier_key_down(state: &mut LuaState) -> LuaResult<u32> {
    let any = borrow_state(state)?.modifier_keys.any_modifier();
    state.push(Val::Bool(any));
    Ok(1)
}

// Pinned Blizzard_FrameXML/Bindings_Standard.xml:1776-1797 and
// Bindings_Camelot.xml:1533-1552. The selected XML reloads these on addon load.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
const SHARED_MODIFIED_CLICKS: &[(&str, &str)] = &[
    ("SELFCAST", "ALT"),
    ("FOCUSCAST", "NONE"),
    ("MOUSEOVERCAST", "NONE"),
    ("AUTOLOOTTOGGLE", "SHIFT"),
    ("MAILAUTOLOOTTOGGLE", "SHIFT"),
    ("STICKYCAMERA", "CTRL"),
    ("CHATLINK", "SHIFT-BUTTON1"),
    ("DRESSUP", "CTRL-BUTTON1"),
    ("EXPANDITEM", "SHIFT-BUTTON2"),
    ("SPLITSTACK", "SHIFT"),
    ("PICKUPACTION", "SHIFT"),
    ("PICKUPITEM", "SHIFT"),
    ("COMPAREITEMS", "SHIFT"),
    ("OPENALLBAGS", "SHIFT"),
    ("QUESTWATCHTOGGLE", "SHIFT"),
    ("RECIPEWATCHTOGGLE", "SHIFT"),
    ("TOKENWATCHTOGGLE", "SHIFT"),
    ("SHOWITEMFLYOUT", "ALT"),
    ("SHOWMULTICASTFLYOUT", "ALT"),
];

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) fn stock_modified_clicks() -> std::collections::HashMap<String, String> {
    let housing: &[(&str, &str)] = if cfg!(feature = "retail-12-1-5") {
        &[
            ("HOUSINGINVERTINCLUDECHILDREN", "SHIFT"),
            ("HOUSINGEXTRAINCREMENT", "SHIFT"),
            ("TRANSFORMMANIPULATORSNAP", "SHIFT"),
        ]
    } else {
        &[]
    };
    let has_expand = crate::client_profile::ACTIVE.has_expandable_tooltips();
    let expand = has_expand.then_some(&("EXPANDTOOLTIP", "SHIFT"));
    SHARED_MODIFIED_CLICKS
        .iter()
        .chain(housing)
        .chain(expand)
        .map(|(action, binding)| (action.to_string(), binding.to_string()))
        .collect()
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_modified_click(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::create_string;
    let action = match crate::lua_bridge::stack_val(state, 1) {
        Val::Num(value) => value.to_string(),
        Val::Str(_) => String::from_stack(state, 1)?,
        _ => return Err(rilua::runtime_error("Usage: GetModifiedClick(\"action\")")),
    };
    let binding = modified_click_binding(state, &action)?;
    let value = match binding {
        Some(binding) => create_string(state, &binding),
        None if cfg!(feature = "client-wowforever") => create_string(state, "NONE"),
        None => Val::Nil,
    };
    state.push(value);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn set_modified_click(state: &mut LuaState) -> LuaResult<u32> {
    let action = match crate::lua_bridge::stack_val(state, 1) {
        Val::Num(value) => value.to_string(),
        Val::Str(_) => String::from_stack(state, 1)?,
        _ => {
            return Err(rilua::runtime_error(
                "Usage: SetModifiedClick(action, modifier)",
            ));
        }
    };
    let binding = Option::<String>::from_stack(state, 2)?.unwrap_or_else(|| "NONE".to_owned());
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    let Some(current) = sim.modified_clicks.get_mut(&action) else {
        return Err(rilua::runtime_error("Unknown modified-click action"));
    };
    *current = binding;
    Ok(0)
}

#[cfg(modern_retail_api)]
fn modified_click_action_count(state: &mut LuaState) -> LuaResult<u32> {
    let count = borrow_state(state)?.modified_clicks.len();
    state.push(Val::Num(count as f64));
    Ok(1)
}

/// The action names in alphabetical order. INFERRED: the client keeps an order of its own.
#[cfg(modern_retail_api)]
fn modified_click_action(state: &mut LuaState) -> LuaResult<u32> {
    let index = usage_integer(state, "Usage: GetModifiedClickAction(index)")?;
    let name = {
        let sim = borrow_state(state)?;
        let mut names: Vec<_> = sim.modified_clicks.keys().collect();
        names.sort_unstable();
        let position = usize::try_from(index).ok().and_then(|i| i.checked_sub(1));
        position.and_then(|i| names.get(i).map(|name| name.to_string()))
    };
    let value = name.map_or(Val::Nil, |name| {
        crate::lua_api::methods::create_string(state, &name)
    });
    state.push(value);
    Ok(1)
}

fn modified_click_binding(state: &mut LuaState, action: &str) -> LuaResult<Option<String>> {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    return Ok(borrow_state(state)?.modified_clicks.get(action).cloned());
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    {
        use crate::lua_api::methods::{table_get, table_get_static, val_to_string};
        let table = table_get_static(state, Val::Table(state.global), "__wow_modified_clicks");
        let binding = table_get(state, table, action);
        Ok(val_to_string(state, binding))
    }
}

/// The keys of the named action, or any modifier without a name. VERIFIED on Mists (clean room
/// answer 540, 4), INFERRED on Wrath.
pub fn is_modified_click(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_api::methods::val_to_string;
    let action = val_to_string(state, crate::lua_bridge::stack_val(state, 1));
    let keys = borrow_state(state)?.modifier_keys;
    let active = match action {
        Some(action) => matches_modified_click(state, &action, keys)?,
        None => keys.any_modifier(),
    };
    state.push(Val::Bool(active));
    Ok(1)
}

/// The key of the modified click `SELFCAST` is held.
#[cfg(feature = "action-spell-range")]
pub(crate) fn is_self_cast_key_down(state: &mut LuaState) -> LuaResult<bool> {
    let keys = borrow_state(state)?.modifier_keys;
    matches_modified_click(state, "SELFCAST", keys)
}

/// Whether the modifier with this name in a binding is down. None: not a modifier.
fn modifier_state(keys: ModifierKeys, name: &str) -> Option<bool> {
    match name {
        "SHIFT" => Some(keys.shift),
        "CTRL" => Some(keys.control),
        "ALT" => Some(keys.alt),
        _ => None,
    }
}

/// Whether a modifier of a binding such as `CTRL-SHIFT` is down.
pub(crate) fn holds_a_modifier(keys: ModifierKeys, binding: &str) -> bool {
    binding
        .split('-')
        .any(|part| modifier_state(keys, part) == Some(true))
}

fn matches_modified_click(
    state: &mut LuaState,
    action: &str,
    keys: ModifierKeys,
) -> LuaResult<bool> {
    let modifier_down = |part: &str| modifier_state(keys, part);
    if action.split('-').all(|part| modifier_down(part).is_some()) {
        return Ok(action
            .split('-')
            .all(|part| modifier_down(part) == Some(true)));
    }
    let button = borrow_state(state)?
        .mouse_buttons
        .script_button
        .filter(|_| uses_click_button_in_bindings());
    Ok(
        modified_click_binding(state, action)?.is_some_and(|binding| {
            if let Some(button) = button {
                return binding
                    .split('-')
                    .all(|part| binding_part_matches(part, button, &modifier_down));
            }
            holds_a_modifier(keys, &binding)
        }),
    )
}

fn binding_part_matches(
    part: &str,
    button: u8,
    modifier_down: &impl Fn(&str) -> Option<bool>,
) -> bool {
    if let Some(down) = modifier_down(part) {
        return down;
    }
    part.strip_prefix("BUTTON")
        .and_then(|n| n.parse::<u8>().ok())
        == Some(button)
}

fn uses_click_button_in_bindings() -> bool {
    crate::client_profile::ACTIVE.shares_retail_12_api()
}

// INFERRED: a click callback carries a button even on the release edge.
pub(crate) fn click_button_number(name: &str) -> Option<u8> {
    match name {
        "LeftButton" => Some(1),
        "RightButton" => Some(2),
        "MiddleButton" => Some(3),
        "Button4" => Some(4),
        "Button5" => Some(5),
        _ => None,
    }
}

pub(crate) fn click_script_button(state: &LuaState, script: &str, args: &[Val]) -> Option<u8> {
    if !matches!(
        script,
        "PreClick" | "OnClick" | "PostClick" | "OnDoubleClick"
    ) {
        return None;
    }
    let name = crate::lua_api::methods::val_to_string(state, *args.get(1)?)?;
    click_button_number(&name)
}

fn register_modern_modifiers(lua: &mut rilua::Lua) -> LuaResult<()> {
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        LuaApiMut::register_function(lua, "MakeModifiers", make_modifiers)?;
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        {
            LuaApiMut::register_function(lua, "GetModifiedClick", get_modified_click)?;
            LuaApiMut::register_function(lua, "SetModifiedClick", set_modified_click)?;
        }
        #[cfg(modern_retail_api)]
        {
            let count = modified_click_action_count;
            LuaApiMut::register_function(lua, "GetNumModifiedClickActions", count)?;
            LuaApiMut::register_function(lua, "GetModifiedClickAction", modified_click_action)?;
        }
        // Retail/Forever InputDocumentation declare byte-identical meta-side blocks.
        LuaApiMut::register_function(lua, "IsLeftMetaKeyDown", is_left_meta_key_down)?;
        LuaApiMut::register_function(lua, "IsRightMetaKeyDown", is_right_meta_key_down)?;
    }
    Ok(())
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_modern_modifiers(lua)?;
    let state = lua.state_mut();
    let g = state.global;
    table_set_rust_fn_static(state, g, "IsKeyDown", is_key_down)?;
    table_set_rust_fn_static(state, g, "IsShiftKeyDown", is_shift_key_down)?;
    table_set_rust_fn_static(state, g, "IsControlKeyDown", is_control_key_down)?;
    table_set_rust_fn_static(state, g, "IsAltKeyDown", is_alt_key_down)?;
    table_set_rust_fn_static(state, g, "IsLeftShiftKeyDown", is_left_shift_key_down)?;
    table_set_rust_fn_static(state, g, "IsRightShiftKeyDown", is_right_shift_key_down)?;
    table_set_rust_fn_static(state, g, "IsLeftControlKeyDown", is_left_control_key_down)?;
    table_set_rust_fn_static(state, g, "IsRightControlKeyDown", is_right_control_key_down)?;
    table_set_rust_fn_static(state, g, "IsLeftAltKeyDown", is_left_alt_key_down)?;
    table_set_rust_fn_static(state, g, "IsRightAltKeyDown", is_right_alt_key_down)?;
    table_set_rust_fn_static(state, g, "IsMetaKeyDown", is_meta_key_down)?;
    table_set_rust_fn_static(state, g, "IsModifierKeyDown", is_modifier_key_down)?;
    table_set_rust_fn_static(state, g, "IsModifiedClick", is_modified_click)?;
    table_set_rust_fn_static(state, g, "GetStringFromModifiers", modifier_string)?;
    Ok(())
}
