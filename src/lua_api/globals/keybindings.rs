//! Keybinding global registrations.
//! Backs WoW's binding API against `SimState.keybindings` plus a static command registry.

#[path = "keybindings_declarations.rs"]
mod declarations;
#[path = "keybindings_c_api.rs"]
mod keybindings_c_api;
#[path = "keybindings_named_actions.rs"]
mod named_actions;

#[cfg(modern_retail_api)]
pub(crate) use declarations::CONTEXTS;
pub(crate) use declarations::binding_metadata;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::frame::methods::button_anchor_hierarchy::{
    click_from_key_binding, find_bound_button,
};
use crate::lua_api::globals::real::protected_globals::refused_inside;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, extract_frame_id,
    frame_ref, pcall_function, table_get,
};
use crate::lua_api::script_helpers::{
    call_error_handler_state, call_function_reporting, get_dispatch_script, run_script_entry,
};
use crate::lua_api::sim_substates::{
    BindingBody, BindingChord, ClickBinding, Keybindings, OverrideBinding, PendingRelease,
};
use crate::lua_bridge::{FromStack, IntoStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use std::time::Instant;

/// The body of an action that no binding file of the client declares.
fn builtin_body(action: &str) -> Option<&'static str> {
    Some(match action {
        // Forever loads Blizzard_AchievementUI and `/ach` opens it, but Bindings_Camelot.xml
        // does not declare the action. Kept until the owner decides.
        "TOGGLEACHIEVEMENT" if ACTIVE == ClientProfile::WowForever => "ToggleAchievementFrame()",
        // Simulator actions, in no client file.
        "TOGGLESIMCOMMANDS" => "if SimCommands then SimCommands:Toggle() end",
        "QUIT" => "Quit()",
        _ => return None,
    })
}

/// A simulator default key→action assignment, separate from user bindings.
struct DefaultKey {
    key: &'static str,
    action: &'static str,
}

fn parse_noarg_function_path(lua_code: &str) -> Option<Vec<&str>> {
    let path = lua_code.strip_suffix("()")?;
    let segments = path.split('.').collect::<Vec<_>>();
    if segments.is_empty() {
        return None;
    }
    segments
        .iter()
        .all(|segment| {
            !segment.is_empty()
                && segment
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        })
        .then_some(segments)
}

fn dispatch_noarg_function_path(lua: &mut rilua::Lua, path: &[&str]) -> crate::Result<bool> {
    let state = lua.state_mut();
    let mut current = Val::Table(state.global);
    for segment in &path[..path.len().saturating_sub(1)] {
        current = table_get(state, current, segment);
        if !matches!(current, Val::Table(_)) {
            return Ok(false);
        }
    }

    let Some(function_name) = path.last() else {
        return Ok(false);
    };
    let function = table_get(state, current, function_name);
    if !matches!(function, Val::Function(_)) {
        return Ok(false);
    }
    let _ = pcall_function(lua, function, &[]);
    Ok(true)
}

fn effective_binding_keys(
    state: &mut LuaState,
    action: &str,
) -> LuaResult<(Option<String>, Option<String>)> {
    Ok(borrow_state(state)?.keybindings.keys_for_action(action))
}

fn push_binding_row(state: &mut LuaState, action: &str, category: &str) -> LuaResult<u32> {
    let (binding1, binding2) = effective_binding_keys(state, action)?;
    let category = create_string(state, category);
    let action = create_string(state, action);
    state.push(action);
    state.push(category);
    push_opt_string(state, binding1);
    push_opt_string(state, binding2);
    Ok(4)
}

/// Default keys of the simulator. `Keybindings::bindings` derives which of them are bound.
const DEFAULT_KEYS: &[DefaultKey] = &[
    DefaultKey {
        key: "ENTER",
        action: "OPENCHAT",
    },
    DefaultKey {
        key: "ESCAPE",
        action: "TOGGLEGAMEMENU",
    },
    DefaultKey {
        key: "BACKSPACE",
        action: "TOGGLEBACKPACK",
    },
    DefaultKey {
        key: "F8",
        action: "TOGGLEBAG1",
    },
    DefaultKey {
        key: "F9",
        action: "TOGGLEBAG2",
    },
    DefaultKey {
        key: "F10",
        action: "TOGGLEBAG3",
    },
    DefaultKey {
        key: "F11",
        action: "TOGGLEBAG4",
    },
    DefaultKey {
        key: "B",
        action: "OPENALLBAGS",
    },
    DefaultKey {
        key: "C",
        action: "TOGGLECHARACTER0",
    },
    DefaultKey {
        key: "U",
        action: "TOGGLECHARACTER2",
    },
    DefaultKey {
        key: "S",
        action: "TOGGLESPELLBOOK",
    },
    DefaultKey {
        key: "N",
        action: "TOGGLETALENTS",
    },
    DefaultKey {
        key: "A",
        action: "TOGGLEACHIEVEMENT",
    },
    DefaultKey {
        key: "L",
        action: if cfg!(feature = "client-wrath") {
            "TOGGLELFGPARENT"
        } else {
            "TOGGLEGROUPFINDER"
        },
    },
    DefaultKey {
        key: "O",
        action: "TOGGLESOCIAL",
    },
    DefaultKey {
        key: "J",
        action: "TOGGLEGUILDTAB",
    },
    DefaultKey {
        key: "M",
        action: "TOGGLEWORLDMAP",
    },
    DefaultKey {
        key: "F1",
        action: "TARGETSELF",
    },
    DefaultKey {
        key: "F2",
        action: "TARGETPARTYMEMBER1",
    },
    DefaultKey {
        key: "F3",
        action: "TARGETPARTYMEMBER2",
    },
    DefaultKey {
        key: "F4",
        action: "TARGETPARTYMEMBER3",
    },
    DefaultKey {
        key: "F5",
        action: "TARGETPARTYMEMBER4",
    },
    DefaultKey {
        key: "F6",
        action: "TARGETNEARESTENEMY",
    },
    DefaultKey {
        key: "TAB",
        action: "TARGETNEARESTENEMY",
    },
    DefaultKey {
        key: "1",
        action: "ACTIONBUTTON1",
    },
    DefaultKey {
        key: "2",
        action: "ACTIONBUTTON2",
    },
    DefaultKey {
        key: "3",
        action: "ACTIONBUTTON3",
    },
    DefaultKey {
        key: "4",
        action: "ACTIONBUTTON4",
    },
    DefaultKey {
        key: "5",
        action: "ACTIONBUTTON5",
    },
    DefaultKey {
        key: "6",
        action: "ACTIONBUTTON6",
    },
    DefaultKey {
        key: "7",
        action: "ACTIONBUTTON7",
    },
    DefaultKey {
        key: "8",
        action: "ACTIONBUTTON8",
    },
    DefaultKey {
        key: "9",
        action: "ACTIONBUTTON9",
    },
    DefaultKey {
        key: "0",
        action: "ACTIONBUTTON10",
    },
    DefaultKey {
        key: "-",
        action: "ACTIONBUTTON11",
    },
    DefaultKey {
        key: "=",
        action: "ACTIONBUTTON12",
    },
    DefaultKey {
        key: "PRINTSCREEN",
        action: "SCREENSHOT",
    },
    DefaultKey {
        key: "CTRL-P",
        action: "TOGGLESIMCOMMANDS",
    },
    DefaultKey {
        key: "CTRL-Q",
        action: "QUIT",
    },
];

pub fn init_keybindings(state: &mut crate::lua_api::SimState) {
    reset_working_bindings(&mut state.keybindings);
    state.keybindings.commit_working();
    state.keybindings.overrides.clear();
    state.keybindings.mouselook_overrides.clear();
    state.keybindings.pending_releases.clear();
}

fn reset_working_bindings(bindings: &mut Keybindings) {
    bindings.table = Default::default();
}

fn chord_actions(
    lua: &mut rilua::Lua,
    chord: &BindingChord,
) -> crate::Result<Vec<(String, String)>> {
    let sim = borrow_state(lua.state_mut())?;
    let mouselooking = sim.player.movement.mouselooking();
    Ok(sim.keybindings.actions_for_chord(chord, mouselooking))
}

/// Run the binding of a pressed chord: the first action of its lookup order that
/// can run. Keeps the chord for the release, which looks it up again.
pub(crate) fn dispatch_key_binding(
    lua: &mut rilua::Lua,
    chord: BindingChord,
) -> crate::Result<bool> {
    let actions = chord_actions(lua, &chord)?;
    let key = chord.key().to_string();
    borrow_state_mut(lua.state_mut())?
        .keybindings
        .pending_releases
        .insert(key.clone(), PendingRelease::Binding(chord));
    for (matched, action) in actions {
        if press_binding_action(lua, &matched, &action)? {
            return Ok(true);
        }
    }
    borrow_state_mut(lua.state_mut())?
        .keybindings
        .pending_releases
        .remove(&key);
    Ok(false)
}

/// `false` when `action` cannot run, so that the lookup goes on.
fn press_binding_action(lua: &mut rilua::Lua, key: &str, action: &str) -> crate::Result<bool> {
    if let Some(click) = ClickBinding::parse(action) {
        return click_bound_button(lua, &click, true);
    }
    if let Some(body) = binding_body(lua, action)? {
        execute_binding_body(lua.state_mut(), &body, "down");
        return Ok(true);
    }
    // A named action runs on the release only.
    if named_actions::is_named_action(action) {
        return Ok(true);
    }
    dispatch_builtin_binding(lua, key, action)
}

/// `false` when `action` cannot run. A builtin action does nothing on a release.
fn release_binding_action(lua: &mut rilua::Lua, action: &str) -> crate::Result<bool> {
    if let Some(click) = ClickBinding::parse(action) {
        return click_bound_button(lua, &click, false);
    }
    if let Some(body) = binding_body(lua, action)? {
        if body.run_on_up {
            execute_binding_body(lua.state_mut(), &body, "up");
        }
        return Ok(true);
    }
    if named_actions::is_named_action(action) {
        named_actions::run_named_action(lua, action);
        return Ok(true);
    }
    Ok(builtin_body(action).is_some())
}

/// A binding that names no button cannot run.
fn click_bound_button(
    lua: &mut rilua::Lua,
    click: &ClickBinding,
    down: bool,
) -> crate::Result<bool> {
    let exists = find_bound_button(&*borrow_state(lua.state_mut())?, &click.button_name).is_some();
    if exists {
        click_from_key_binding(lua.state_mut(), click, down)?;
    }
    Ok(exists)
}

fn binding_body(lua: &mut rilua::Lua, action: &str) -> crate::Result<Option<BindingBody>> {
    let state = borrow_state(lua.state_mut())?;
    Ok(state.keybindings.bodies.get(action).cloned())
}

fn release_key_binding(lua: &mut rilua::Lua, chord: &BindingChord) -> crate::Result<()> {
    let actions = chord_actions(lua, chord)?;
    for (_, action) in actions {
        if release_binding_action(lua, &action)? {
            break;
        }
    }
    Ok(())
}

fn dispatch_builtin_binding(lua: &mut rilua::Lua, key: &str, action: &str) -> crate::Result<bool> {
    let Some(code) = builtin_body(action) else {
        return Ok(false);
    };
    crate::logging::eprintln_elapsed(&format!("[keybind] {key} → {action} → {code}"));
    let exec_started = Instant::now();
    let handled = if let Some(path) = parse_noarg_function_path(code) {
        dispatch_noarg_function_path(lua, &path)?
    } else {
        false
    };
    if !handled && let Err(error) = lua.exec(code) {
        call_error_handler_state(lua.state_mut(), &error.to_string());
    }
    crate::logging::eprintln_elapsed(&format!(
        "[keybind] {key} executed in {:.1?}",
        exec_started.elapsed()
    ));
    Ok(true)
}

pub(crate) fn dispatch_key_binding_release(lua: &mut rilua::Lua, key: &str) -> crate::Result<()> {
    let pending = borrow_state_mut(lua.state_mut())?
        .keybindings
        .pending_releases
        .remove(key);
    match pending {
        Some(PendingRelease::Binding(chord)) => release_key_binding(lua, &chord)?,
        Some(PendingRelease::Frame(frame)) => fire_key_up(lua.state_mut(), frame, key)?,
        Some(PendingRelease::EditBox(editbox)) => {
            if has_visible_focus(&*borrow_state(lua.state_mut())?, editbox) {
                fire_key_up(lua.state_mut(), editbox, key)?;
            }
        }
        None => {}
    }
    Ok(())
}

fn has_visible_focus(sim: &crate::lua_api::SimState, editbox: u64) -> bool {
    sim.focused_frame_id == Some(editbox) && sim.widgets.is_ancestor_visible(editbox)
}

/// The result of `OnKeyUp` is ignored.
fn fire_key_up(state: &mut LuaState, target: u64, key: &str) -> crate::Result<()> {
    let Some(handler) = get_dispatch_script(state, target, "OnKeyUp") else {
        return Ok(());
    };
    let frame = frame_ref(state, target)?;
    let key = create_string(state, key);
    run_script_entry(state, &handler, &[frame, key], call_function_state)?;
    Ok(())
}

pub(crate) fn execute_binding_body(
    state: &mut LuaState,
    body: &crate::lua_api::sim_substates::BindingBody,
    key_state: &str,
) {
    let key_state = create_string(state, key_state);
    let _ = call_function_reporting(state, body.function, &[key_state]);
}

fn push_opt_string(state: &mut LuaState, val: Option<String>) {
    match val {
        Some(s) => {
            let v = create_string(state, &s);
            state.push(v);
        }
        None => state.push(Val::Nil),
    }
}

pub fn get_binding_key(state: &mut LuaState) -> LuaResult<u32> {
    let action = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let (k1, k2) = effective_binding_keys(state, &action)?;
    push_opt_string(state, k1);
    push_opt_string(state, k2);
    Ok(2)
}

pub fn get_binding_key_for_action(state: &mut LuaState) -> LuaResult<u32> {
    let action = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let (key, _) = effective_binding_keys(state, &action)?;
    push_opt_string(state, key);
    Ok(1)
}

/// `GetBindingAction(key, checkOverride)`: only the boolean `true` as
/// `checkOverride` includes override bindings.
pub fn get_binding_action(state: &mut LuaState) -> LuaResult<u32> {
    let check_override = matches!(stack_val(state, 2), Val::Bool(true));
    push_action_of_key(state, check_override)
}

/// `C_KeyBindings.GetBindingByKey` reports the binding that the key runs.
pub fn get_binding_by_key(state: &mut LuaState) -> LuaResult<u32> {
    push_action_of_key(state, true)
}

fn push_action_of_key(state: &mut LuaState, check_override: bool) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let action = {
        let sim = borrow_state(state)?;
        if check_override {
            sim.keybindings.action_for_key(&key)
        } else {
            sim.keybindings.normal_action_for_key(&key)
        }
    };
    create_string(state, &action).into_stack(state)
}

pub fn get_binding(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1).unwrap_or(0);
    let row = {
        let sim = borrow_state(state)?;
        sim.keybindings
            .listed_rows()
            .get(index.wrapping_sub(1) as usize)
            .map(|(action, category)| (action.to_string(), category.to_string()))
    };
    if let Some((action, category)) = row {
        return push_binding_row(state, &action, &category);
    }
    state.push(Val::Nil);
    state.push(Val::Nil);
    Ok(2)
}

pub fn get_num_bindings(state: &mut LuaState) -> LuaResult<u32> {
    let n = borrow_state(state)?.keybindings.listed_rows().len() as i32;
    n.into_stack(state)
}

// KeyBindingsDocumentation.lua:213; the simulator currently selects Account.
const ACCOUNT_BINDING_SET: i32 = 1;
const CHARACTER_BINDING_SET: i32 = 2;

pub fn get_current_binding_set(state: &mut LuaState) -> LuaResult<u32> {
    let has_character_set = borrow_state(state)?.keybindings.has_character_set();
    let set = if has_character_set {
        CHARACTER_BINDING_SET
    } else {
        ACCOUNT_BINDING_SET
    };
    set.into_stack(state)
}

pub fn get_binding_text(state: &mut LuaState) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?;
    match key {
        Some(k) => create_string(state, &k).into_stack(state),
        None => create_string(state, "").into_stack(state),
    }
}

/// INFERRED: the key after the modifiers is a button of the game pad; their names begin with `PAD`.
pub fn is_binding_for_game_pad(state: &mut LuaState) -> LuaResult<u32> {
    let chord = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let key = chord.rsplit('-').next().unwrap_or_default();
    key.starts_with("PAD").into_stack(state)
}

pub fn set_binding(state: &mut LuaState) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let action = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    if key.is_empty() {
        return false.into_stack(state);
    }
    if refused_inside(state, "SetBinding")? {
        return Ok(0);
    }
    if refuses_command(state, &key, &action)? {
        return false.into_stack(state);
    }
    update_working_binding(state, &key, &action)
}

/// Whether `SetBinding` refuses `command`. VERIFIED (request 182 part A, Retail and Mists): an
/// undeclared command is refused for a binding mode 1 to 9 and on a key with a customized
/// binding. An unbind is never refused (VERIFIED, request 185): the PTR panel unbinds with
/// `NONE` (`Blizzard_Keybindings.lua:463`).
fn refuses_command(state: &LuaState, key: &str, command: &str) -> LuaResult<bool> {
    if Keybindings::unbinds(command) {
        return Ok(false);
    }
    let in_mode = matches!(stack_val(state, 3), Val::Num(mode) if (1.0..=9.0).contains(&mode));
    let sim = borrow_state(state)?;
    let bindings = &sim.keybindings;
    Ok(!bindings.is_command(command) && (in_mode || !bindings.accepts_undeclared(key, command)))
}

/// The common end of the setters for a click, a spell, an item and a macro.
fn bind_target(state: &mut LuaState, key: &str, action: &str) -> LuaResult<u32> {
    if refused_inside(state, "SetBinding")? {
        return Ok(0);
    }
    update_working_binding(state, key, action)
}

fn update_working_binding(state: &mut LuaState, key: &str, action: &str) -> LuaResult<u32> {
    borrow_state_mut(state)?.keybindings.set(key, action);
    crate::lua_api::script_helpers::fire_named_event_state(state, "UPDATE_BINDINGS", &[]);
    true.into_stack(state)
}

pub fn set_binding_click(state: &mut LuaState) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let button_name = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    if key.is_empty() || button_name.is_empty() {
        return false.into_stack(state);
    }
    let mouse_button = click_mouse_button(state, 3)?;
    let action = ClickBinding::action_text(&button_name, &mouse_button);
    bind_target(state, &key, &action)
}

/// The optional mouse-button argument of the `SetBindingClick` functions.
fn click_mouse_button(state: &LuaState, index: i32) -> LuaResult<String> {
    Ok(Option::<String>::from_stack(state, index)?
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| "LeftButton".to_string()))
}

/// The target argument of the spell, item and macro setters: a number is stored
/// as its "%.14g" text.
fn binding_target(state: &LuaState, index: i32) -> LuaResult<String> {
    let value = stack_val(state, index);
    if matches!(value, Val::Num(_)) {
        // `Val`'s Display uses Lua's %.14g number formatting.
        return Ok(value.to_string());
    }
    Ok(Option::<String>::from_stack(state, index)?.unwrap_or_default())
}

pub fn set_binding_spell(state: &mut LuaState) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let spell = binding_target(state, 2)?;
    if key.is_empty() || spell.is_empty() {
        return false.into_stack(state);
    }
    bind_target(state, &key, &format!("SPELL {spell}"))
}

pub fn set_binding_item(state: &mut LuaState) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let item = binding_target(state, 2)?;
    if key.is_empty() || item.is_empty() {
        return false.into_stack(state);
    }
    bind_target(state, &key, &format!("ITEM {item}"))
}

pub fn set_binding_macro(state: &mut LuaState) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let macro_name = binding_target(state, 2)?;
    if key.is_empty() || macro_name.is_empty() {
        return false.into_stack(state);
    }
    bind_target(state, &key, &format!("MACRO {macro_name}"))
}

pub fn set_override_binding(state: &mut LuaState) -> LuaResult<u32> {
    // Args: owner (frame), isPriority (bool), key (string), action (string?)
    let action = Option::<String>::from_stack(state, 4)?.unwrap_or_default();
    set_override_action(state, action)
}

fn set_override_action(state: &mut LuaState, action: String) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 3)?.unwrap_or_default();
    if key.is_empty() {
        return Ok(0);
    }
    let binding = OverrideBinding {
        owner: override_owner(state),
        is_priority: bool::from_stack(state, 2)?,
        key,
        action,
    };
    if refused_inside(state, "SetOverrideBinding")? {
        return Ok(0);
    }
    borrow_state_mut(state)?.keybindings.set_override(binding);
    Ok(0)
}

/// The owner frame is the first argument of the override functions.
fn override_owner(state: &LuaState) -> Option<u64> {
    extract_frame_id(state, stack_val(state, 1))
}

pub fn set_override_binding_click(state: &mut LuaState) -> LuaResult<u32> {
    let button_name = Option::<String>::from_stack(state, 4)?.unwrap_or_default();
    if button_name.is_empty() {
        return Ok(0);
    }
    let mouse_button = click_mouse_button(state, 5)?;
    set_override_action(
        state,
        ClickBinding::action_text(&button_name, &mouse_button),
    )
}

pub fn set_override_binding_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell = binding_target(state, 4)?;
    if spell.is_empty() {
        return Ok(0);
    }
    set_override_action(state, format!("SPELL {spell}"))
}

pub fn set_override_binding_item(state: &mut LuaState) -> LuaResult<u32> {
    let item = binding_target(state, 4)?;
    if item.is_empty() {
        return Ok(0);
    }
    set_override_action(state, format!("ITEM {item}"))
}

pub fn set_override_binding_macro(state: &mut LuaState) -> LuaResult<u32> {
    let macro_name = binding_target(state, 4)?;
    if macro_name.is_empty() {
        return Ok(0);
    }
    set_override_action(state, format!("MACRO {macro_name}"))
}

pub fn clear_override_bindings(state: &mut LuaState) -> LuaResult<u32> {
    let owner = override_owner(state);
    if refused_inside(state, "ClearOverrideBindings")? {
        return Ok(0);
    }
    borrow_state_mut(state)?.keybindings.clear_overrides(owner);
    Ok(0)
}

/// `SetMouselookOverrideBinding(key, command)`. A command that gives no text removes the entry.
/// The entry is stored with or without active mouse look, and no event follows (clean-room 549).
#[cfg(not(feature = "client-wrath"))]
fn set_mouselook_override_binding(state: &mut LuaState) -> LuaResult<u32> {
    use super::real::stdlib_arguments::text_argument;

    let usage = r#"Usage: SetMouselookOverrideBinding("key", "binding" or nil)"#;
    let key = text_argument(state, 1).ok_or_else(|| rilua::runtime_error(usage))?;
    if refused_inside(state, "SetMouselookOverrideBinding")? {
        return Ok(0);
    }
    let command = text_argument(state, 2);
    let overrides = &mut borrow_state_mut(state)?.keybindings.mouselook_overrides;
    match command {
        Some(command) => overrides.insert(key, command),
        None => overrides.remove(&key),
    };
    Ok(0)
}

/// The current set changes when it is saved, not when it is loaded
/// (Wrath `Blizzard_BindingUI.xml:475-486`).
pub fn save_bindings(state: &mut LuaState) -> LuaResult<u32> {
    let set = Option::<i32>::from_stack(state, 1)?;
    if refused_inside(state, "SaveBindings")? {
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    let bindings = &mut sim.keybindings;
    match set {
        Some(ACCOUNT_BINDING_SET) => {
            bindings.delete_character();
            bindings.commit_working();
        }
        Some(CHARACTER_BINDING_SET) => bindings.save_character(),
        _ => {}
    }
    Ok(0)
}

pub fn load_bindings(state: &mut LuaState) -> LuaResult<u32> {
    const DEFAULT_BINDING_SET: i32 = 0; // KeyBindingsDocumentation.lua:212
    let set = Option::<i32>::from_stack(state, 1)?;
    if refused_inside(state, "LoadBindings")? {
        return Ok(0);
    }
    {
        let mut sim = borrow_state_mut(state)?;
        match set {
            Some(DEFAULT_BINDING_SET) => reset_working_bindings(&mut sim.keybindings),
            Some(ACCOUNT_BINDING_SET) => sim.keybindings.restore_committed(),
            // Without a set of the character, the set of the account.
            Some(CHARACTER_BINDING_SET) => sim.keybindings.restore_saved_set(),
            _ => return Ok(0),
        }
    }
    crate::lua_api::script_helpers::fire_named_event_state(state, "UPDATE_BINDINGS", &[]);
    Ok(0)
}

/// Register all binding-related global functions on the rilua VM.
pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    register_binding_read_globals(lua)?;
    register_binding_write_globals(lua)?;
    register_override_binding_globals(lua)?;
    register_binding_persistence_globals(lua)?;
    keybindings_c_api::register_c_keybindings_namespace(lua)
}

fn register_binding_read_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "GetBindingKey", get_binding_key)?;
    LuaApiMut::register_function(lua, "GetBindingKeyForAction", get_binding_key_for_action)?;
    LuaApiMut::register_function(lua, "GetBindingAction", get_binding_action)?;
    LuaApiMut::register_function(lua, "GetBinding", get_binding)?;
    LuaApiMut::register_function(lua, "GetNumBindings", get_num_bindings)?;
    LuaApiMut::register_function(lua, "GetCurrentBindingSet", get_current_binding_set)?;
    LuaApiMut::register_function(lua, "GetBindingText", get_binding_text)?;
    LuaApiMut::register_function(lua, "IsBindingForGamePad", is_binding_for_game_pad)?;
    Ok(())
}

fn register_binding_write_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "SetBinding", set_binding)?;
    LuaApiMut::register_function(lua, "SetBindingClick", set_binding_click)?;
    LuaApiMut::register_function(lua, "SetBindingSpell", set_binding_spell)?;
    LuaApiMut::register_function(lua, "SetBindingItem", set_binding_item)?;
    LuaApiMut::register_function(lua, "SetBindingMacro", set_binding_macro)?;
    Ok(())
}

fn register_override_binding_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "SetOverrideBinding", set_override_binding)?;
    LuaApiMut::register_function(lua, "SetOverrideBindingClick", set_override_binding_click)?;
    LuaApiMut::register_function(lua, "SetOverrideBindingSpell", set_override_binding_spell)?;
    LuaApiMut::register_function(lua, "SetOverrideBindingItem", set_override_binding_item)?;
    LuaApiMut::register_function(lua, "SetOverrideBindingMacro", set_override_binding_macro)?;
    LuaApiMut::register_function(lua, "ClearOverrideBindings", clear_override_bindings)?;
    #[cfg(not(feature = "client-wrath"))]
    LuaApiMut::register_function(
        lua,
        "SetMouselookOverrideBinding",
        set_mouselook_override_binding,
    )?;
    Ok(())
}

fn register_binding_persistence_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "SaveBindings", save_bindings)?;
    LuaApiMut::register_function(lua, "LoadBindings", load_bindings)?;
    Ok(())
}
