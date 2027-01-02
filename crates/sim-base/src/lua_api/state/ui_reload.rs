//! Retire UI-owned state without replacing the modeled game session.

use super::SimState;

impl SimState {
    pub fn in_combat_lockdown(&self) -> bool {
        let reload_window = crate::client_profile::ACTIVE
            == crate::client_profile::ClientProfile::Wrath
            && self.reload_allows_protected_actions;
        self.player.in_combat && !reload_window
    }

    pub fn discard_ui_environment(&mut self) {
        self.discard_ui_registries();
        self.discard_frame_handles();
        self.discard_ui_callbacks();
        self.discard_addon_runtime();
        self.discard_ui_xml_state();
        self.discard_ui_input();
        self.apply_requested_interface_style();
        self.crafting.recipe_favorites = Default::default();
        self.quest_log_selected_map_id = None;
        self.player.mail_refund_request_open = false;
        self.housing.catalog.shown_preview_guids.clear();
        self.ui_reload_requested = false;
        self.ui_reloaded = true;
        self.is_logged_in = false;
        // The new addon files load under the long script limit (answer 183).
        self.startup_script_watchdog_phase = true;
        // INFERRED: reconstructed addons load before the next world-entry dispatch.
        if crate::client_profile::ACTIVE.publishes_edit_mode_layouts() {
            self.in_world = false;
        }
        self.account_cvar_callback_pending = false;
        self.fake_chat_started = false;
        // Host policy: R88ad.8 leaves any reset of the native first-display state UNKNOWN.
        self.screen_first_display_state = 0;
        self.texture_manager
            .borrow_mut()
            .invalidate_source_generation();
    }

    /// Handles to frames of the retired registry. A kept one stops the creation of the frame
    /// in the new environment, or names a frame that no longer exists.
    fn discard_frame_handles(&mut self) {
        self.ping_radial_frame = None;
        self.click_frames.clear();
        // The next navigation update creates the frame again (answer 183).
        self.navigation_frame_active = false;
        #[cfg(feature = "client-wrath")]
        {
            self.wrath_legacy.map_arrows.clear();
        }
        #[cfg(feature = "retail-12-0-7")]
        self.url_texture_inputs.pending.clear();
    }

    fn discard_ui_registries(&mut self) {
        self.widgets = crate::widget::WidgetRegistry::new();
        self.secure_references.clear();
        self.font_dependents.clear();
        self.tooltips.clear();
        self.quest_blobs.clear();
        self.off_screen_max_snapshots.clear();
        self.fog_of_war_frames.clear();
        self.unit_position_frames.clear();
        self.message_frames.clear();
        self.private_aura_anchors = Default::default();
        #[cfg(not(feature = "client-wrath"))]
        {
            self.private_aura_sound_registrations = Default::default();
        }
        self.quest_portrait_state = None;
        self.strata_buckets = None;
        self.mouse_buckets = None;
        self.raise_counter = 0;
        self.pending_hit_grid_changes.clear();
        self.pending_texture_preloads.clear();
        self.action_ui_buttons.clear();
        self.open_panels.clear();
        self.menu_open = false;
        self.store_frame_shown = false;
    }

    fn discard_ui_callbacks(&mut self) {
        self.events = Default::default();
        self.scripts = Default::default();
        self.timers.clear();
        self.rilua_timers.clear();
        self.timer_callback_sources.clear();
        #[cfg(feature = "timed-signal-maps")]
        self.timed_signal_maps.clear();
        self.on_update_frames.clear();
        self.on_update_animations.clear();
        self.pending_scroll_range_updates.clear();
        self.animation_groups.clear();
        self.active_animation_groups.clear();
        self.next_anim_group_id = 1;
        self.anim_frame_to_group.clear();
        self.anim_frame_to_anim.clear();
        self.anim_sync_times.clear();
        self.visibility_queue = Default::default();
    }

    fn discard_addon_runtime(&mut self) {
        self.addons.clear();
        self.registered_load_with.clear();
        self.load_with_followers = None;
        self.set_toc_locale(self.toc_cache.locale.clone());
        self.addon_initialization_failures.clear();
        self.loading_addon_index = None;
        self.loading_addon_stack.clear();
        self.finished_addon_loads = 0;
        self.loading_addon_secure_env = None;
        self.executing_addon_index = None;
        self.loading_nil_symbol_environment = None;
        self.loading_scoped_script_env = None;
        self.widgets.forbidden_creation = None;
        self.loading_full_lockdown = false;
        self.loading_add_to_secure_env = false;
        self.loading_hide_from_global_env = false;
        self.loading_use_forbidden_object_table = false;
        self.loading_allow_untainted_creation = false;
        self.suppress_runtime_on_load_depth = 0;
        self.xml_load_addon_depth = 0;
        self.addon_performance_messages_shown.clear();
        self.nil_symbol_accesses.clear();
        self.global_publications.clear();
        self.secure_global_publications.clear();
        self.pending_nested_addon_diagnostics.clear();
        self.on_demand_saved_variables = None;
        self.console_output.clear();
    }

    fn discard_ui_xml_state(&mut self) {
        self.pending_warnings.clear();
        self.warning_operations.clear();
        self.xml_intrinsics.clear();
        // VERIFIED (answer 189, Retail and Mists): the client resets its binding tables and
        // requests the saved sets after the new UI files, so an unsaved change is lost.
        self.keybindings.reset_tables();
        self.keybindings.discard_declarations();
        self.toc_file_locations.clear();
        self.defer_xml_frame_anchors = false;
    }

    fn discard_ui_input(&mut self) {
        self.focused_frame_id = None;
        self.hovered_frame = None;
        self.mouseover = Default::default();
        self.active_drag_frame = None;
        self.active_motion_frame = None;
        self.active_slider_thumb_drag_frame = None;
        self.chat_edit_open_state = None;
        crate::c_api::cursor_return::clear_for_reload(self);
        // VERIFIED (request 182 part C, Retail and Mists): the client empties the override
        // table before the new addons load. INFERRED for the other clients, and for the
        // pending releases, which belong to the old environment. `base` stays.
        self.keybindings.overrides.clear();
        self.keybindings.mouselook_overrides.clear();
        self.keybindings.pending_releases.clear();
        // INFERRED: `Blizzard_Gamepad/Core.lua` starts in the Mkb style without a deactivation,
        // so a context of the old environment must not stay active.
        self.keybindings.active_contexts.clear();
        #[cfg(feature = "simulated-mouse-input")]
        self.simulated_mouse_inputs.clear();
    }
}
