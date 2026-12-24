//! Keybinding global registrations.
//! Backs WoW's binding API against `SimState.keybindings` plus a static command registry.

#[path = "keybindings_c_api.rs"]
mod keybindings_c_api;
#[path = "keybindings_named_actions.rs"]
mod named_actions;

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::frame::methods::button_anchor_hierarchy::{
    click_from_key_binding, find_bound_button,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, extract_frame_id,
    frame_ref, pcall_function, table_get, table_set_static,
};
use crate::lua_api::script_helpers::{
    call_error_handler_state, get_dispatch_script, run_script_entry,
};
use crate::lua_api::sim_substates::{
    BindingBody, BindingChord, ClickBinding, OverrideBinding, PendingRelease,
};
use crate::lua_bridge::{FromStack, IntoStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use std::time::Instant;

// ── Binding action registry ───────────────────────────────────────────────────

/// A binding action definition: action name → the Lua statement(s) to execute.
pub struct BindingAction {
    pub action: &'static str,
    pub category: &'static str,
    pub lua_code: &'static str,
}

/// Mists, Era and Anniversary load no vendor binding body, so this table calls the
/// functions of their `Bindings_Mists.xml` and `Bindings_Vanilla.xml`.
const CLASSIC_PANELS: bool = matches!(
    ACTIVE,
    ClientProfile::Mists | ClientProfile::Era | ClientProfile::Anniversary
);

const fn panel_code(classic: &'static str, modern: &'static str) -> &'static str {
    if CLASSIC_PANELS { classic } else { modern }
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

/// Full set of binding actions (mirrors master `keybindings.rs`).
pub const BINDING_ACTIONS: &[BindingAction] = &[
    BindingAction {
        action: "OPENCHAT",
        category: "BINDING_HEADER_CHAT",
        lua_code: "ChatFrame_OpenChat(\"\")",
    },
    BindingAction {
        action: "ACTIONBUTTON1",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(1) ActionButtonUp(1)",
    },
    BindingAction {
        action: "ACTIONBUTTON2",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(2) ActionButtonUp(2)",
    },
    BindingAction {
        action: "ACTIONBUTTON3",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(3) ActionButtonUp(3)",
    },
    BindingAction {
        action: "ACTIONBUTTON4",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(4) ActionButtonUp(4)",
    },
    BindingAction {
        action: "ACTIONBUTTON5",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(5) ActionButtonUp(5)",
    },
    BindingAction {
        action: "ACTIONBUTTON6",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(6) ActionButtonUp(6)",
    },
    BindingAction {
        action: "ACTIONBUTTON7",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(7) ActionButtonUp(7)",
    },
    BindingAction {
        action: "ACTIONBUTTON8",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(8) ActionButtonUp(8)",
    },
    BindingAction {
        action: "ACTIONBUTTON9",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(9) ActionButtonUp(9)",
    },
    BindingAction {
        action: "ACTIONBUTTON10",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(10) ActionButtonUp(10)",
    },
    BindingAction {
        action: "ACTIONBUTTON11",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(11) ActionButtonUp(11)",
    },
    BindingAction {
        action: "ACTIONBUTTON12",
        category: "BINDING_HEADER_ACTIONBAR",
        lua_code: "ActionButtonDown(12) ActionButtonUp(12)",
    },
    BindingAction {
        action: "TARGETNEARESTENEMY",
        category: "BINDING_HEADER_TARGETING",
        lua_code: "TargetUnit('enemy1')",
    },
    BindingAction {
        action: "TARGETSELF",
        category: "BINDING_HEADER_TARGETING",
        lua_code: "TargetUnit('player')",
    },
    BindingAction {
        action: "TARGETPARTYMEMBER1",
        category: "BINDING_HEADER_TARGETING",
        lua_code: "TargetUnit('party1')",
    },
    BindingAction {
        action: "TARGETPARTYMEMBER2",
        category: "BINDING_HEADER_TARGETING",
        lua_code: "TargetUnit('party2')",
    },
    BindingAction {
        action: "TARGETPARTYMEMBER3",
        category: "BINDING_HEADER_TARGETING",
        lua_code: "TargetUnit('party3')",
    },
    BindingAction {
        action: "TARGETPARTYMEMBER4",
        category: "BINDING_HEADER_TARGETING",
        lua_code: "TargetUnit('party4')",
    },
    BindingAction {
        action: "INTERACTTARGET",
        category: "BINDING_HEADER_TARGETING",
        lua_code: "",
    },
    BindingAction {
        action: "TOGGLEGAMEMENU",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleGameMenu()",
    },
    BindingAction {
        action: "TOGGLEBACKPACK",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleBackpack()",
    },
    BindingAction {
        action: "TOGGLEBAG1",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleBag(4)",
    },
    BindingAction {
        action: "TOGGLEBAG2",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleBag(3)",
    },
    BindingAction {
        action: "TOGGLEBAG3",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleBag(2)",
    },
    BindingAction {
        action: "TOGGLEBAG4",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleBag(1)",
    },
    BindingAction {
        action: "OPENALLBAGS",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleAllBags()",
    },
    BindingAction {
        action: "TOGGLECHARACTER0",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleCharacter(\"PaperDollFrame\")",
    },
    BindingAction {
        action: "TOGGLECHARACTER2",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleCharacter(\"ReputationFrame\")",
    },
    BindingAction {
        action: "TOGGLESPELLBOOK",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: panel_code(
            "ToggleSpellBook(BOOKTYPE_SPELL)",
            "PlayerSpellsUtil.ToggleSpellBookFrame()",
        ),
    },
    // The Bindings XML of Wrath, Era and Anniversary has no such binding.
    #[cfg(not(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    )))]
    BindingAction {
        action: "TOGGLEPROFESSIONBOOK",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: panel_code(
            "ToggleSpellBook(BOOKTYPE_PROFESSION)",
            "ToggleProfessionsBook()",
        ),
    },
    BindingAction {
        action: "TOGGLETALENTS",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: panel_code(
            "ToggleTalentFrame()",
            "PlayerSpellsUtil.ToggleClassTalentFrame()",
        ),
    },
    BindingAction {
        action: "TOGGLEACHIEVEMENT",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleAchievementFrame()",
    },
    BindingAction {
        action: "TOGGLEQUESTLOG",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleQuestLog()",
    },
    BindingAction {
        action: "TOGGLEWORLDMAP",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleWorldMap()",
    },
    BindingAction {
        action: "TOGGLEGUILDTAB",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleGuildFrame()",
    },
    BindingAction {
        action: "TOGGLESOCIAL",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "if not FriendsFrame then C_AddOns.LoadAddOn('Blizzard_FriendsFrame') end if ToggleFriendsFrame then ToggleFriendsFrame() end",
    },
    BindingAction {
        action: "TOGGLEGROUPFINDER",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "if not PVEFrame_ToggleFrame then C_AddOns.LoadAddOn('Blizzard_GroupFinder') end if PVEFrame_ToggleFrame then PVEFrame_ToggleFrame() end",
    },
    BindingAction {
        action: "TOGGLECOLLECTIONS",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleCollectionsJournal()",
    },
    BindingAction {
        action: "TOGGLEENCOUNTERJOURNAL",
        category: "BINDING_HEADER_INTERFACE",
        lua_code: "ToggleEncounterJournal()",
    },
    BindingAction {
        action: "TOGGLESIMCOMMANDS",
        category: "BINDING_HEADER_OTHER",
        lua_code: "if SimCommands then SimCommands:Toggle() end",
    },
    BindingAction {
        action: "QUIT",
        category: "BINDING_HEADER_OTHER",
        lua_code: "Quit()",
    },
];

// INFERRED: use the category and order in the pinned Blizzard_FrameXML/Bindings_Standard.xml.
fn binding_category(action: &str) -> &'static str {
    BINDING_ACTIONS
        .iter()
        .find(|binding| binding.action == action)
        .map_or("BINDING_HEADER_OTHER", |binding| binding.category)
}

fn binding_row_actions(bindings: &crate::lua_api::sim_substates::Keybindings) -> Vec<&str> {
    let mut rows: Vec<_> = BINDING_ACTIONS
        .iter()
        .map(|binding| binding.action)
        .collect();
    for (_, action) in &bindings.base {
        if !rows.contains(&action.as_str()) {
            rows.push(action);
        }
    }
    rows
}

fn effective_binding_keys(
    state: &mut LuaState,
    action: &str,
) -> LuaResult<(Option<String>, Option<String>)> {
    Ok(borrow_state(state)?.keybindings.keys_for_action(action))
}

fn push_binding_row(state: &mut LuaState, action: &str) -> LuaResult<u32> {
    let (binding1, binding2) = effective_binding_keys(state, action)?;
    let category = create_string(state, binding_category(action));
    let action = create_string(state, action);
    state.push(action);
    state.push(category);
    push_opt_string(state, binding1);
    push_opt_string(state, binding2);
    Ok(4)
}

/// Default key→action assignments seeded by `init_keybindings`.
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
        action: "TOGGLEGROUPFINDER",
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
    state.keybindings.pending_releases.clear();
}

fn reset_working_bindings(bindings: &mut crate::lua_api::sim_substates::Keybindings) {
    bindings.base = DEFAULT_KEYS
        .iter()
        .map(|entry| (entry.key.to_string(), entry.action.to_string()))
        .collect();
    bindings.unbound.clear();
}

/// Run the binding of a pressed chord: the first action of its lookup order that
/// can run. Keeps the chord for the release, which looks it up again.
pub(crate) fn dispatch_key_binding(
    lua: &mut rilua::Lua,
    chord: BindingChord,
) -> crate::Result<bool> {
    let actions = borrow_state(lua.state_mut())?
        .keybindings
        .actions_for_chord(&chord);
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
    Ok(BINDING_ACTIONS.iter().any(|entry| entry.action == action))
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
    let actions = borrow_state(lua.state_mut())?
        .keybindings
        .actions_for_chord(chord);
    for (_, action) in actions {
        if release_binding_action(lua, &action)? {
            break;
        }
    }
    Ok(())
}

fn dispatch_builtin_binding(lua: &mut rilua::Lua, key: &str, action: &str) -> crate::Result<bool> {
    let Some(ba) = BINDING_ACTIONS.iter().find(|b| b.action == action) else {
        return Ok(false);
    };
    crate::logging::eprintln_elapsed(&format!("[keybind] {key} → {action} → {}", ba.lua_code));
    let exec_started = Instant::now();
    let handled = if let Some(path) = parse_noarg_function_path(ba.lua_code) {
        dispatch_noarg_function_path(lua, &path)?
    } else {
        false
    };
    if !handled && let Err(error) = lua.exec(ba.lua_code) {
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
    run_script_entry(state, &handler, |state, handler| {
        call_function_state(state, handler, &[frame, key])
    })?;
    Ok(())
}

pub(crate) fn execute_binding_body(
    state: &mut LuaState,
    body: &crate::lua_api::sim_substates::BindingBody,
    key_state: &str,
) {
    let Val::Function(reference) = body.function else {
        call_error_handler_state(state, "binding body is not a function");
        return;
    };
    let Some(rilua::vm::closure::Closure::Lua(closure)) = state.gc.closures.get(reference) else {
        call_error_handler_state(state, "binding body has no Lua environment");
        return;
    };
    let environment = Val::Table(closure.env);
    let value = create_string(state, key_state);
    table_set_static(state, environment, "keystate", value);
    let result =
        crate::lua_api::script_helpers::call_void_function_state(state, body.function, &[]);
    if let Err(error) = result {
        call_error_handler_state(state, &error);
    }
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
    let action = {
        let sim = borrow_state(state)?;
        binding_row_actions(&sim.keybindings)
            .get(index.wrapping_sub(1) as usize)
            .map(|action| action.to_string())
    };
    if let Some(action) = action {
        return push_binding_row(state, &action);
    }
    state.push(Val::Nil);
    state.push(Val::Nil);
    Ok(2)
}

pub fn get_num_bindings(state: &mut LuaState) -> LuaResult<u32> {
    let n = binding_row_actions(&borrow_state(state)?.keybindings).len() as i32;
    n.into_stack(state)
}

// KeyBindingsDocumentation.lua:213; the simulator currently selects Account.
const ACCOUNT_BINDING_SET: i32 = 1;

pub fn get_current_binding_set(state: &mut LuaState) -> LuaResult<u32> {
    ACCOUNT_BINDING_SET.into_stack(state)
}

pub fn get_binding_text(state: &mut LuaState) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?;
    match key {
        Some(k) => create_string(state, &k).into_stack(state),
        None => create_string(state, "").into_stack(state),
    }
}

pub fn is_binding_for_game_pad(state: &mut LuaState) -> LuaResult<u32> {
    false.into_stack(state)
}

pub fn set_binding(state: &mut LuaState) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let action = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    if key.is_empty() {
        return false.into_stack(state);
    }
    update_working_binding(state, &key, &action)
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
    update_working_binding(state, &key, &action)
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
    update_working_binding(state, &key, &format!("SPELL {spell}"))
}

pub fn set_binding_item(state: &mut LuaState) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let item = binding_target(state, 2)?;
    if key.is_empty() || item.is_empty() {
        return false.into_stack(state);
    }
    update_working_binding(state, &key, &format!("ITEM {item}"))
}

pub fn set_binding_macro(state: &mut LuaState) -> LuaResult<u32> {
    let key = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let macro_name = binding_target(state, 2)?;
    if key.is_empty() || macro_name.is_empty() {
        return false.into_stack(state);
    }
    update_working_binding(state, &key, &format!("MACRO {macro_name}"))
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
    borrow_state_mut(state)?.keybindings.clear_overrides(owner);
    Ok(0)
}

pub fn save_bindings(state: &mut LuaState) -> LuaResult<u32> {
    if Option::<i32>::from_stack(state, 1)? == Some(ACCOUNT_BINDING_SET) {
        borrow_state_mut(state)?.keybindings.commit_working();
    }
    Ok(0)
}

pub fn load_bindings(state: &mut LuaState) -> LuaResult<u32> {
    const DEFAULT_BINDING_SET: i32 = 0; // KeyBindingsDocumentation.lua:212
    let set = Option::<i32>::from_stack(state, 1)?;
    {
        let mut sim = borrow_state_mut(state)?;
        match set {
            Some(DEFAULT_BINDING_SET) => reset_working_bindings(&mut sim.keybindings),
            Some(ACCOUNT_BINDING_SET) => sim.keybindings.restore_committed(),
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
    Ok(())
}

fn register_binding_persistence_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "SaveBindings", save_bindings)?;
    LuaApiMut::register_function(lua, "LoadBindings", load_bindings)?;
    Ok(())
}
