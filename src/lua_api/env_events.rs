use super::env::WowLuaEnv;
use super::env_init::record_addon_time;
use super::handler_timing;
use super::state::SimState;
use crate::Result;
use crate::lua_api::methods::{
    call_function as call_rilua_function, create_string, frame_ref, val_to_string,
};
use crate::lua_api::script_helpers::{
    ScriptBinding, ScriptDispatchHandler, ScriptRun, error_with_traceback,
    event_matches_unit_filter, for_each_dispatch_script, get_event_listeners, get_script,
    get_scripts_for_dispatch, handler_message, report_failed_handler_if_marked,
    report_handler_error, root_dispatch_values, run_script_entry_with_report,
};
use rilua::{LuaApi, LuaApiMut, Val};
use std::cell::RefCell;
use std::collections::HashMap;
use std::env;
use std::rc::Rc;
use std::time::{Duration, Instant};

type EventTraceLabel = (String, Instant);

pub(crate) fn event_dispatch_trace_enabled(event: &str) -> bool {
    let Some(filter) = env::var_os("WOW_SIM_TRACE_EVENT_DISPATCH") else {
        return false;
    };
    let filter = filter.to_string_lossy();
    filter == "*" || filter.split(',').any(|name| name.trim() == event)
}

fn trace_event_phase(event: &str, phase: &str, started: Instant) {
    if !event_dispatch_trace_enabled(event) {
        return;
    }
    eprintln!(
        "[event-dispatch] event={event} phase={phase} duration_ms={:.3}",
        started.elapsed().as_secs_f64() * 1000.0
    );
}

fn should_skip_startup_actionbar_dispatch(state: &SimState, widget_id: u64, event: &str) -> bool {
    if event != "PLAYER_ENTERING_WORLD" {
        return false;
    }

    matches!(
        state
            .widgets
            .get(widget_id)
            .and_then(|frame| frame.name.as_deref()),
        Some("ActionBarButtonEventsFrame" | "ActionBarController")
    )
}

fn should_skip_mists_addon_player_login(
    state: &SimState,
    addon_idx: Option<u16>,
    event: &str,
) -> bool {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Mists {
        return false;
    }
    if event != "PLAYER_LOGIN" {
        return false;
    }

    let Some(addon_idx) = addon_idx else {
        return false;
    };

    state
        .addons
        .get(addon_idx as usize)
        .map(|addon| addon.folder_name == "ElvUI_Libraries")
        .unwrap_or(false)
}

fn log_widget_handler_timing(
    state: &Rc<RefCell<SimState>>,
    widget_id: u64,
    addon_idx: Option<u16>,
    handler_name: &str,
    duration: Duration,
    source: Option<&str>,
) {
    if !handler_timing::should_log(duration) {
        return;
    }

    let (addon_name, frame_name) = {
        let sim = state.borrow();
        let addon_name = addon_idx
            .and_then(|idx| sim.addons.get(idx as usize))
            .map(|addon| addon.folder_name.clone());
        let frame_name = sim
            .widgets
            .get(widget_id)
            .and_then(|frame| frame.name.clone());
        (addon_name, frame_name)
    };

    handler_timing::log_with_source(
        addon_name.as_deref(),
        handler_name,
        frame_name.as_deref(),
        widget_id,
        duration,
        source,
    );
}

fn widget_handler_source_label(state: &rilua::vm::state::LuaState, handler: Val) -> Option<String> {
    let Val::Function(func_ref) = handler else {
        return None;
    };
    handler_timing::lua_closure_source_label(state, func_ref)
}

fn widget_handler_error_message(
    state: &Rc<RefCell<SimState>>,
    widget_id: u64,
    addon_idx: Option<u16>,
    handler_name: &str,
    source: Option<&str>,
    error: &str,
) -> String {
    let (addon_name, frame_name) = {
        let sim = state.borrow();
        let addon_name = addon_idx
            .and_then(|idx| sim.addons.get(idx as usize))
            .map(|addon| addon.folder_name.clone())
            .unwrap_or_else(|| "__BuiltIn".to_string());
        let frame_name = sim
            .widgets
            .get(widget_id)
            .and_then(|frame| frame.name.clone())
            .unwrap_or_else(|| format!("#{widget_id}"));
        (addon_name, frame_name)
    };

    let mut message = format!("[{handler_name}] frame={frame_name} addon={addon_name}");
    if let Some(source) = source.filter(|source| !source.is_empty()) {
        message.push_str(" source=");
        message.push_str(source);
    }
    message.push_str(": ");
    message.push_str(error);
    message
}

fn global_hash_entries(
    state: &rilua::vm::state::LuaState,
    globals: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> Vec<(Val, Val)> {
    state
        .gc
        .tables
        .get(globals)
        .map(|table| table.hash_entries())
        .unwrap_or_default()
}

fn slash_command_name(key: &str) -> Option<&str> {
    if !key.starts_with("SLASH_") {
        return None;
    }
    let suffix = &key[6..];
    let name = suffix.trim_end_matches(|c: char| c.is_ascii_digit());
    (!name.is_empty()).then_some(name)
}

fn matching_slash_handlers(
    state: &mut rilua::vm::state::LuaState,
    globals: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    slash_table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
    command: &str,
) -> Vec<(String, Val)> {
    let entries = global_hash_entries(state, globals);
    let mut matches = Vec::new();

    for (key, value) in entries {
        let Some(key_string) = val_to_string(state, key) else {
            continue;
        };
        let Some(name) = slash_command_name(&key_string) else {
            continue;
        };
        let Some(slash_command) = val_to_string(state, value) else {
            continue;
        };
        if slash_command.to_lowercase() != command {
            continue;
        }

        let handler_key = state.gc.intern_string(name.as_bytes());
        let handler = state
            .gc
            .tables
            .get(slash_table_ref)
            .map(|table| table.get_str(handler_key, &state.gc.string_arena))
            .unwrap_or(Val::Nil);
        matches.push((name.to_string(), handler));
    }

    matches
}

impl WowLuaEnv {
    /// Supply an account-currency response and notify listeners.
    #[cfg(feature = "retail-12-1-5")]
    pub fn complete_account_currency_request(
        &self,
        rows: Vec<crate::lua_api::globals::currency_data::CurrencyEntry>,
    ) -> Result<()> {
        self.state()
            .borrow_mut()
            .currency_list
            .complete_account_request(rows);
        self.fire_event("ACCOUNT_CHARACTER_CURRENCY_DATA_RECEIVED")
    }

    /// Set a server-mirrored CVar for this simulated client.
    ///
    /// R38 verifies that a changed `bpayStoreEnable` value emits one
    /// `STORE_STATUS_CHANGED` event with no payload and no `CVAR_UPDATE` on
    /// PTR 12.1.7 and in the limited Retail 12.1.5 comparison. `shop2Enabled`
    /// emits no Lua event on initialized paths; first-use behavior is UNKNOWN.
    /// R75 PTR override input writes first, then posts STORE_STATUS_CHANGED.
    /// Duplicate-write suppression is unknown; no equality policy is added.
    pub fn set_server_mirrored_cvar(&self, name: &str, value: &str) -> Result<()> {
        let previous_value = {
            let state = self.state();
            let state = state.borrow();
            state
                .cvars
                .set_server_mirrored(name, value)
                .ok_or_else(|| {
                    crate::Error::Other(format!(
                        "unsupported server-mirrored CVar input for this client: {name}"
                    ))
                })?
        };
        let store_status_changed = name.eq_ignore_ascii_case("bpayStoreEnable")
            && matches!(
                crate::client_profile::ACTIVE,
                crate::client_profile::ClientProfile::Retail
                    | crate::client_profile::ClientProfile::Ptr
            )
            && previous_value != value;

        let override_status_changed = crate::client_profile::ACTIVE
            == crate::client_profile::ClientProfile::Ptr
            && name.eq_ignore_ascii_case("rewardsShopOverrideEnabled");
        if store_status_changed || override_status_changed {
            self.fire_event("STORE_STATUS_CHANGED")?;
        }
        Ok(())
    }

    /// Replace supplied Calendar day rows and notify Retail/Forever on count changes.
    pub fn replace_calendar_day_events(
        &self,
        events: HashMap<
            (i32, u32),
            Vec<crate::c_api::c_calendar::day_event_record::CalendarDayEventRecord>,
        >,
    ) -> Result<()> {
        let pending_count_changed = {
            let mut state = self.state.borrow_mut();
            let previous_count = crate::c_api::c_calendar::count_pending_calendar_invites(
                &state.calendar_day_events,
            );
            let next_count = crate::c_api::c_calendar::count_pending_calendar_invites(&events);
            state.calendar_day_events = events;
            previous_count != next_count
        };
        let supports_invite_updates = crate::client_profile::ACTIVE.shares_retail_12_api();
        if pending_count_changed && supports_invite_updates {
            self.fire_event("CALENDAR_UPDATE_PENDING_INVITES")?;
        }
        Ok(())
    }

    /// Fire an event to all registered frames.
    pub fn fire_event(&self, event: &str) -> Result<()> {
        self.fire_event_with_args(event, &[])
    }

    /// Fire `UNIT_AURA(unit, <UnitAuraUpdateInfo>)` with the native full-update
    /// payload and the payload secrecy applied to live aura updates.
    pub fn fire_unit_aura_full_update(&self, unit: &str) -> Result<()> {
        let info = crate::c_api::unit_aura_access::full_update_payload(
            self.lua.borrow_mut().state_mut(),
            unit,
        )?;
        // Allocate the token after Lua payload construction can collect.
        let unit = self.lua_string(unit);
        self.fire_event_with_args("UNIT_AURA", &[unit, info])
    }

    /// The health of `unit` changed: the tooltips that show it, then `UNIT_HEALTH`.
    pub fn announce_unit_health(&self, unit: &str) -> Result<()> {
        super::frame::methods::widgets::update_health_bars(
            self.lua.borrow_mut().state_mut(),
            unit,
        )?;
        let tokens = super::globals::unit_api::tokens_of_unit(&self.state().borrow(), unit);
        tokens.iter().try_for_each(|token| {
            self.fire_event_with_args("UNIT_HEALTH", &[self.lua_string(token)])
        })
    }

    /// Fire an event with arguments to all registered frames.
    pub fn fire_event_with_args(&self, event: &str, args: &[Val]) -> Result<()> {
        let saved_top = {
            let mut lua = self.lua.borrow_mut();
            let state = lua.state_mut();
            let saved_top = state.top;
            for value in args {
                state.push(*value);
            }
            saved_top
        };
        // Individual calls unroot their arguments before invoking error handlers.
        let result = self.fire_rooted_event(event, args);
        self.lua.borrow_mut().state_mut().top = saved_top;
        result
    }

    fn fire_rooted_event(&self, event: &str, args: &[Val]) -> Result<()> {
        #[cfg(feature = "client-wrath")]
        if let Some(events) =
            super::globals::real::wrath_globals::roster_events::replacements(event)
        {
            return events
                .iter()
                .try_for_each(|event| self.fire_rooted_event(event, &[]));
        }
        self.apply_rooted_event_producers(event, args)?;
        self.dispatch_rooted_event_listeners(event, args)?;
        super::event_callback_lists::dispatch(self.lua.borrow_mut().state_mut(), event, args);
        self.finish_rooted_event(event);
        Ok(())
    }

    fn apply_rooted_event_producers(&self, event: &str, args: &[Val]) -> Result<()> {
        self.apply_collection_host_event(event, args);
        #[cfg(feature = "client-wrath")]
        if event == "QUEST_LOG_UPDATE" {
            self.state
                .borrow_mut()
                .quest_log_entries
                .prune_manual_watches();
        }
        crate::c_api::restricted_actions::apply_host_event(
            self.lua.borrow_mut().state_mut(),
            event,
        )?;
        crate::c_api::c_trade_skill_filter::schedule_after_bag_update(
            self.lua.borrow_mut().state_mut(),
            event,
        )?;
        #[cfg(feature = "retail-12-0-5")]
        crate::c_api::aura_entry::apply_entry_event(self.lua.borrow_mut().state_mut(), event)?;
        Ok(())
    }

    fn apply_collection_host_event(&self, event: &str, args: &[Val]) {
        use crate::client_profile::{ACTIVE, ClientProfile};
        match event {
            "PLAYER_LOGIN" if matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr) => {
                let mut sim = self.state.borrow_mut();
                sim.world.mount_filters.initialize_login();
                sim.housing.catalog.initialize_login();
            }
            // Retail TransmogDocumentation.lua:141–147 declares the numeric source ID.
            "TRANSMOG_COLLECTION_SOURCE_ADDED" if ACTIVE.shares_retail_12_api() => {
                if let Some(Val::Num(source)) = args.first() {
                    if *source == f64::from(*source as i32) {
                        self.state
                            .borrow_mut()
                            .record_collected_set_source(*source as i32);
                    }
                }
            }
            _ => {}
        }
    }

    fn dispatch_rooted_event_listeners(&self, event: &str, args: &[Val]) -> Result<()> {
        let collect_started = Instant::now();
        let listeners = {
            let mut lua = self.lua.borrow_mut();
            get_event_listeners(lua.state_mut(), event)
        };
        trace_event_phase(event, "collect-listeners", collect_started);
        let dispatch_started = Instant::now();
        for widget_id in listeners {
            self.dispatch_event_to_frame(widget_id, event, args)?;
            // Wrath DebugTools can consume the previous listener's hidden text
            // synchronously. Present it after dispatch releases its Lua borrow.
            if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
                super::editbox_update::flush(self)?;
            }
        }
        trace_event_phase(event, "dispatch-listeners", dispatch_started);
        Ok(())
    }

    fn finish_rooted_event(&self, event: &str) {
        if event == "PLAYER_ENTERING_WORLD" {
            self.state.borrow_mut().startup_script_watchdog_phase = false;
            self.apply_post_event_workarounds();
        }
    }

    fn handler_owner_addon(&self, widget_id: u64) -> Option<u16> {
        self.state
            .borrow()
            .widgets
            .get(widget_id)
            .and_then(|frame| frame.owner_addon)
    }

    fn build_event_call_args(
        &self,
        lua: &mut rilua::Lua,
        widget_id: u64,
        event: &str,
        args: &[Val],
    ) -> Result<Vec<Val>> {
        let frame = {
            let state = lua.state_mut();
            frame_ref(state, widget_id)?
        };
        let event_name = {
            let state = lua.state_mut();
            create_string(state, event)
        };
        let mut call_args = Vec::with_capacity(args.len() + 2);
        call_args.push(frame);
        call_args.push(event_name);
        call_args.extend_from_slice(args);
        Ok(call_args)
    }

    fn build_script_call_args(
        &self,
        lua: &mut rilua::Lua,
        widget_id: u64,
        extra_args: Vec<Val>,
    ) -> Result<Vec<Val>> {
        let frame = {
            let state = lua.state_mut();
            frame_ref(state, widget_id)?
        };
        let mut call_args = Vec::with_capacity(extra_args.len() + 1);
        call_args.push(frame);
        call_args.extend(extra_args);
        Ok(call_args)
    }

    fn call_widget_handler(
        &self,
        lua: &mut rilua::Lua,
        widget_id: u64,
        addon_idx: Option<u16>,
        handler_name: &str,
        handler: &ScriptDispatchHandler,
        call_args: &[Val],
    ) -> Val {
        let previous = self.enter_click_context(lua, handler_name, call_args);
        let call = || {
            call_widget_handler_state(
                lua.state_mut(),
                &self.state,
                widget_id,
                addon_idx,
                handler_name,
                handler,
                call_args,
            )
        };
        let returned = if is_input_script(handler_name) {
            self.with_input_scope(call)
        } else {
            call()
        };
        if let Some(previous) = previous {
            self.state.borrow_mut().mouse_buttons.script_button = previous;
        }
        returned
    }

    /// Run what a key or a mouse button of the host starts.
    pub(super) fn with_input_scope<T>(&self, run: impl FnOnce() -> T) -> T {
        let scope = |value| {
            let buttons = &mut self.state.borrow_mut().mouse_buttons;
            std::mem::replace(&mut buttons.input_scope, value)
        };
        let previous = scope(true);
        let result = run();
        scope(previous);
        result
    }

    fn enter_click_context(
        &self,
        lua: &mut rilua::Lua,
        handler_name: &str,
        call_args: &[Val],
    ) -> Option<Option<u8>> {
        let button = super::globals::real::modifier_keys::click_script_button(
            lua.state_mut(),
            handler_name,
            call_args,
        );
        button.map(|button| {
            self.state
                .borrow_mut()
                .mouse_buttons
                .script_button
                .replace(button)
        })
    }

    fn event_trace_label(&self, widget_id: u64, event: &str) -> Option<EventTraceLabel> {
        if !event_dispatch_trace_enabled(event) {
            return None;
        }

        let state = self.state.borrow();
        let frame_name = state
            .widgets
            .get(widget_id)
            .map(|frame| {
                let name = frame
                    .name
                    .clone()
                    .or_else(|| frame.parent_key.clone())
                    .unwrap_or_else(|| format!("#{widget_id}"));
                let object_type = frame
                    .object_type_name
                    .clone()
                    .unwrap_or_else(|| format!("{:?}", frame.widget_type));
                let owner = frame
                    .owner_addon
                    .and_then(|index| state.addons.get(index as usize))
                    .map(|addon| addon.folder_name.clone())
                    .unwrap_or_else(|| "?".to_string());
                format!("{name} [{object_type}] owner={owner}")
            })
            .unwrap_or_else(|| format!("#{widget_id}"));
        Some((frame_name, state.start_time))
    }

    fn log_event_dispatch(&self, trace_label: &Option<EventTraceLabel>, event: &str, phase: &str) {
        let Some((frame_name, start_time)) = trace_label else {
            return;
        };
        eprintln!(
            "{} [EventTrace] {event} -> {frame_name} {phase}",
            crate::logging::elapsed_prefix(*start_time)
        );
    }

    fn dispatch_event_to_frame(&self, widget_id: u64, event: &str, args: &[Val]) -> Result<()> {
        let Some(addon_idx) = self.admit_frame_event(widget_id, event) else {
            return Ok(());
        };
        let trace_label = self.event_trace_label(widget_id, event);
        let mut lua = self.lua.borrow_mut();
        if !event_matches_unit_filter(lua.state(), widget_id, event, args)? {
            return Ok(());
        }
        // Intrinsic precall/postcall bindings receive events alongside the normal script.
        let handlers = get_scripts_for_dispatch(lua.state_mut(), widget_id, "OnEvent");
        if handlers.is_empty() {
            report_failed_handler_if_marked(lua.state_mut(), widget_id, "OnEvent");
            return Ok(());
        }
        self.log_event_dispatch(&trace_label, event, "begin");
        let call_args = self.build_event_call_args(&mut lua, widget_id, event, args)?;
        let saved_top = root_dispatch_values(lua.state_mut(), &handlers, &call_args);
        for handler in &handlers {
            self.call_widget_handler(
                &mut lua, widget_id, addon_idx, "OnEvent", handler, &call_args,
            );
        }
        lua.state_mut().top = saved_top;
        self.log_event_dispatch(&trace_label, event, "end");
        Ok(())
    }

    fn admit_frame_event(&self, widget_id: u64, event: &str) -> Option<Option<u16>> {
        let state = self.state.borrow();
        if should_skip_startup_actionbar_dispatch(&state, widget_id, event) {
            return None;
        }
        let addon_idx = self.handler_owner_addon(widget_id);
        (!should_skip_mists_addon_player_login(&state, addon_idx, event)).then_some(addon_idx)
    }

    /// Fire a script handler for a specific widget with per-addon taint restoration.
    pub fn fire_script_handler(
        &self,
        widget_id: u64,
        handler_name: &str,
        extra_args: Vec<Val>,
    ) -> Result<()> {
        self.dispatch_script_handler(widget_id, handler_name, extra_args)
            .map(|_| ())
    }

    pub fn dispatch_script_handler(
        &self,
        widget_id: u64,
        handler_name: &str,
        extra_args: Vec<Val>,
    ) -> Result<bool> {
        let returned = self.run_script_bindings(widget_id, handler_name, extra_args)?;
        Ok(returned.is_some())
    }

    /// `fire_script_handler`; `true` when the normal script returned boolean
    /// `true`.
    pub(crate) fn fire_script_handler_returns_true(
        &self,
        widget_id: u64,
        handler_name: &str,
        extra_args: Vec<Val>,
    ) -> Result<bool> {
        let returned = self.run_script_bindings(widget_id, handler_name, extra_args)?;
        Ok(matches!(returned, Some(Val::Bool(true))))
    }

    /// Run every binding of the script. `None` without one, else the first
    /// result of the normal script.
    fn run_script_bindings(
        &self,
        widget_id: u64,
        handler_name: &str,
        extra_args: Vec<Val>,
    ) -> Result<Option<Val>> {
        let mut lua = self.lua.borrow_mut();
        let handlers = get_scripts_for_dispatch(lua.state_mut(), widget_id, handler_name);
        if handlers.is_empty() {
            return Ok(None);
        }

        let call_args = self.build_script_call_args(&mut lua, widget_id, extra_args)?;
        let saved_top = root_dispatch_values(lua.state_mut(), &handlers, &call_args);
        let returned =
            self.call_script_bindings(&mut lua, widget_id, handler_name, &handlers, &call_args);
        lua.state_mut().top = saved_top;
        Ok(Some(returned))
    }

    /// Call each handler; the first result of the normal script.
    fn call_script_bindings(
        &self,
        lua: &mut rilua::Lua,
        widget_id: u64,
        handler_name: &str,
        handlers: &[ScriptDispatchHandler],
        call_args: &[Val],
    ) -> Val {
        let addon_idx = self.handler_owner_addon(widget_id);
        let mut returned = Val::Nil;
        for handler in handlers {
            let result = self.call_widget_handler(
                lua,
                widget_id,
                addon_idx,
                handler_name,
                handler,
                call_args,
            );
            if handler.binding == ScriptBinding::Normal {
                returned = result;
            }
        }
        returned
    }

    /// Check if a script handler is registered for a widget.
    pub fn has_script_handler(&self, widget_id: u64, handler_name: &str) -> bool {
        let mut lua = self.lua.borrow_mut();
        get_script(lua.state_mut(), widget_id, handler_name).is_some()
    }

    /// Resolve a clicked frame to the nearest EditBox in its parent chain.
    pub fn resolve_editbox_focus_target(&self, clicked_frame: Option<u64>) -> Option<u64> {
        use crate::widget::WidgetType;

        let state = self.state.borrow();
        let mut current = clicked_frame;

        while let Some(frame_id) = current {
            let Some(frame) = state.widgets.get(frame_id) else {
                break;
            };
            if frame.widget_type == WidgetType::EditBox {
                return Some(frame_id);
            }
            current = frame.parent_id;
        }

        None
    }

    /// Simulate a left-click on a frame by ID.
    pub fn send_click(&self, frame_id: u64) -> Result<()> {
        let editbox_target = self.resolve_editbox_focus_target(Some(frame_id));
        let old_focus = self.state.borrow().focused_frame_id;

        if let Some(editbox_id) = editbox_target {
            if old_focus != Some(editbox_id) {
                {
                    let mut state = self.state.borrow_mut();
                    state.focused_frame_id = Some(editbox_id);
                    if let Some(frame) = state.widgets.get_mut_visual(editbox_id) {
                        frame.mark_editbox_cursor_changed();
                    }
                }
                if let Some(old_id) = old_focus {
                    self.fire_script_handler(old_id, "OnEditFocusLost", vec![])?;
                }
                self.fire_script_handler(editbox_id, "OnEditFocusGained", vec![])?;
            }
        } else if let Some(old_id) = old_focus {
            self.state.borrow_mut().focused_frame_id = None;
            self.fire_script_handler(old_id, "OnEditFocusLost", vec![])?;
        }

        let button_val = self.lua_string_static("LeftButton");
        self.state.borrow_mut().raise_frame(frame_id);
        self.fire_mouse_down(frame_id, button_val)?;
        self.fire_click_scripts(frame_id, button_val, false)?;
        self.fire_script_handler(frame_id, "OnMouseUp", vec![button_val, Val::Bool(true)])?;
        Ok(())
    }

    /// The scripts of one mouse click. They share one input scope (clean room 633).
    pub fn fire_click_scripts(&self, frame_id: u64, button: Val, down: bool) -> Result<()> {
        self.with_input_scope(|| {
            for script in ["PreClick", "OnClick", "PostClick"] {
                self.fire_script_handler(frame_id, script, vec![button, Val::Bool(down)])?;
            }
            Ok(())
        })
    }

    /// Dispatch a slash command (e.g., "/wa options").
    /// Returns Ok(true) if a handler was found and called, Ok(false) if no handler matched.
    pub fn dispatch_slash_command(&self, input: &str) -> Result<bool> {
        let input = input.trim();
        if !input.starts_with('/') {
            return Ok(false);
        }

        let (cmd, msg) = match input.find(' ') {
            Some(pos) => (&input[..pos], input[pos + 1..].trim()),
            None => (input, ""),
        };
        let cmd_lower = cmd.to_lowercase();

        let mut lua = self.lua.borrow_mut();
        let slash_cmd_list = LuaApiMut::get_global_val(&mut *lua, "SlashCmdList");
        let Val::Table(slash_table_ref) = slash_cmd_list else {
            return Ok(false);
        };
        let state = lua.state_mut();
        let globals = state.global;

        for (name, handler) in matching_slash_handlers(state, globals, slash_table_ref, &cmd_lower)
        {
            if !matches!(handler, Val::Function(_)) {
                continue;
            }
            let msg_val = create_string(state, msg);
            let _ = self.with_input_scope(|| call_rilua_function(&mut lua, handler, &[msg_val]))?;
            let _ = name;
            return Ok(true);
        }

        Ok(false)
    }
}

/// The scripts that a key or a mouse button of the host starts. VERIFIED for
/// `OnMouseDown`, `OnMouseUp`, `OnKeyDown` and `OnEnterPressed` (clean room 633); the scripts of
/// a click share the scope of `fire_click_scripts`. UNKNOWN for the others: add-on code in them can reload the UI.
fn is_input_script(handler_name: &str) -> bool {
    matches!(
        handler_name,
        "OnDoubleClick"
            | "OnMouseDown"
            | "OnMouseUp"
            | "OnMouseWheel"
            | "OnHyperlinkClick"
            | "OnKeyDown"
            | "OnKeyUp"
            | "OnChar"
            | "OnEnterPressed"
            | "OnEscapePressed"
            | "OnSpacePressed"
            | "OnTabPressed"
    )
}

/// Same binding/filter, budget, error and timing policy as fire_script_handler.
/// Active loader callers must not acquire the Lua RefCell again.
pub(crate) fn fire_script_handler_state(
    state: &mut rilua::vm::state::LuaState,
    widget_id: u64,
    handler_name: &str,
    extra_args: Vec<Val>,
) -> Result<()> {
    let sim = state
        .app_data::<super::env::WowLuaAppData>()
        .map(|data| Rc::clone(&data.sim_state))
        .ok_or_else(|| crate::Error::Other("missing WowLuaAppData".to_string()))?;
    let addon_idx = sim
        .borrow()
        .widgets
        .get(widget_id)
        .and_then(|frame| frame.owner_addon);
    let handlers = get_scripts_for_dispatch(state, widget_id, handler_name);
    if handlers.is_empty() {
        return Ok(());
    }
    let frame = frame_ref(state, widget_id)?;
    let mut call_args = Vec::with_capacity(extra_args.len() + 1);
    call_args.push(frame);
    call_args.extend(extra_args);
    // The shared host policy clears its owner at return, as before. This active
    // entry point additionally restores the caller's owner after nested loading.
    let previous_addon = sim.borrow().executing_addon_index;
    let result = for_each_dispatch_script(state, &handlers, &call_args, |state, handler| {
        call_widget_handler_state(
            state,
            &sim,
            widget_id,
            addon_idx,
            handler_name,
            handler,
            &call_args,
        );
        Ok(())
    });
    sim.borrow_mut().executing_addon_index = previous_addon;
    Ok(result?)
}

fn call_widget_handler_state(
    state: &mut rilua::vm::state::LuaState,
    sim: &Rc<RefCell<SimState>>,
    widget_id: u64,
    addon_idx: Option<u16>,
    handler_name: &str,
    handler: &ScriptDispatchHandler,
    call_args: &[Val],
) -> Val {
    let start = Instant::now();
    sim.borrow_mut().executing_addon_index = addon_idx;
    let event = (handler_name == "OnEvent")
        .then(|| {
            call_args
                .get(1)
                .and_then(|value| val_to_string(state, *value))
        })
        .flatten();
    let run = ScriptRun::limited(widget_id, event.as_deref());
    let results = run_script_entry_with_report(state, run, handler, call_args, |state, error| {
        let raw = handler_message(state, error);
        let text = error_with_traceback(state, error);
        let source = widget_handler_source_label(state, handler.handler);
        let message = widget_handler_error_message(
            sim,
            widget_id,
            addon_idx,
            handler_name,
            source.as_deref(),
            &text,
        );
        report_handler_error(state, &message, &raw);
    });
    let returned = results
        .ok()
        .and_then(|results| results.first().copied())
        .unwrap_or(Val::Nil);
    sim.borrow_mut().executing_addon_index = None;
    let elapsed = start.elapsed();
    record_addon_time(sim, addon_idx, &start);
    let source = widget_handler_source_label(state, handler.handler);
    log_widget_handler_timing(
        sim,
        widget_id,
        addon_idx,
        handler_name,
        elapsed,
        source.as_deref(),
    );
    returned
}

#[cfg(test)]
mod tests {
    use super::WowLuaEnv;
    use rilua::LuaApiMut;

    #[test]
    fn unit_aura_token_survives_collection_during_payload_construction() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            auraDeliveries = 0
            local frame = CreateFrame('Frame')
            frame:RegisterEvent('UNIT_AURA')
            frame:SetScript('OnEvent', function(_, event, unit, info)
                assert(event == 'UNIT_AURA' and info.isFullUpdate == true)
                -- A full expected-token literal would itself root the interned string.
                assert(unit:sub(1, 11) == 'audit-unit-' and tonumber(unit:sub(12)) == 987654)
                auraDeliveries = auraDeliveries + 1
            end)
        "#,
        )
        .unwrap();
        env.gc_collect();
        {
            let mut lua = env.rilua_mut();
            let gc = &mut lua.state_mut().gc.gc_state;
            gc.gc_threshold = 0;
            gc.gc_stepmul = 1_000_000;
        }
        env.fire_unit_aura_full_update(&format!("audit-unit-{}", 987654))
            .unwrap();
        env.exec("assert(auraDeliveries == 1)").unwrap();
    }

    /// The argument only: the frame still holds its handler. The replaced handler is in the next test.
    #[test]
    fn script_argument_survives_a_collection_in_the_precall_handler() {
        use crate::lua_api::script_helpers::{ScriptBinding, set_script_binding};
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            scriptProbe = CreateFrame('Frame', 'ScriptGcProbe')
            function scriptProbePrecall() collectgarbage('collect') end
            -- A full expected key would itself root the interned string.
            scriptProbe:SetScript('OnKeyDown', function(_, key)
                seenPrefix, seenNumber = key:sub(1, 10), tonumber(key:sub(11))
            end)
        "#,
        )
        .unwrap();
        let id = env
            .state()
            .borrow()
            .widgets
            .get_id_by_name("ScriptGcProbe")
            .unwrap();
        let precall: rilua::Val = env.eval("return scriptProbePrecall").unwrap();
        set_script_binding(
            env.rilua_mut().state_mut(),
            id,
            "OnKeyDown",
            ScriptBinding::Precall,
            precall,
        );
        let key = env.lua_string(&format!("audit-key-{}", 987654));
        env.fire_script_handler(id, "OnKeyDown", vec![key]).unwrap();
        env.exec("assert(seenPrefix == 'audit-key-' and seenNumber == 987654)")
            .unwrap();
    }

    /// The first event ends with the text scripts of the host boundary, outside its own roots.
    /// The Wrath payload has the spell name in place of the cast GUID.
    #[cfg(not(feature = "client-wrath"))]
    #[test]
    fn cast_arguments_survive_a_collection_between_the_completion_events() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            guids = {}
            local box = CreateFrame('EditBox', nil, UIParent)
            box:SetScript('OnTextChanged', function()
                collectgarbage('collect')
                reused = {}
                for i = 1, 200 do reused[i] = 'reused ' .. i end
            end)
            local listener = CreateFrame('Frame')
            listener:RegisterEvent('UNIT_SPELLCAST_STOP')
            listener:RegisterEvent('UNIT_SPELLCAST_SUCCEEDED')
            listener:SetScript('OnEvent', function(_, _, _, guid)
                guids[#guids + 1] = tostring(guid:sub(1, 9) == 'Cast-Sim-') .. tonumber(guid:sub(10))
                box:SetText('text ' .. #guids)
            end)
        "#,
        )
        .unwrap();
        crate::lua_api::cast_completion::fire_cast_complete_events(&env, 98765432, 19750);
        let guids: String = env.eval("return table.concat(guids, ' ')").unwrap();
        assert_eq!(guids, "true98765432 true98765432");
    }

    /// Native copies the handlers of a dispatch at its start, so a function that the precall
    /// installs first runs in the next dispatch (VERIFIED, Retail). That the replaced function
    /// still runs in this dispatch is our policy: native has freed it, and its call fails (INFERRED).
    #[test]
    fn a_function_installed_in_the_precall_handler_runs_from_the_next_dispatch() {
        use crate::lua_api::script_helpers::{ScriptBinding, set_script_binding};
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            oldRuns, newRuns = 0, 0
            replacedProbe = CreateFrame('Frame', 'ReplacedScriptGcProbe')
            -- No variable holds this function: SetScript has the only reference.
            replacedProbe:SetScript('OnKeyDown', function(_, key)
                oldRuns, seenPrefix, seenNumber = oldRuns + 1, key:sub(1, 10), tonumber(key:sub(11))
            end)
            function replacedProbePrecall()
                if installed then return end
                installed = true
                replacedProbe:SetScript('OnKeyDown', function(_, key)
                    newRuns, seenPrefix, seenNumber = newRuns + 1, key:sub(1, 10), tonumber(key:sub(11))
                end)
                collectgarbage('collect')
            end
        "#,
        )
        .unwrap();
        let id = env
            .state()
            .borrow()
            .widgets
            .get_id_by_name("ReplacedScriptGcProbe")
            .unwrap();
        let precall: rilua::Val = env.eval("return replacedProbePrecall").unwrap();
        set_script_binding(
            env.rilua_mut().state_mut(),
            id,
            "OnKeyDown",
            ScriptBinding::Precall,
            precall,
        );
        env.state().borrow_mut().lua_errors.clear();
        let key = env.lua_string(&format!("audit-key-{}", 987654));
        env.fire_script_handler(id, "OnKeyDown", vec![key]).unwrap();
        assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
        env.exec(
            "assert(newRuns == 0, 'the new function waits for the next dispatch')
            assert(oldRuns == 1 and seenPrefix == 'audit-key-' and seenNumber == 987654)",
        )
        .unwrap();
        let next_key = env.lua_string(&format!("audit-key-{}", 123456));
        env.fire_script_handler(id, "OnKeyDown", vec![next_key])
            .unwrap();
        assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
        env.exec(
            "assert(oldRuns == 1 and newRuns == 1)
            assert(seenPrefix == 'audit-key-' and seenNumber == 123456)",
        )
        .unwrap();
    }

    /// The dispatches that Rust code starts inside a Lua call. The precall removes the last
    /// reference to the normal script, and only Rust has the string argument of `OnKeyDown`.
    #[test]
    fn a_collection_in_the_precall_handler_keeps_the_values_of_state_dispatches() {
        use crate::lua_api::script_helpers::{
            ScriptBinding, dispatch_on_update, dispatch_script_state, fire_named_event_state,
            set_script_binding,
        };
        for script in ["OnEvent", "OnKeyDown", "OnUpdate"] {
            let env = WowLuaEnv::new().unwrap();
            env.exec(&format!(
                r#"
                SCRIPT, runs = '{script}', 0
                stateProbe = CreateFrame('Frame', 'StateDispatchGcProbe')
                stateProbe:RegisterEvent('PLAYER_MONEY')
                stateProbe:SetScript(SCRIPT, function(_, value)
                    runs, seen = runs + 1, value
                end)
                function stateProbePrecall()
                    stateProbe:SetScript(SCRIPT, nil)
                    collectgarbage('collect')
                    -- New objects take the memory that the collection released.
                    reused = {{}}
                    for i = 1, 200 do reused[i] = function() return i end end
                end
                "#
            ))
            .unwrap();
            let id = env
                .state()
                .borrow()
                .widgets
                .get_id_by_name("StateDispatchGcProbe")
                .unwrap();
            let precall: rilua::Val = env.eval("return stateProbePrecall").unwrap();
            let key = env.lua_string(&format!("audit-key-{}", 987654));
            env.state().borrow_mut().lua_errors.clear();
            {
                let mut lua = env.rilua_mut();
                let state = lua.state_mut();
                set_script_binding(state, id, script, ScriptBinding::Precall, precall);
                match script {
                    "OnEvent" => fire_named_event_state(state, "PLAYER_MONEY", &[]),
                    "OnKeyDown" => dispatch_script_state(state, id, script, &[key]).unwrap(),
                    _ => dispatch_on_update(state, &[id], 0.25).unwrap(),
                }
            }
            assert_eq!(
                env.state().borrow().lua_errors,
                Vec::<String>::new(),
                "{script}"
            );
            let expected = match script {
                "OnEvent" => "PLAYER_MONEY".to_string(),
                "OnKeyDown" => format!("audit-key-{}", 987654),
                _ => "0.25".to_string(),
            };
            let seen: String = env.eval("return runs .. ' ' .. tostring(seen)").unwrap();
            assert_eq!(seen, format!("1 {expected}"), "{script}");
        }
    }

    #[test]
    fn dispatch_slash_command_uses_registered_handler() {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.exec(
            r#"
            SlashCmdList = {}
            local calls = {}
            function SlashCmdList.TEST(msg)
                calls[#calls + 1] = msg
            end
            SLASH_TEST1 = "/test"
            __dispatch_calls = calls
            "#,
        )
        .expect("Failed to register slash command");

        assert!(
            env.dispatch_slash_command("/test payload")
                .expect("slash dispatch should succeed")
        );
        assert_eq!(
            env.eval::<String>("return __dispatch_calls[1]")
                .expect("dispatch should record payload"),
            "payload"
        );
    }
}
