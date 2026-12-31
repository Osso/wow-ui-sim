use super::env::WowLuaAppData;
use super::env::WowLuaEnv;
use super::env_init::{publish_enums_for_screen, update_threshold_counters};
use super::state::{AddonInfo, AppFrameMetrics, LoadDiagnostics, PendingTimer, SimState};
use super::timer_processing::{reschedule_timer, timer_should_wait};
use crate::Result;
use crate::font::WowFontSystem;
use crate::lua_api::frame::methods::text_attribute_event::refresh_text_after_display_change;
use crate::lua_api::methods::{borrow_state, registry_get};
use crate::lua_bridge::table_set_rust_fn_static;
use crate::screen::ScreenKind;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use std::cell::RefCell;
use std::collections::VecDeque;
use std::rc::Rc;
use std::time::{Duration, Instant};

const RECENT_FRAME_WINDOW_SIZE: usize = 60;

struct TimerReplySnapshot {
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    raid_info_replies: usize,
    #[cfg(not(feature = "client-wrath"))]
    owned_house_replies: VecDeque<Vec<crate::c_api::c_housing::current_house::HouseInfo>>,
    #[cfg(not(feature = "client-wrath"))]
    house_finder_replies: VecDeque<crate::c_api::c_housing::house_finder::HouseFinderReply>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pending_completions: usize,
}
// Blizzard SharedXML PixelUtil uses this reference height for pixel/UI conversion.
pub const UI_REFERENCE_HEIGHT: f32 = 768.0;
const PIXEL_CONVERSION_LUA: &str = r#"
local physicalScreenSize = GetPhysicalScreenSize
function ConvertPixelsToUI(pixels, scale)
    local _, physicalHeight = physicalScreenSize()
    return pixels * {UI_REFERENCE_HEIGHT} / (physicalHeight * scale)
end
"#;

#[cfg(feature = "timed-signal-maps")]
fn next_timer_or_signal_delay(timer_delay: Option<Duration>, state: &SimState) -> Option<Duration> {
    match (
        timer_delay,
        crate::c_api::timed_signal_map::next_signal_delay(state),
    ) {
        (Some(timer), Some(signal)) => Some(timer.min(signal)),
        (Some(delay), None) | (None, Some(delay)) => Some(delay),
        (None, None) => None,
    }
}

#[cfg(not(feature = "timed-signal-maps"))]
fn next_timer_or_signal_delay(
    timer_delay: Option<Duration>,
    _state: &SimState,
) -> Option<Duration> {
    timer_delay
}

fn publish_r88y_after_screen_registration(env: &WowLuaEnv, screen_kind: ScreenKind) {
    let mut lua = env.lua.borrow_mut();
    crate::c_api::publish_verified_secure_namespace_members(lua.state_mut(), screen_kind)
        .expect("R88y publication should follow screen-specific registration");
}

impl WowLuaEnv {
    /// Call a named global Lua function.
    pub fn call_global(&self, name: &str, args: &[Val]) -> Result<Vec<Val>> {
        let mut lua = self.lua.borrow_mut();
        let func = LuaApiMut::get_global_val(&mut *lua, name);
        let Val::Function(func_ref) = func else {
            return Ok(Vec::new());
        };
        let func_handle = rilua::Function::from_gc_ref(func_ref);
        lua.call_function(&func_handle, args).map_err(Into::into)
    }

    /// Get access to the simulator state.
    pub fn state(&self) -> &Rc<RefCell<SimState>> {
        &self.state
    }

    /// The TOC files parsed in this UI session.
    pub fn toc_cache(&self) -> Rc<crate::toc::TocCache> {
        self.state.borrow().toc_cache()
    }

    /// Drain finalized failures and nil-symbol diagnostics from runtime addon loads.
    pub fn drain_runtime_addon_diagnostics(&self) -> LoadDiagnostics {
        std::mem::take(&mut self.state.borrow_mut().runtime_addon_diagnostics)
    }

    /// Set the font system for text measurement from Lua API methods.
    pub fn set_font_system(&self, font_system: Rc<RefCell<WowFontSystem>>) {
        let mut rilua = self.rilua_mut();
        let app_data = rilua
            .state_mut()
            .app_data_mut::<WowLuaAppData>()
            .expect("WowLuaEnv rilua app_data should always exist");
        app_data.font_system = Some(font_system);
        drop(rilua);
        self.state()
            .borrow_mut()
            .widgets
            .invalidate_editbox_presentations();
    }

    pub(crate) fn install_initial_screen_size_globals(&self) {
        install_screen_size_globals(self);
    }

    /// Set the host default frame scale and minimum/maximum render scales.
    pub fn set_display_scale_inputs(&self, default: f64, min: f64, max: f64) -> Result<()> {
        if ![default, min, max]
            .into_iter()
            .all(|value| value.is_finite() && value > 0.0)
            || min > max
        {
            return Err(crate::Error::Other(
                "display scale inputs must be finite, positive, and have ordered render bounds"
                    .into(),
            ));
        }
        self.state.borrow_mut().display_scale_inputs = (default, min, max);
        Ok(())
    }

    /// Supply backend DPI and the live current/reference sizes used by the DPI query.
    #[cfg(not(feature = "client-wrath"))]
    pub fn set_screen_dpi_inputs(&self, backend: f32, current: u32, reference: u32) -> Result<()> {
        if !backend.is_finite() || backend <= 0.0 {
            return Err(crate::Error::Other(
                "backend DPI scale must be finite and positive".into(),
            ));
        }
        let mut state = self.state.borrow_mut();
        state.screen_dpi_scale = backend;
        state.screen_dpi_sizes = (current, reference);
        Ok(())
    }

    /// Set an explicit one-to-one layout canvas and physical output size.
    pub fn set_screen_size(&self, width: f32, height: f32) {
        self.apply_screen_dimensions((width, height), (width, height));
    }

    /// Supply host graphics adapters for the video model.
    #[cfg(not(feature = "client-wrath"))]
    pub fn set_gx_adapter_info(&self, adapters: &[(&str, bool, bool)]) {
        let mut state = self.state.borrow_mut();
        state.gx_adapter_info = adapters
            .iter()
            .map(|(name, is_low_power, is_external)| {
                crate::c_api::video_window::GxAdapterInfoDetails {
                    name: (*name).to_owned(),
                    is_low_power: *is_low_power,
                    is_external: *is_external,
                }
            })
            .collect();
    }

    /// Set physical display pixels using WoW's 768-unit base UI canvas.
    /// UIParent scale is applied separately by the existing frame/CVar model.
    pub fn set_display_size(&self, width: f32, height: f32) -> Result<()> {
        let valid = [width, height]
            .into_iter()
            .all(|dimension| dimension.is_finite() && dimension > 0.0);
        if !valid {
            return Err(crate::Error::Other(
                "display dimensions must be finite and positive".into(),
            ));
        }
        let canvas_width = width / height * UI_REFERENCE_HEIGHT;
        if !canvas_width.is_finite() {
            return Err(crate::Error::Other(
                "display aspect ratio exceeds UI canvas range".into(),
            ));
        }
        self.apply_screen_dimensions((canvas_width, UI_REFERENCE_HEIGHT), (width, height));
        Ok(())
    }

    fn apply_screen_dimensions(&self, canvas: (f32, f32), physical: (f32, f32)) {
        let (width, height) = canvas;
        update_screen_dimensions(&mut self.state.borrow_mut(), (width, height), physical);
        refresh_text_after_display_change(self.lua.borrow_mut().state_mut());
        install_screen_size_globals(self);
        self.notify_screen_size_changed();
    }

    fn notify_screen_size_changed(&self) {
        // Retail fires these as an ordered pair on every display/scale
        // recalculation (resize, scale slider, resolution change) — never one
        // alone. Ground truth: docs/wiki/investigations/display-size-ui-scale-events.md
        let _ = self.fire_event("DISPLAY_SIZE_CHANGED");
        let _ = self.fire_event("UI_SCALE_CHANGED");
        // The Edit Mode layout can run before the GUI knows its real window
        // size, so position-dependent systems (MicroMenu picks its anchor
        // corner from the container's screen quadrant) used the default
        // dimensions. Run Blizzard's anchor-changed broadcast again.
        crate::lua_api::workarounds_editmode::invoke_anchor_changed_hooks(self);
    }

    pub fn set_screen_mode(&self, screen_kind: ScreenKind) {
        self.state.borrow_mut().set_screen_kind(screen_kind);
        publish_enums_for_screen(self.lua.borrow_mut().state_mut(), screen_kind);
        self.republish_db2_global_strings(screen_kind);
        self.update_screen_mode_workarounds(screen_kind);
        self.update_screen_mode_registrations(screen_kind);
    }

    /// Test-only Rust fixture seed for the Forever/PTR experience-preset
    /// choice; this is not a Lua API or a modeled native writer.
    #[doc(hidden)]
    #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
    pub fn seed_edit_mode_default_layout_fixture(&self, preferred: u8) {
        self.state()
            .borrow_mut()
            .edit_mode_cache
            .seed_default_layout_fixture(preferred);
    }

    fn republish_db2_global_strings(&self, screen_kind: ScreenKind) {
        let mut lua = self.lua.borrow_mut();
        crate::lua_api::globals::strings::republish_db2_global_strings_for_screen(
            &mut lua,
            screen_kind,
        )
        .expect("DB2 GlobalStrings republication should follow screen mode");
    }

    fn update_screen_mode_workarounds(&self, screen_kind: ScreenKind) {
        crate::lua_api::workarounds::update_adventureguide_for_screen(
            &mut self.lua.borrow_mut(),
            screen_kind,
        )
        .expect("AdventureGuide availability workaround should follow screen mode");
        crate::lua_api::workarounds::update_player_location_for_screen(
            &mut self.lua.borrow_mut(),
            screen_kind,
        )
        .expect("PlayerLocation workaround should follow screen mode");
        crate::c_api::c_character_services::update_queued_upgrade_registration(
            self.lua.borrow_mut().state_mut(),
            screen_kind,
        )
        .expect("queued-upgrade registration should follow screen mode");
        crate::c_api::c_wow_token_glue::update_screen_registration(
            self.lua.borrow_mut().state_mut(),
            screen_kind,
        )
        .expect("C_WowTokenGlue registration should follow screen mode");
    }

    fn update_screen_mode_registrations(&self, screen_kind: ScreenKind) {
        {
            let mut lua = self.lua.borrow_mut();
            crate::c_api::update_screen_registration(lua.state_mut())
                .expect("screen-specific C_* registration should succeed");
        }
        install_screen_mode_globals(self, screen_kind);
        self.update_screen_specific_registrations(screen_kind);
        publish_r88y_after_screen_registration(self, screen_kind);
    }

    fn update_screen_specific_registrations(&self, screen_kind: ScreenKind) {
        crate::c_api::c_character_creation::update_screen_registration(self, screen_kind);
        #[cfg(feature = "client-wowforever")]
        crate::lua_api::globals::real::name_reservation::update_screen_registration(
            self,
            screen_kind.is_glue(),
        );
        crate::c_api::c_login::update_screen_registration(self, screen_kind);
        crate::c_api::c_district_utils::update_screen_registration(self, screen_kind.is_glue());
        crate::c_api::c_player_info_guid::update_screen_registration(self, screen_kind.is_glue());
        crate::lua_api::globals::real::bank_reagents::update_screen_registration(
            self,
            screen_kind.is_glue(),
        );
        #[cfg(any(
            feature = "client-retail",
            feature = "client-ptr",
            feature = "client-wowforever"
        ))]
        crate::lua_api::globals::real::quest_faction_group::update_screen_registration(
            self,
            screen_kind.is_glue(),
        );
    }

    /// Toggle whether the simulated player is logged into the world.
    pub fn set_logged_in(&self, is_logged_in: bool) {
        self.state.borrow_mut().is_logged_in = is_logged_in;
    }

    /// Supply a form roster independently of the active class's default catalog.
    pub fn replace_shapeshift_forms(&self, forms: Vec<super::state::ShapeshiftForm>) {
        let mut state = self.state.borrow_mut();
        state.shapeshift_forms = forms;
        state.shapeshift_cooldowns.clear();
    }

    /// Register an addon in the addon list.
    pub fn register_addon(&self, info: AddonInfo) {
        self.state.borrow_mut().addons.push(info);
    }

    /// Scan an addons directory and register all found addons (metadata only, no loading).
    pub fn scan_and_register_addons(&self, addons_path: &std::path::Path) {
        let mut addons = super::addon_scan::scan_addon_entries(&self.toc_cache(), addons_path);
        addons.sort_by(|a, b| {
            a.folder_name
                .to_lowercase()
                .cmp(&b.folder_name.to_lowercase())
        });
        let mut state = self.state.borrow_mut();
        for addon in addons {
            if !state
                .addons
                .iter()
                .any(|a| a.folder_name == addon.folder_name)
            {
                state.addons.push(addon);
            }
        }
    }

    /// Schedule a timer callback.
    pub fn schedule_timer(
        &self,
        seconds: f64,
        callback: Val,
        interval: Option<Duration>,
        iterations: Option<i32>,
    ) -> Result<u64> {
        let id = self.state.borrow_mut().allocate_timer_id();
        {
            let mut lua = self.lua.borrow_mut();
            crate::lua_api::timer_layout::store_timer_callback(lua.state_mut(), id, callback);
        }
        let owner_addon = {
            let state = self.state.borrow();
            state.loading_addon_index.or(state.executing_addon_index)
        };
        let timer = PendingTimer {
            id,
            fire_at: self.state.borrow().clock_now() + Duration::from_secs_f64(seconds),
            interval,
            remaining: iterations,
            cancelled: false,
            owner_addon,
            callback_receives_timer: false,
            callback_arg: None,
        };
        self.state.borrow_mut().rilua_timers.push_back(timer);
        Ok(id)
    }

    /// The mounted input of the host, as `A_Admin.SetMounted`.
    pub fn supply_mounted(&self, mounted: bool) -> Result<()> {
        let mut lua = self.lua.borrow_mut();
        crate::c_api::mount_summon::supply_mounted(lua.state_mut(), mounted)?;
        Ok(())
    }

    /// Run ready timers and return how many callbacks fired.
    pub fn process_timers(&self) -> Result<usize> {
        let replies = self.take_timer_reply_snapshot();
        let bank_purchase = std::mem::take(&mut self.state.borrow_mut().bank_slot_purchase_pending);
        let lfd_reply =
            std::mem::take(&mut self.state.borrow_mut().lfd_lock_requests.reply_pending);
        let timer_fired = self.run_due_timer_callbacks()?;
        let fired = self.dispatch_timer_replies(timer_fired, replies)?;
        #[cfg(modern_retail_api)]
        self.deliver_service_replies()?;
        if bank_purchase {
            let mut lua = self.lua.borrow_mut();
            crate::lua_api::globals::real::classic_bank::complete_purchase(lua.state_mut())?;
        }
        if lfd_reply {
            self.publish_lfd_locks()?;
            return Ok(fired + 1);
        }
        Ok(fired)
    }

    #[cfg(modern_retail_api)]
    fn deliver_service_replies(&self) -> Result<()> {
        let mut lua = self.lua.borrow_mut();
        crate::c_api::c_housing::service_requests::deliver_replies(lua.state_mut())?;
        crate::c_api::c_voice_chat_login::deliver_logout(lua.state_mut())?;
        #[cfg(feature = "client-ptr")]
        crate::c_api::ptr_functions::deliver_replies(lua.state_mut())?;
        Ok(())
    }

    /// The two events of a lock reply, in their order (clean room answer 645).
    pub(crate) fn publish_lfd_locks(&self) -> Result<()> {
        self.fire_event("LFG_LOCK_INFO_RECEIVED")?;
        self.fire_event("LFG_UPDATE_RANDOM_INFO")
    }

    fn run_due_timer_callbacks(&self) -> Result<usize> {
        super::globals::real::screenshot::end_unhosted(&mut self.state.borrow_mut());
        if self.state.borrow().manual_clock.is_some() {
            Ok(super::manual_timers::drain(
                self.lua.borrow_mut().state_mut(),
            )?)
        } else {
            super::client_events::deliver_queued(self.lua.borrow_mut().state_mut())?;
            Ok(self.process_regular_timers())
        }
    }

    fn take_timer_reply_snapshot(&self) -> TimerReplySnapshot {
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        let raid_info_replies =
            std::mem::take(&mut self.state.borrow_mut().pending_raid_info_replies).len();
        #[cfg(not(feature = "client-wrath"))]
        let owned_house_replies =
            std::mem::take(&mut self.state.borrow_mut().pending_owned_house_replies);
        #[cfg(not(feature = "client-wrath"))]
        let house_finder_replies =
            std::mem::take(&mut self.state.borrow_mut().pending_house_finder_replies);
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        let pending_completions = self.state.borrow().pending_combat_audio_utterance_ids.len();
        TimerReplySnapshot {
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            raid_info_replies,
            #[cfg(not(feature = "client-wrath"))]
            owned_house_replies,
            #[cfg(not(feature = "client-wrath"))]
            house_finder_replies,
            #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
            pending_completions,
        }
    }

    fn dispatch_timer_replies(
        &self,
        timer_fired: usize,
        replies: TimerReplySnapshot,
    ) -> Result<usize> {
        #[cfg(feature = "client-wrath")]
        {
            let _ = replies;
            Ok(timer_fired)
        }
        #[cfg(not(feature = "client-wrath"))]
        self.dispatch_profile_timer_replies(timer_fired, replies)
    }

    #[cfg(not(feature = "client-wrath"))]
    fn dispatch_profile_timer_replies(
        &self,
        timer_fired: usize,
        replies: TimerReplySnapshot,
    ) -> Result<usize> {
        let housing_replies = self.fire_owned_house_replies(replies.owned_house_replies)?
            + self.fire_house_finder_replies(replies.house_finder_replies)?;
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        let completions = {
            self.fire_raid_info_replies(replies.raid_info_replies)?;
            self.dispatch_combat_audio_completions(replies.pending_completions)?
        };
        #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
        let completions = 0;
        Ok(timer_fired + housing_replies + completions)
    }

    fn process_regular_timers(&self) -> usize {
        let signal_fired = self.process_due_timed_signals();
        let now = self.state.borrow().clock_now();
        let timers = take_pending_timers(self);
        let (timer_fired, mut requeue) = process_timer_queue(self, timers, now);
        let mut state = self.state.borrow_mut();
        requeue.append(&mut state.rilua_timers);
        state.rilua_timers = requeue;
        signal_fired + timer_fired
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    fn dispatch_combat_audio_completions(&self, count: usize) -> Result<usize> {
        let mut fired = 0;
        for _ in 0..count {
            let Some(utterance_id) = self
                .state
                .borrow_mut()
                .pending_combat_audio_utterance_ids
                .pop_front()
            else {
                break;
            };
            let args = [Val::Num(f64::from(utterance_id))];
            if let Err(error) = self.fire_event_with_args("VOICE_CHAT_TTS_PLAYBACK_FINISHED", &args)
            {
                self.state
                    .borrow_mut()
                    .pending_combat_audio_utterance_ids
                    .push_front(utterance_id);
                return Err(error);
            }
            fired += 1;
        }
        Ok(fired)
    }

    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    fn fire_raid_info_replies(&self, count: usize) -> Result<()> {
        let mut first_error = None;
        for _ in 0..count {
            if let Err(error) = self.fire_event("UPDATE_INSTANCE_INFO")
                && first_error.is_none()
            {
                first_error = Some(error);
            }
        }
        match first_error {
            Some(error) => Err(error),
            None => Ok(()),
        }
    }

    #[cfg(not(feature = "client-wrath"))]
    fn fire_house_finder_replies(
        &self,
        mut replies: std::collections::VecDeque<
            crate::c_api::c_housing::house_finder::HouseFinderReply,
        >,
    ) -> Result<usize> {
        let count = replies.len();
        while let Some(reply) = replies.pop_front() {
            if let Err(error) = self.dispatch_house_finder_reply(reply.clone()) {
                let mut state = self.state.borrow_mut();
                state.pending_house_finder_replies.push_front(reply);
                state.pending_house_finder_replies.append(&mut replies);
                return Err(error);
            }
        }
        Ok(count)
    }

    #[cfg(not(feature = "client-wrath"))]
    fn dispatch_house_finder_reply(
        &self,
        reply: crate::c_api::c_housing::house_finder::HouseFinderReply,
    ) -> Result<()> {
        use crate::c_api::c_housing::house_finder::{
            HouseFinderReply, encode_neighborhoods, encode_plots,
        };
        match reply {
            HouseFinderReply::Neighborhoods { result, rows } => {
                let first_plots = rows.first().map(|row| row.plots.clone());
                let payload = encode_neighborhoods(self.lua.borrow_mut().state_mut(), rows);
                self.fire_event_with_args("NEIGHBORHOOD_LIST_UPDATED", &[result, payload])?;
                // Blizzard_HousingHouseFinder.lua:67-69: the server provides the first
                // neighborhood's data with the list, so the consumer does not request it.
                if let Some(plots) = first_plots {
                    let mut state = self.state.borrow_mut();
                    state
                        .pending_house_finder_replies
                        .push_back(HouseFinderReply::Plots(plots));
                }
                Ok(())
            }
            HouseFinderReply::Plots(plots) => {
                let payload = encode_plots(self.lua.borrow_mut().state_mut(), plots);
                self.fire_event_with_args("HOUSE_FINDER_NEIGHBORHOOD_DATA_RECIEVED", &[payload])
            }
        }
    }

    #[cfg(not(feature = "client-wrath"))]
    fn fire_owned_house_replies(
        &self,
        mut replies: std::collections::VecDeque<
            Vec<crate::c_api::c_housing::current_house::HouseInfo>,
        >,
    ) -> Result<usize> {
        let count = replies.len();
        while let Some(houses) = replies.pop_front() {
            let payload = crate::c_api::c_housing::owned_houses::encode_house_list(
                self.lua.borrow_mut().state_mut(),
                houses.clone(),
            );
            if let Err(error) = self.fire_event_with_args("PLAYER_HOUSE_LIST_UPDATED", &[payload]) {
                let mut state = self.state.borrow_mut();
                state.pending_owned_house_replies.push_front(houses);
                state.pending_owned_house_replies.append(&mut replies);
                return Err(error);
            }
        }
        Ok(count)
    }

    #[cfg(feature = "timed-signal-maps")]
    fn process_due_timed_signals(&self) -> usize {
        let due_signals = {
            let mut state = self.state.borrow_mut();
            crate::c_api::timed_signal_map::take_due_signals(&mut state)
        };
        let mut fired = 0;
        for signal in due_signals {
            if let Some(callback) = self.timer_callback(signal.id) {
                self.fire_timer_callback(
                    signal.owner_addon,
                    callback,
                    signal.id,
                    false,
                    Some(Val::Num(signal.key as f64)),
                );
                fired += 1;
            }
        }
        fired
    }

    #[cfg(not(feature = "timed-signal-maps"))]
    fn process_due_timed_signals(&self) -> usize {
        0
    }

    /// Fire OnUpdate handlers for all frames that have them registered.
    pub fn fire_on_update(&self, elapsed: f64) -> Result<()> {
        self.fire_on_update_timed(elapsed).map(|_| ())
    }

    /// Fire OnUpdate handlers and return stage timings for profiling.
    pub fn fire_on_update_timed(
        &self,
        elapsed: f64,
    ) -> Result<super::on_update::OnUpdateStageTimings> {
        super::globals::real::session_exit::advance_logout(self.rilua_mut().state_mut(), elapsed)?;
        self.run_engine_updates()?;
        let timings = super::on_update::fire(self, elapsed)?;
        let cooldown_update_pending =
            std::mem::take(&mut self.state.borrow_mut().actionbar_cooldown_update_pending);
        if cooldown_update_pending {
            self.fire_event("ACTIONBAR_UPDATE_COOLDOWN")?;
        }
        Ok(timings)
    }

    /// Engine work that precedes the frame OnUpdate handlers.
    fn run_engine_updates(&self) -> Result<()> {
        crate::c_api::c_login::advance(self)?;
        crate::c_api::c_input_interface_style::apply_on_glue_screen(self)?;
        // INFERRED (simulator policy): map the native queued notification to this
        // dispatch boundary, before frame OnUpdate handlers; native delivery timing is unknown.
        crate::c_api::store_catalog_model::flush_purchase_list_notification(self)?;
        // INFERRED (answer 183): the native navigation update runs on each frame, so a new UI
        // gets its frame without a new target.
        #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
        crate::c_api::c_navigation::update_navigation_frame(self.rilua_mut().state_mut())?;
        Ok(())
    }

    /// Fire the `EDIT_MODE_LAYOUTS_UPDATED` of world entry: the saved layouts and
    /// the pending reconcile flag.
    pub fn fire_edit_mode_layouts_updated(&self) -> Result<()> {
        let args =
            crate::c_api::c_edit_mode_cache::take_layout_event_args(self.rilua_mut().state_mut())?;
        let result = self.fire_event_with_args("EDIT_MODE_LAYOUTS_UPDATED", &args);
        self.state.borrow_mut().settle_edit_mode_startup();
        result
    }

    /// Get the time until the next timer fires, if any.
    pub fn next_timer_delay(&self) -> Option<Duration> {
        let state = self.state.borrow();
        let now = state.clock_now();
        let timer_delay = state
            .rilua_timers
            .iter()
            .filter(|timer| !timer.cancelled)
            .map(|timer| timer.fire_at.saturating_duration_since(now))
            .min();
        next_timer_or_signal_delay(timer_delay, &state)
    }

    /// Dump all frame positions for debugging.
    pub fn dump_frames(&self) -> String {
        let state = self.state.borrow();
        super::diagnostics::dump_frames(&state)
    }

    fn timer_callback(&self, timer_id: u64) -> Option<Val> {
        let mut lua = self.lua.borrow_mut();
        let callback = crate::lua_api::timer_layout::get_timer_callback(lua.state_mut(), timer_id);
        (!matches!(callback, Val::Nil)).then_some(callback)
    }

    fn fire_timer_callback(
        &self,
        owner_addon: Option<u16>,
        callback: Val,
        timer_id: u64,
        callback_receives_timer: bool,
        callback_arg: Option<Val>,
    ) {
        super::timer_dispatch::fire(
            self.lua.borrow_mut().state_mut(),
            owner_addon,
            callback,
            timer_id,
            callback_receives_timer,
            callback_arg,
        );
    }

    fn remove_timer_callback(&self, timer_id: u64) {
        let mut lua = self.lua.borrow_mut();
        crate::lua_api::timer_layout::remove_timer_callback(lua.state_mut(), timer_id);
    }
}

fn drain_addon_timing(state: &mut rilua::vm::state::LuaState) {
    let timing = registry_get(state, "__addon_timing");
    let Val::Table(timing_ref) = timing else {
        return;
    };
    let entries = state
        .gc
        .tables
        .get(timing_ref)
        .map(|table| table.hash_entries())
        .unwrap_or_default();
    let mut consumed_keys = Vec::new();
    {
        let mut sim = crate::lua_api::methods::borrow_state_mut(state)
            .expect("frame metrics require simulator state");
        for (key, value) in entries {
            let Val::Num(idx) = key else {
                continue;
            };
            let Val::Num(ms) = value else {
                continue;
            };
            consumed_keys.push(idx);
            if let Some(addon) = sim.addons.get_mut(idx as usize) {
                addon.runtime.current_frame_ms += ms;
            }
        }
    }
    for idx in consumed_keys {
        if let Some(table) = state.gc.tables.get_mut(timing_ref) {
            let _ = table.raw_set(Val::Num(idx), Val::Nil, &state.gc.string_arena);
        }
    }
}

pub(crate) fn finalize_frame_metrics_state(
    state: &mut rilua::vm::state::LuaState,
    frame_elapsed_ms: f64,
) {
    let retail = crate::client_profile::ACTIVE.uses_retail_model();
    if !retail {
        drain_addon_timing(state);
    }
    let mut state = crate::lua_api::methods::borrow_state_mut(state)
        .expect("frame metrics require simulator state");
    if crate::c_api::c_addon_profiler::uses_wall_clock_samples() {
        record_wall_profiler_sample(&mut state);
    } else {
        update_app_frame_metrics(&mut state.app_frame_metrics, frame_elapsed_ms);
    }
    let app = &state.app_frame_metrics;
    let retail_counts = retail.then_some((app.recent_frame_ms.len(), app.session_frame_count));
    update_addon_frame_metrics(&mut state.addons, retail_counts);
}

fn update_screen_dimensions(state: &mut SimState, canvas: (f32, f32), physical: (f32, f32)) {
    let (width, height) = canvas;
    state.screen_width = width;
    state.screen_height = height;
    state.physical_screen_width = physical.0;
    state.physical_screen_height = physical.1;
    state.invalidate_strata_buckets();
    state.widgets.set_layout_physical_height(physical.1);
    state.widgets.set_layout_canvas_size(width, height);
    update_screen_widgets_for_dimensions(state, width, height);
}

/// INFERRED: a requested resolution updates simulator display state and emits its display event.
#[cfg(not(feature = "client-wrath"))]
pub(crate) fn set_display_size_from_lua(
    lua_state: &mut rilua::vm::state::LuaState,
    width: f32,
    height: f32,
) -> LuaResult<()> {
    if ![width, height]
        .into_iter()
        .all(|value| value.is_finite() && value > 0.0)
    {
        return Err(rilua::runtime_error(
            "window dimensions must be finite and positive",
        ));
    }
    let canvas = (width / height * UI_REFERENCE_HEIGHT, UI_REFERENCE_HEIGHT);
    if !canvas.0.is_finite() {
        return Err(rilua::runtime_error(
            "window aspect ratio exceeds UI canvas range",
        ));
    }
    let mut model = crate::lua_api::methods::borrow_state_mut(lua_state)?;
    update_screen_dimensions(&mut model, canvas, (width, height));
    drop(model);
    refresh_text_after_display_change(lua_state);
    crate::lua_api::globals::state_backed_queries::dispatch_event_now(
        lua_state,
        "DISPLAY_SIZE_CHANGED",
        &[],
    )?;
    Ok(())
}

fn update_screen_widgets_for_dimensions(state: &mut SimState, width: f32, height: f32) {
    for name in &["UIParent", "WorldFrame"] {
        if let Some(id) = state.widgets.get_id_by_name(name)
            && let Some(frame) = state.widgets.get_mut_visual(id)
        {
            frame.width = width;
            frame.height = height;
        }
    }
}

fn install_screen_size_globals(env: &WowLuaEnv) {
    let reference_height = UI_REFERENCE_HEIGHT.to_string();
    let script = PIXEL_CONVERSION_LUA.replace("{UI_REFERENCE_HEIGHT}", &reference_height);
    env.exec(&script)
        .expect("install pixel conversion function");
}

/// Registered during bootstrap, before the globals are copied into the secure
/// environment: Blizzard_SimpleCheckout reads the physical size from there.
pub(super) fn register_screen_dimensions(state: &mut LuaState) {
    let dimensions: [(&str, RustFn); 3] = [
        ("GetScreenWidth", ui_dimension::<true>),
        ("GetScreenHeight", ui_dimension::<false>),
        ("GetPhysicalScreenSize", physical_screen_size),
    ];
    for (name, query) in dimensions {
        table_set_rust_fn_static(state, state.global, name, query)
            .expect("register screen dimension query");
    }
}

fn ui_dimension<const WIDTH: bool>(state: &mut LuaState) -> LuaResult<u32> {
    let model = borrow_state(state)?;
    let scale = model
        .widgets
        .get_id_by_name("UIParent")
        .and_then(|id| model.widgets.get(id))
        .map_or(1.0, |frame| frame.effective_scale);
    let dimension = if WIDTH {
        model.screen_width
    } else {
        model.screen_height
    };
    drop(model);
    state.push(Val::Num(f64::from(dimension) / f64::from(scale)));
    Ok(1)
}

fn physical_screen_size(state: &mut LuaState) -> LuaResult<u32> {
    let model = borrow_state(state)?;
    let (width, height) = (model.physical_screen_width, model.physical_screen_height);
    drop(model);
    state.push(Val::Num(f64::from(width)));
    state.push(Val::Num(f64::from(height)));
    Ok(2)
}

fn install_screen_mode_globals(env: &WowLuaEnv, screen_kind: ScreenKind) {
    let _ = crate::c_api::credits::register(env.lua.borrow_mut().state_mut());
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let _ = super::globals::real::glue_selection::register_season_query(
        env.lua.borrow_mut().state_mut(),
    );
    #[cfg(feature = "client-ptr")]
    register_ptr_screen_queries(env);
    super::globals::real::mouse_probes::update_screen_registration(env, screen_kind.is_glue())
        .expect("Classic cursor visibility globals should follow Glue screen mode");
    #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
    let _ = super::globals::real::glue_feature_status::register_all(&mut env.lua.borrow_mut());
    let is_glue = if screen_kind.is_glue() {
        "true"
    } else {
        "false"
    };
    let _ = env.exec(&format!(
        r#"
        __wow_screen_mode_is_glue = {is_glue}
        function InGlue()
            return {is_glue}
        end

        "#
    ));
}

#[cfg(feature = "client-ptr")]
fn register_ptr_screen_queries(env: &WowLuaEnv) {
    if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Ptr {
        let _ =
            super::globals::real::glue_character_season::register(env.lua.borrow_mut().state_mut());
        let _ = super::globals::real::glue_background::register_background_only(
            env.lua.borrow_mut().state_mut(),
        );
        let _ = super::globals::real::glue_background::register_model_ffx_only(
            env.lua.borrow_mut().state_mut(),
        );
    }
}

fn take_pending_timers(env: &WowLuaEnv) -> VecDeque<PendingTimer> {
    let mut state = env.state.borrow_mut();
    let mut pending = VecDeque::new();
    std::mem::swap(&mut pending, &mut state.rilua_timers);
    pending
}

fn process_timer_queue(
    env: &WowLuaEnv,
    mut timers: VecDeque<PendingTimer>,
    now: Instant,
) -> (usize, VecDeque<PendingTimer>) {
    let mut fired = 0usize;
    let mut requeue = VecDeque::new();
    while let Some(mut timer) = timers.pop_front() {
        if timer_should_wait(&timer, now) {
            requeue.push_back(timer);
            continue;
        }

        let Some(callback) = env.timer_callback(timer.id) else {
            continue;
        };

        env.fire_timer_callback(
            timer.owner_addon,
            callback,
            timer.id,
            timer.callback_receives_timer,
            timer.callback_arg,
        );
        fired += 1;

        if reschedule_timer(&mut timer, now) {
            requeue.push_back(timer);
            continue;
        }

        env.remove_timer_callback(timer.id);
    }

    (fired, requeue)
}

// INFERRED (R88h121 and Retail visible UI audit 8): measure the same wall-time
// interval as the addon timers. Simulation elapsed is not measured work.
fn record_wall_profiler_sample(state: &mut SimState) {
    let now = std::time::Instant::now();
    let elapsed = state
        .app_frame_metrics
        .profile_sample_started
        .replace(now)
        .map_or(0.0, |started| {
            now.duration_since(started).as_secs_f64() * 1000.0
        });
    let total_addon_ms = state
        .addons
        .iter()
        .filter(|addon| addon.folder_name != "__BuiltIn")
        .map(|addon| addon.runtime.current_frame_ms)
        .sum::<f64>();
    let metrics = &mut state.app_frame_metrics;
    metrics.overall_addon_peak_ms = metrics.overall_addon_peak_ms.max(total_addon_ms);
    metrics.attributed_spans.clear();
    update_app_frame_metrics(metrics, elapsed);
}

fn update_app_frame_metrics(metrics: &mut AppFrameMetrics, frame_elapsed_ms: f64) {
    metrics.recent_frame_ms.push_back(frame_elapsed_ms);
    if metrics.recent_frame_ms.len() > RECENT_FRAME_WINDOW_SIZE {
        metrics.recent_frame_ms.pop_front();
    }
    if frame_elapsed_ms > metrics.peak_ms {
        metrics.peak_ms = frame_elapsed_ms;
    }
    metrics.session_total_ms += frame_elapsed_ms;
    metrics.session_frame_count += 1;
}

fn update_addon_frame_metrics(addons: &mut [AddonInfo], retail_counts: Option<(usize, u64)>) {
    let include_idle = crate::c_api::c_addon_profiler::uses_wall_clock_samples();
    for addon in addons {
        let runtime = &mut addon.runtime;
        let ms = std::mem::take(&mut runtime.current_frame_ms);
        if let Some((recent, session)) = retail_counts {
            // A newly loaded addon contributed zero to earlier app samples.
            while runtime.recent_frames.len() < recent - 1 {
                runtime.recent_frames.push_front(0.0);
            }
            runtime.session_frame_count = session - 1;
        }
        if ms > 0.0 || include_idle {
            record_addon_sample(runtime, ms);
        }
    }
}

fn record_addon_sample(runtime: &mut super::state::AddonRuntimeMetrics, ms: f64) {
    runtime.recent_frames.push_back(ms);
    if runtime.recent_frames.len() > RECENT_FRAME_WINDOW_SIZE {
        runtime.recent_frames.pop_front();
    }
    runtime.peak_ms = runtime.peak_ms.max(ms);
    runtime.session_total_ms += ms;
    runtime.session_frame_count += 1;
    update_threshold_counters(runtime, ms);
}
