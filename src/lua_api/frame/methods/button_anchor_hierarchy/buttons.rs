//! Button state, enable/disable, click, and related methods.

use crate::lua_api::frame::methods::forbidden_aspects::ensure_forbidden_aspect_absent;
use crate::lua_api::frame::methods::methods_helpers::{
    can_change_protected_state_for, emit_addon_action_blocked,
};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, call_function_state, create_string, extract_frame_id,
    frame_id_from_stack, frame_ref, get_or_create_frame_fields, table_get, table_set,
    val_to_string,
};
use crate::lua_api::script_helpers::{
    ScriptSource, call_error_handler_state, for_each_dispatch_script, get_scripts_for_dispatch,
    run_script_entry, run_script_entry_from,
};
use crate::lua_api::sim_substates::ClickBinding;
use crate::lua_bridge::{FromStack, stack_val};
use crate::widget::{frame_is_button, frame_key_click_registration_matches};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

// ── Button attribute helpers ──────────────────────────────────────────────────

pub(super) fn button_enabled(frame: &crate::widget::Frame) -> bool {
    frame
        .attributes
        .get("__enabled")
        .and_then(|value| match value {
            crate::widget::AttributeValue::Boolean(value) => Some(*value),
            _ => None,
        })
        .unwrap_or(true)
}

pub(super) fn sync_button_slot_visibility(sim: &mut crate::lua_api::SimState, button_id: u64) {
    for key in [
        "NormalTexture",
        "PushedTexture",
        "DisabledTexture",
        "CheckedTexture",
        "DisabledCheckedTexture",
    ] {
        let child_id = sim
            .widgets
            .get(button_id)
            .and_then(|button| button.children_keys.get(key).copied());
        if let Some(child_id) = child_id {
            let should_show = super::textures::button_texture_should_show(sim, button_id, key);
            sim.widgets.set_visible(child_id, should_show);
        }
    }
}

pub(super) fn set_button_enabled_value(
    state: &mut LuaState,
    id: u64,
    enabled: bool,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    let changed = sim
        .widgets
        .get(id)
        .map(|frame| button_enabled(frame) != enabled)
        .unwrap_or(false);
    if changed {
        if let Some(frame) = sim.widgets.get_mut_visual(id) {
            frame.attributes.insert(
                "__enabled".to_string(),
                crate::widget::AttributeValue::Boolean(enabled),
            );
            if !enabled {
                frame.button_state = 0;
            }
        }
        sync_button_slot_visibility(&mut sim, id);
    }
    drop(sim);
    if changed {
        refresh_button_font(state, id)?;
    }
    Ok(())
}

// ── Button methods ────────────────────────────────────────────────────────────

pub(super) fn is_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (enabled, secret) = {
        let sim = borrow_state(state)?;
        let frame = sim.widgets.get(id);
        let enabled = frame.map(button_enabled).unwrap_or(true);
        let secret = cfg!(feature = "retail-12-0-7")
            && frame.is_some_and(|frame| frame.secret_button_state || frame.secret_button_enabled);
        (enabled, secret)
    };
    let value = if secret {
        rilua::table_security::wrap_host_secret_bool(state, enabled)
    } else if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        // 12340 Button:IsEnabled returns the numbers 1 and 0, not a boolean: the
        // original consumers compare the result with those literals
        // (FrameXML/MainMenuBarMicroButtons.xml:13,16 and :246,257;
        // FrameXML/UIPanelTemplates.xml:68,76,84,92; FrameXML/LootFrame.xml:71;
        // FrameXML/LFDFrame.xml:59; FrameXML/KnowledgeBaseFrame.xml:258;
        // FrameXML/ChannelFrame.lua:258; FrameXML/PaperDollFrame.xml:1440;
        // FrameXML/TutorialFrame.lua:835).
        Val::Num(if enabled { 1.0 } else { 0.0 })
    } else {
        Val::Bool(enabled)
    };
    state.push(value);
    Ok(1)
}

/// Fire all registered `OnEnable` or `OnDisable` bindings in order.
fn fire_enable_disable_script(state: &mut LuaState, id: u64, enabled: bool) -> LuaResult<()> {
    let handler_name = if enabled { "OnEnable" } else { "OnDisable" };
    let handlers = get_scripts_for_dispatch(state, id, handler_name);
    if handlers.is_empty() {
        return Ok(());
    }
    let frame = frame_ref(state, id)?;
    for_each_dispatch_script(state, &handlers, &[frame], |state, handler| {
        if let Err(error) = run_script_entry(state, handler, &[frame], call_function_state) {
            call_error_handler_state(state, &error.to_string());
        }
        Ok(())
    })
}

pub(super) fn set_enabled(state: &mut LuaState) -> LuaResult<u32> {
    let secret = super::super::secret_origin::authenticate_retail_arguments(state)?;
    let id = frame_id_from_stack(state, 1)?;
    let enabled = bool::from_stack(state, 2).ok().unwrap_or(true);
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "SetEnabled");
        return Ok(0);
    }
    let changed = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .map(|f| button_enabled(f) != enabled)
            .unwrap_or(false)
    };
    if cfg!(feature = "retail-12-0-7") {
        if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
            // INFERRED: public overwrite clears only this input's origin.
            frame.secret_button_enabled = secret;
        }
    }
    set_button_enabled_value(state, id, enabled)?;
    if changed {
        fire_enable_disable_script(state, id, enabled)?;
    }
    Ok(0)
}

pub(super) fn enable(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "Enable");
        return Ok(0);
    }
    let was_disabled = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .map(|f| !button_enabled(f))
            .unwrap_or(false)
    };
    set_button_enabled_value(state, id, true)?;
    if was_disabled {
        fire_enable_disable_script(state, id, true)?;
    }
    Ok(0)
}

pub(super) fn disable(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "Disable");
        return Ok(0);
    }
    let was_enabled = {
        let sim = borrow_state(state)?;
        sim.widgets.get(id).map(button_enabled).unwrap_or(true)
    };
    set_button_enabled_value(state, id, false)?;
    if was_enabled {
        fire_enable_disable_script(state, id, false)?;
    }
    Ok(0)
}

pub(super) fn register_for_clicks(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let buttons = collect_click_registration_args(state, 2);
    if !can_change_protected_state_for(state, id) {
        emit_addon_action_blocked(state, id, "RegisterForClicks");
        return Ok(0);
    }
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.registered_click_buttons = buttons;
    }
    Ok(0)
}

fn collect_click_registration_args(
    state: &mut LuaState,
    start: i32,
) -> std::collections::HashSet<String> {
    let mut buttons = std::collections::HashSet::new();
    let mut index = start;
    loop {
        let value = stack_val(state, index);
        if value == Val::Nil {
            break;
        }
        if let Some(button) = val_to_string(state, value) {
            buttons.insert(button);
        }
        index += 1;
    }
    buttons
}

fn parse_button_state_token(name: &str) -> LuaResult<(bool, bool)> {
    match name.to_ascii_uppercase().as_str() {
        "NORMAL" => Ok((true, false)),
        "PUSHED" => Ok((true, true)),
        "DISABLED" => Ok((false, false)),
        _ => Err(runtime_error(format!(
            "Button:SetButtonState(): Invalid button state \"{name}\""
        ))),
    }
}

fn write_button_state_fields(
    state: &mut LuaState,
    id: u64,
    pushed: bool,
    secret: bool,
) -> LuaResult<()> {
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.button_state = if pushed { 1 } else { 0 };
        if cfg!(feature = "retail-12-0-7") {
            // INFERRED: public overwrite clears only this input's origin.
            frame.secret_button_state = secret;
        }
    }
    sync_button_slot_visibility(&mut sim, id);
    Ok(())
}

pub(super) fn set_button_state(state: &mut LuaState) -> LuaResult<u32> {
    let secret = super::super::secret_origin::authenticate_retail_arguments(state)?;
    let id = frame_id_from_stack(state, 1)?;
    let state_name = String::from_stack(state, 2)?;
    let (enabled, pushed) = parse_button_state_token(&state_name)?;
    let was_enabled = borrow_state(state)?
        .widgets
        .get(id)
        .map(button_enabled)
        .unwrap_or(true);
    set_button_enabled_value(state, id, enabled)?;
    write_button_state_fields(state, id, pushed, secret)?;
    refresh_button_font(state, id)?;
    if was_enabled != enabled {
        fire_enable_disable_script(state, id, enabled)?;
    }
    Ok(0)
}

pub(super) fn get_button_state(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let (enabled, pushed, secret) = {
        let sim = borrow_state(state)?;
        let frame = sim.widgets.get(id);
        let enabled = frame.map(button_enabled).unwrap_or(true);
        let pushed = frame.is_some_and(|frame| frame.button_state == 1);
        let secret = cfg!(feature = "retail-12-0-7")
            && frame.is_some_and(|frame| frame.secret_button_state || frame.secret_button_enabled);
        (enabled, pushed, secret)
    };
    let name = if !enabled {
        "DISABLED"
    } else if pushed {
        "PUSHED"
    } else {
        "NORMAL"
    };
    let name_val = if secret {
        rilua::table_security::wrap_host_secret_string(state, name)
    } else {
        create_string(state, name)
    };
    state.push(name_val);
    Ok(1)
}

pub(super) fn is_down(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let is_down = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .map(|frame| frame.button_state == 1)
            .unwrap_or(false)
    };
    state.push(Val::Bool(is_down));
    Ok(1)
}

pub(super) fn is_over(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let is_over = {
        let fields = get_or_create_frame_fields(state, id);
        matches!(table_get(state, fields, "over"), Val::Bool(true))
    };
    state.push(Val::Bool(is_over));
    Ok(1)
}

pub(super) fn is_down_over(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let is_down = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .map(|frame| frame.button_state == 1)
            .unwrap_or(false)
    };
    let is_over = {
        let fields = get_or_create_frame_fields(state, id);
        matches!(table_get(state, fields, "over"), Val::Bool(true))
    };
    state.push(Val::Bool(is_down && is_over));
    Ok(1)
}

/// VERIFIED (requests 81 and 82): the refusal applies to secure callers too;
/// Mists refuses a tainted caller with the text of the object resolver.
fn ensure_click_not_forbidden(state: &LuaState, id: u64) -> LuaResult<()> {
    let name = {
        let sim = borrow_state(state)?;
        let Some(frame) = sim.widgets.get(id).filter(|frame| frame.forbidden) else {
            return Ok(());
        };
        let unnamed = || frame.widget_type.as_str().to_string();
        frame.name.clone().unwrap_or_else(unnamed)
    };
    if cfg!(feature = "client-mists") && !rilua::api::state_is_secure(state) {
        return Err(runtime_error(
            "Attempt to access forbidden object from code tainted by an AddOn",
        ));
    }
    Err(crate::lua_api::taint::runtime_error_with_taint(
        state,
        &format!("{name}:Click(): :Click cannot be called on Forbidden frames."),
    ))
}

pub(super) fn click(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    ensure_click_not_forbidden(state, id)?;
    ensure_forbidden_aspect_absent(state, id, "ScriptedInput")?;
    let button_name =
        val_to_string(state, stack_val(state, 2)).unwrap_or_else(|| "LeftButton".to_string());
    let down = bool::from_stack(state, 3).unwrap_or(false);
    perform_click(state, id, &button_name, down)?;
    Ok(0)
}

/// The Button or CheckButton that a click binding names, if it exists.
pub(crate) fn find_bound_button(sim: &crate::lua_api::SimState, name: &str) -> Option<u64> {
    sim.widgets
        .get_id_by_name(name)
        .filter(|id| sim.widgets.get(*id).is_some_and(frame_is_button))
}

/// A key press (`down`) or release on a click binding. The key is a hardware
/// input: the button clicks only on an edge that it registered for some mouse
/// button, and a hidden button still clicks.
pub(crate) fn click_from_key_binding(
    state: &mut LuaState,
    binding: &ClickBinding,
    down: bool,
) -> LuaResult<()> {
    let target = {
        let sim = borrow_state(state)?;
        find_bound_button(&sim, &binding.button_name).filter(|id| {
            sim.widgets.get(*id).is_some_and(|frame| {
                button_enabled(frame) && frame_key_click_registration_matches(frame, down)
            })
        })
    };
    match target {
        Some(id) => perform_click(state, id, &binding.mouse_button, down),
        None => Ok(()),
    }
}

fn perform_click(state: &mut LuaState, id: u64, button_name: &str, down: bool) -> LuaResult<()> {
    crate::lua_api::frame::methods::widgets::toggle_checkbutton_for_click(state, id)?;
    if !begin_click(state, id)? {
        return Ok(());
    }
    let result = dispatch_click_scripts(state, id, button_name, down);
    end_click(state, id);
    result
}

fn dispatch_click_scripts(
    state: &mut LuaState,
    id: u64,
    button_name: &str,
    down: bool,
) -> LuaResult<()> {
    let self_ref = frame_ref(state, id)?;
    let button = create_string(state, button_name);
    let args = [self_ref, button, Val::Bool(down)];
    let click_button =
        crate::lua_api::globals::real::modifier_keys::click_button_number(button_name);
    let previous = if let Some(button) = click_button {
        Some(
            borrow_state_mut(state)?
                .mouse_buttons
                .script_button
                .replace(button),
        )
    } else {
        None
    };
    dispatch_button_handlers(state, id, &args)?;
    if let Some(previous) = previous {
        borrow_state_mut(state)?.mouse_buttons.script_button = previous;
    }
    Ok(())
}

fn dispatch_button_handlers(state: &mut LuaState, id: u64, args: &[Val]) -> LuaResult<()> {
    for script in ["PreClick", "OnClick", "PostClick"] {
        let handlers = get_scripts_for_dispatch(state, id, script);
        for_each_dispatch_script(state, &handlers, args, |state, handler| {
            if let Err(error) = run_script_entry_from(
                state,
                ScriptSource::CallerOrStored,
                handler,
                args,
                call_function_state,
            ) {
                call_error_handler_state(state, &error.to_string());
            }
            Ok(())
        })?;
    }
    Ok(())
}

fn begin_click(state: &mut LuaState, id: u64) -> LuaResult<bool> {
    let mut sim = borrow_state_mut(state)?;
    let Some(frame) = sim.widgets.get_mut(id) else {
        return Ok(false);
    };
    if frame.click_depth > 0 || !button_enabled(frame) {
        return Ok(false);
    }
    frame.click_depth = 1;
    Ok(true)
}

fn end_click(state: &mut LuaState, id: u64) {
    if let Ok(mut sim) = borrow_state_mut(state)
        && let Some(frame) = sim.widgets.get_mut(id)
    {
        frame.click_depth = 0;
    }
}

pub(super) fn set_item_button_scale(state: &mut LuaState) -> LuaResult<u32> {
    let self_table = stack_val(state, 1);
    if let Some(self_id) = extract_frame_id(state, self_table) {
        let fields = get_or_create_frame_fields(state, self_id);
        let override_fn = table_get(state, fields, "SetItemButtonScale");
        if matches!(override_fn, Val::Function(_)) {
            let arg_count = state.top.saturating_sub(state.base) as i32;
            let args: Vec<Val> = (1..=arg_count)
                .map(|index| stack_val(state, index))
                .collect();
            let _ = call_function_state(state, override_fn, &args)?;
            return Ok(0);
        }
        table_set(state, fields, "itemButtonScale", stack_val(state, 2));
    }
    let scale = f64::from_stack(state, 2)?;
    let count = table_get(state, self_table, "Count");
    if let Some(count_id) = extract_frame_id(state, count) {
        let mut sim = borrow_state_mut(state)?;
        if let Some(frame) = sim.widgets.get_mut_visual(count_id) {
            frame.scale = scale as f32;
        }
    }
    Ok(0)
}

pub(super) fn calculate_action(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let result = {
        let sim = borrow_state(state)?;
        let frame = sim.widgets.get(id);
        let button_id = frame.map(|widget| widget.user_id).unwrap_or(0);
        if button_id > 0 {
            button_id
        } else {
            frame
                .and_then(|widget| widget.attributes.get("action"))
                .and_then(|value| match value {
                    crate::widget::AttributeValue::Number(number) => Some(*number as i32),
                    _ => None,
                })
                .unwrap_or(1)
        }
    };
    state.push(Val::Num(result as f64));
    Ok(1)
}

// ── Button font objects ───────────────────────────────────────────────────────

use crate::lua_api::methods::registry_table_or_create;

fn get_or_create_button_font_store(state: &mut LuaState) -> Val {
    registry_table_or_create(state, "__button_font_objects")
}

pub(super) fn has_normal_font_object(state: &mut LuaState, id: u64) -> bool {
    let store = get_or_create_button_font_store(state);
    !matches!(table_get(state, store, &format!("{id}:normal")), Val::Nil)
}

pub(super) fn set_normal_font_object(state: &mut LuaState) -> LuaResult<u32> {
    set_button_font_object(state, "normal")
}

fn active_button_font_slot(state: &LuaState, id: u64) -> LuaResult<Option<&'static str>> {
    let sim = borrow_state(state)?;
    let Some(frame) = sim.widgets.get(id) else {
        return Ok(None);
    };
    if !matches!(
        frame.widget_type,
        crate::widget::WidgetType::Button | crate::widget::WidgetType::CheckButton
    ) {
        return Ok(None);
    }
    // Text highlight remains active while pushed, unlike highlight textures.
    Ok(Some(if !button_enabled(frame) {
        "disabled"
    } else if frame.highlight_locked || sim.hovered_frame == Some(id) {
        "highlight"
    } else {
        "normal"
    }))
}

pub fn refresh_button_font(state: &mut LuaState, id: u64) -> LuaResult<()> {
    let Some(slot) = active_button_font_slot(state, id)? else {
        return Ok(());
    };
    let store = get_or_create_button_font_store(state);
    let font_object = table_get(state, store, &format!("{id}:{slot}"));
    if !matches!(font_object, Val::Table(_)) {
        return Ok(());
    }
    let new_child = super::font_strings::find_existing_text_child(state, id).is_none();
    if let Some(child_id) = super::font_strings::ensure_button_text_child(state, id)? {
        super::font_strings::project_font_object_for_frame(state, child_id, font_object)?;
        if new_child {
            super::font_strings::anchor_new_button_text(state, id, child_id)?;
        }
    }
    Ok(())
}

fn set_button_font_object(state: &mut LuaState, slot: &str) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let font_object = resolve_font_object_arg(state, 2);
    let store = get_or_create_button_font_store(state);
    table_set(state, store, &format!("{id}:{slot}"), font_object);
    if active_button_font_slot(state, id)? == Some(slot) {
        refresh_button_font(state, id)?;
    }
    Ok(0)
}

fn resolve_font_object_arg(state: &mut LuaState, index: i32) -> Val {
    let raw = stack_val(state, index);
    if let Val::Str(_) = raw {
        if let Some(name) = String::from_stack(state, index).ok() {
            let resolved = table_get(state, Val::Table(state.global), &name);
            if matches!(resolved, Val::Table(_)) {
                return resolved;
            }
        }
    }
    raw
}

pub(super) fn get_normal_font_object(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let store = get_or_create_button_font_store(state);
    let font_object = table_get(state, store, &format!("{id}:normal"));
    state.push(font_object);
    Ok(1)
}

pub(super) fn set_highlight_font_object(state: &mut LuaState) -> LuaResult<u32> {
    set_button_font_object(state, "highlight")
}

pub(super) fn get_highlight_font_object(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let store = get_or_create_button_font_store(state);
    let font_object = table_get(state, store, &format!("{id}:highlight"));
    state.push(font_object);
    Ok(1)
}

pub(super) fn set_disabled_font_object(state: &mut LuaState) -> LuaResult<u32> {
    set_button_font_object(state, "disabled")
}

pub(super) fn get_disabled_font_object(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let store = get_or_create_button_font_store(state);
    let font_object = table_get(state, store, &format!("{id}:disabled"));
    state.push(font_object);
    Ok(1)
}

// ── Pushed text offset ────────────────────────────────────────────────────────

pub(super) fn set_pushed_text_offset(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let x = f64::from_stack(state, 2)? as f32;
    let y = f64::from_stack(state, 3)? as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.pushed_text_offset = (x, y);
    }
    Ok(0)
}

pub(super) fn get_pushed_text_offset(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::IntoStack;
    let id = frame_id_from_stack(state, 1)?;
    let (x, y) = {
        let sim = borrow_state(state)?;
        sim.widgets
            .get(id)
            .map(|f| f.pushed_text_offset)
            .unwrap_or((0.0, 0.0))
    };
    (x as f64, y as f64).into_stack(state)
}
