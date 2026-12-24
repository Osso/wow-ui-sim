//! Shared state types for the WoW Lua API.
use super::state_types::MacroIconInputs;
pub use crate::c_api::c_character_services::CharacterServicesState;
use crate::cvars::CVarStorage;
use crate::event::{EventQueue, ScriptRegistry};
use crate::lua_api::animation::AnimGroupState;
use crate::lua_api::message_frame::MessageFrameData;
use crate::lua_api::tooltip::TooltipData;
use crate::screen::ScreenKind;
use crate::sound::SoundManager;
use crate::widget::WidgetRegistry;
use std::collections::{BTreeSet, HashMap, HashSet, VecDeque};
use std::path::PathBuf;
use std::time::Instant;

/// Local emote requests recorded by the simulator, before server application.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmoteRequest {
    Read,
    Cancel,
}

/// Host quest inputs. Log rows and map-task rows retain their supplied order.
#[derive(Default)]
pub struct QuestScenario {
    pub entries: Vec<QuestLogEntry>,
    /// The separate simulator acceptance log, an ordered subset of rich rows.
    pub accepted_quest_ids: Vec<u32>,
    pub map_tasks: Vec<QuestLogEntry>,
    pub completed: HashSet<i32>,
    pub descriptions: HashMap<i32, String>,
    pub objectives: HashMap<i32, crate::c_api::quest_objectives::QuestObjectiveProgress>,
}

impl QuestScenario {
    pub(super) fn validate(&self) -> crate::Result<()> {
        for rows in [&self.entries, &self.map_tasks] {
            let mut ids = HashSet::new();
            for row in rows {
                if row.quest_id <= 0 || !ids.insert(row.quest_id) {
                    return Err(crate::Error::Other(format!(
                        "invalid or duplicate quest ID {}",
                        row.quest_id
                    )));
                }
            }
        }
        let mut accepted = HashSet::new();
        for &id in &self.accepted_quest_ids {
            let represented = self.entries.iter().any(|row| row.quest_id as u32 == id);
            if !accepted.insert(id) || !represented {
                return Err(crate::Error::Other(format!(
                    "invalid or duplicate accepted quest ID {id}"
                )));
            }
        }
        Ok(())
    }
}

/// Identity supplied for the merchant interaction, separate from the target.
#[derive(Clone, Debug)]
pub struct MerchantNpcIdentity {
    pub name: String,
    pub creature_id: u32,
    pub display_id: u32,
}

/// Supplied tap flags for a unit identity; absent records use untapped scenario defaults.
#[cfg(feature = "client-wrath")]
#[derive(Clone, Copy, Debug, Default)]
pub struct WrathUnitTapState {
    pub tapped: bool,
    pub by_player: bool,
    pub by_all_threat_list: bool,
}

/// One Mists cinematic record, keyed by cinematic type.
#[cfg(feature = "client-mists")]
#[derive(Clone, Debug)]
pub struct CinematicRecord {
    pub movie_type: i32,
    pub movie_id: i32,
    pub can_cancel: bool,
    pub started_at: Instant,
    pub active: bool,
}

/// One recorded CinematicFinished result.
#[cfg(feature = "client-mists")]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CinematicFinishRecord {
    pub movie_type: i32,
    pub elapsed: std::time::Duration,
    pub user_canceled: bool,
    pub did_error: bool,
}

/// Empty-default Mists movie inputs and cinematic state.
#[cfg(feature = "client-mists")]
#[derive(Debug, Default)]
pub struct MoviePlaybackState {
    /// UNKNOWN native playback outcome; absent movie IDs have no supplied result.
    pub start_results: HashMap<u32, u32>,
    /// UNKNOWN game-movie flag; no verified setter in this scope, so it starts unset.
    pub(crate) game_movie_flag_set: bool,
    pub manager_movie_id: Option<i32>,
    pub cinematic_records: HashMap<i32, CinematicRecord>,
    pub last_cinematic_finish: Option<CinematicFinishRecord>,
    pub(crate) active_handles: HashSet<u64>,
    pub(crate) pending_finishes: VecDeque<u64>,
    pub(crate) dispatching_finish: bool,
}

macro_rules! build_empty_sim_state {
    ($collections:ident, $runtime:ident, $session_wtf_path:ident) => {{
        let cvars = CVarStorage::with_session_wtf_path(&$session_wtf_path);
        let restricted_actions = crate::c_api::restricted_actions::initial_states(&cvars);
        let quest_log_entries = QuestLogState::seeded();
        Self {
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            dangerous_scripts_allowed: false,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            scripts_disallowed_for_beta: false,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            kiosk_session: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            scripted_animation_effects: None,
            #[cfg(modern_retail_api)]
            ranged_slot: crate::c_api::ranged_slot::RangedSlotState::default(),
            store_glue: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            behavioral_messaging_receipts: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            configuration_warnings: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            system_requirements_checked: false,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            active_event_continent_name: None,
            pending_target_spell: Default::default(),
            loot_specialization: 0,
            loot_spec_window: None,
            pending_loot_specs: Vec::new(),
            world_loot_objects: Default::default(),
            widgets: WidgetRegistry::with_screen_size(
                $runtime.screen_width,
                $runtime.screen_height,
            ),
            #[cfg(test)]
            geometry_resolver_visits: std::cell::Cell::new(0),
            #[cfg(test)]
            geometry_pending_scans: std::cell::Cell::new(0),
            #[cfg(test)]
            geometry_layout_computations: std::cell::Cell::new(0),
            source_location_exclusions: Vec::new(),
            events: EventQueue::default(),
            private_aura_anchors: crate::c_api::private_aura_anchors::PrivateAuraAnchors::default(),
            private_aura_data: Default::default(),
            #[cfg(any(
                all(
                    feature = "retail-12-0-5",
                    any(feature = "profile-retail", feature = "client-ptr")
                ),
                feature = "client-retail",
                feature = "client-wowforever"
            ))]
            pending_spell_confirmation_prompts: HashMap::new(),
            #[cfg(feature = "nameplate-hit-test-insets")]
            nameplate_hit_test_insets:
                crate::c_api::c_nameplate_manager::NamePlateHitTestInsets::default(),
            input_interface_style: sim_input::InputInterfaceStyle::default(),
            #[cfg(feature = "client-wowforever")]
            swing_range: Default::default(),
            #[cfg(any(
                feature = "client-retail",
                feature = "client-ptr",
                feature = "client-wowforever"
            ))]
            gamepad_cursor_control_enabled: false,
            edit_mode_cache: sim_edit_mode::EditModeCacheState::new(
                crate::c_api::c_edit_mode_cache::PROFILE,
            ),
            edit_mode_store: None,
            #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
            last_gamepad_input_timestamp: None,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            gx_adapter_info: crate::c_api::video_window::default_gx_adapter_info(),
            video_capability_bytes: Default::default(),
            #[cfg(feature = "client-retail")]
            current_graphics_setting: 0,
            #[cfg(any(
                all(feature = "client-retail", feature = "retail-12-1-5"),
                feature = "client-wowforever"
            ))]
            performance_bar_protocol_types: None,
            #[cfg(ptr_forever_api)]
            gamepad_mapped_sticks: None,
            #[cfg(ptr_forever_api)]
            gamepad_allow_hover_events_with_free_look: false,
            #[cfg(feature = "weather-state")]
            weather: crate::c_api::c_weather::WeatherState::default(),
            #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
            encounter_timeline: crate::c_api::c_encounter_timeline::Timeline::default(),
            scripts: ScriptRegistry::default(),
            ui_reload_requested: false,
            session_lifecycle: super::env_lifecycle::SessionLifecycle::Active,
            addon_initialization_failures: HashMap::new(),
            save_failed_addons: false,
            cinematic_active: false,
            #[cfg(feature = "client-mists")]
            movie_playback: Default::default(),
            in_world: false,
            reload_allows_protected_actions: false,
            account_cvar_chunks_ready: [true; 2],
            account_cvar_callback_pending: false,
            ui_reloaded: false,
            session_wtf_path: $session_wtf_path,
            cvars,
            #[cfg(feature = "client-wrath")]
            legacy_gamma: 0.0,
            guild_roster_selection: 0,
            guild_events_enabled: false,
            guild_news_filters: [true; crate::c_api::c_guild_info::NEWS_FILTER_COUNT],
            guild_encounter_news_enabled: true,
            guild_reputation_enabled: false,
            guild_can_change_locale: false,
            guild_can_change_datacenter_locality: false,
            #[cfg(modern_retail_api)]
            guild_preferred_play: Default::default(),
            guild_request_inputs: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            guild_rewards: Vec::new(),
            guild_rename_status: None,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            guild_rename_checked_name: None,
            pending_guild_rename_status: Default::default(),
            runeforge_interaction: Default::default(),
            restriction_report_active: false,
            ping_radial_frame: None,
            ping_pending: Default::default(),
    ping_burst: Default::default(),
    #[cfg(feature = "client-wowforever")]
    ping_action_observations: Default::default(),
    #[cfg(feature = "client-wowforever")]
    ping_world_hits: Default::default(),
            profession_spec_inputs: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            guild_trade_skills_enabled: false,
            wrath_glyph_sockets: Default::default(),
            wrath_unspent_talent_points: Default::default(),
            wrath_talent_tabs: Default::default(),
            wrath_talent_rows: Default::default(),
            #[cfg(any(
                feature = "client-wrath",
                feature = "client-era",
                feature = "client-anniversary"
            ))]
            wrath_legacy: Default::default(),
            #[cfg(any(
                feature = "client-wrath",
                feature = "client-era",
                feature = "client-anniversary"
            ))]
            classic_talents: Default::default(),
            #[cfg(any(
                feature = "client-wrath",
                feature = "client-mists",
                feature = "client-era",
                feature = "client-anniversary"
            ))]
            classic_professions: Default::default(),
            #[cfg(feature = "client-wowforever")]
            skill_info: Default::default(),
            who_routing: Default::default(),
            lfg_list_roles: Default::default(),
            console_output: $collections.console_output,
            console_font_height: crate::lua_api::globals::real::console_presentation::INITIAL_FONT_HEIGHT,
            console_colors: Default::default(),
            tutorial_requests: ::std::vec::Vec::new(),
            anima_deposit_actions: Vec::new(),
            passed_time_events: [121, 248].into_iter().collect(),
            engraving: crate::c_api::engraving_inputs::EngravingInputs::default(),
            timers: $collections.timers,
            rilua_timers: ::std::collections::VecDeque::new(),
            next_timer_id: 1,
            timer_callback_sources: ::std::collections::HashMap::new(),
            #[cfg(feature = "timed-signal-maps")]
            timed_signal_maps: ::std::collections::HashMap::new(),
            focused_frame_id: $runtime.focused_frame_id,
            addons: $collections.addons,
            registered_load_with: ::std::vec::Vec::new(),
            load_with_followers: None,
            toc_cache: Default::default(),
            addon_saved_enable_state: None,
            addon_saved_version_check_enabled: None,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            scenario_observations: Default::default(),
            #[cfg(modern_retail_api)]
            gamepad_configuration_ids: Vec::new(),
            #[cfg(modern_retail_api)]
            gamepad_runtime: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            unit_observations: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            unit_power_bars: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            legacy_sound_drivers: Default::default(),
            guild_bank_logs: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            global_observations: Default::default(),
            system_chat_log: Vec::new(),
            addon_message_prefixes: Default::default(),
            unit_portraits: Default::default(),
            creature_portraits: Default::default(),
            font_dependents: Default::default(),
            click_binding_profile: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            social_queue: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            party_invite_confirmations: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            black_market: Default::default(),
            #[cfg(feature = "client-retail")]
            talking_head: Default::default(),
            adventure_map: AdventureMapState::default(),
            encounter_journal: EncounterJournalState::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            completed_encounters: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            raid_difficulty_redirects: Vec::new(),
            #[cfg(feature = "client-wowforever")]
            forever_difficulty_info: HashMap::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            pending_raid_info_replies: VecDeque::new(),
            #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
            pending_owned_house_replies: VecDeque::new(),
            #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
            pending_house_finder_replies: VecDeque::new(),
            pet_journal_hover: crate::c_api::c_pet_journal_hover::PetJournalHoverState::default(),
            pet_journal_search: Default::default(),
            anima_diversion: AnimaDiversionState::default(),
            garrison_talents: GarrisonTalentState::default(),
            monument: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            garrison_mission_lists: Default::default(),
            hyperlink_tooltip: Default::default(),
            trade_skill_crafting_ui_inputs: Default::default(),
            #[cfg(feature = "garrison-host-inputs")]
            garrison_trees: crate::c_api::c_garrison_trees::GarrisonTrees::default(),
            #[cfg(feature = "garrison-host-inputs")]
            garrison_landing_page:
                crate::c_api::c_garrison_landing_page::GarrisonLandingPage::default(),
            clipboard: ClipboardState::default(),
            chat_edit_open_state: None,
            #[cfg(feature = "retail-12-0-7")]
            host_chat_inputs: crate::lua_api::host_chat_inputs::HostChatInputs::default(),
            #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
            performance_inputs: crate::lua_api::performance_inputs::PerformanceInputs::default(),
            #[cfg(feature = "client-retail")]
            ui_cinematics: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            playable_movies: HashSet::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            campaign_lore: HashMap::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            account_expansion_level: None,
            #[cfg(feature = "retail-12-0-7")]
            url_texture_inputs: crate::c_api::url_texture_inputs::UrlTextureInputs::default(),
            #[cfg(feature = "retail-12-0-7")]
            unsupported_unit_tokens: HashSet::new(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            chat_messaging_lockdown: false,
            outgoing_addon_chat_restricted: false,
            emote_requests: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            censored_chat_lines: HashSet::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            cautionary_chat_messages: HashMap::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            chat_language_eligibility: HashMap::new(),
            chat_channel_observations: Default::default(),
            retained_chat_lines: HashMap::new(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            chat_expression_inputs: crate::c_api::chat_expressions::ChatExpressionInputs::default(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            party_ping_restriction: 0,
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            party_countdown_request: None,
            quest_portrait_state: None,
            tooltips: $collections.tooltips,
            clamp_inset_access_input: Default::default(),
            item_overrides: Default::default(),
            missing_items: Default::default(),
            missing_item_replies: Vec::new(),
            item_level_color_condition_23: None,
            item_level_color_condition_24: None,
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            item_stats: crate::c_api::ItemStatsState::default(),
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            item_set_bonuses: crate::c_api::ItemSetBonuses::default(),
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            ping_texture_kits: crate::c_api::PingTextureKits::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            ping_default_options: crate::c_api::PingDefaultOptions::default(),
            #[cfg(feature = "retail-12-0-0")]
            party_ai_guids: HashSet::new(),
            #[cfg(feature = "retail-12-0-5")]
            item_tooltip_levels: ::std::collections::HashMap::new(),
            item_tooltip_inputs: ::std::collections::HashMap::new(),
            item_tooltip_sell_price_unit_prices: ::std::collections::HashMap::new(),
            bag_item_tooltip_sell_price_statuses: ::std::collections::HashMap::new(),
            item_tooltip_sell_price_quantities: ::std::collections::HashMap::new(),
            equipped_item_tooltip_guids: ::std::collections::HashMap::new(),
            equipped_item_durability: ::std::collections::HashMap::new(),
            item_tooltip_socket_projections: ::std::collections::HashMap::new(),
            blocked_auras_by_unit: $collections.blocked_auras_by_unit,
            #[cfg(feature = "client-wowforever")]
            auras_secret_in_context: false,
            unit_stats_restricted: false,
            #[cfg(feature = "explicit-stat-inputs")]
            weapon_attack_power: ::std::collections::HashMap::new(),
            quest_blobs: $collections.quest_blobs,
            minimap_quest_blob_inside: HashMap::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            zone_story_info: HashMap::new(),
            fog_of_war_frames: $collections.fog_of_war_frames,
            unit_position_frames: $collections.unit_position_frames,
            report_player_eligible: false,
            report_major_categories: HashMap::new(),
            report_minor_categories: HashMap::new(),
            pending_player_reports: $collections.pending_player_reports,
            submitted_reports: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            afk_report_requests: Vec::new(),
            message_frames: $collections.message_frames,
            on_update_frames: $collections.on_update_frames,
            pending_scroll_range_updates: HashSet::new(),
            visible_on_update_cache: $runtime.visible_on_update_cache,
            strata_buckets: $runtime.strata_buckets,
            strata_tree_buckets: None,
            active_toplevel_show_orders: HashMap::new(),
            next_toplevel_show_order: 0,
            pending_hit_grid_changes: $collections.pending_hit_grid_changes,
            pending_texture_preloads: $collections.pending_texture_preloads,
            animation_groups: $collections.animation_groups,
            active_animation_groups: $collections.active_animation_groups,
            active_animation_template_nodes: HashSet::new(),
            next_anim_group_id: $runtime.next_anim_group_id,
            anim_frame_to_group: $collections.anim_frame_to_group,
            anim_frame_to_anim: $collections.anim_frame_to_anim,
            screen_width: $runtime.screen_width,
            screen_height: $runtime.screen_height,
            physical_screen_width: $runtime.screen_width,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            screen_dpi_scale: 1.0,
            // Neutral simulator inputs. R88h204 does not establish startup values.
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            screen_dpi_sizes: (1, 1),
            physical_screen_height: $runtime.screen_height,
            // INFERRED (simulator mapping): preserve neutral legacy startup inputs.
            display_scale_inputs: (1.0, 0.5, 1.0),
            screen_kind: $runtime.screen_kind,
            in_character_create: false,
            glue_login: Default::default(),
            glue_state: Default::default(),
            #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
            glue_feature_status: Default::default(),
            is_logged_in: $runtime.is_logged_in,
            startup_script_watchdog_phase: true,
            script_watchdog_timeout_override: None,
            post_event_workarounds_applied: false,
            screen_first_display_state: $runtime.screen_first_display_state,
            account_save_enabled: $runtime.account_save_enabled,
            account_save_in_progress: $runtime.account_save_in_progress,
            account_locked_post_save: $runtime.account_locked_post_save,
            last_account_store_purchase_request: $runtime.last_account_store_purchase_request,
            account_store_begin_purchase_succeeds: $runtime.account_store_begin_purchase_succeeds,
            last_account_store_refund_request: $runtime.last_account_store_refund_request,
            account_store_refund_succeeds: $runtime.account_store_refund_succeeds,
            account_store_category_items: $collections.account_store_category_items,
            account_store_currency_for_store: $collections.account_store_currency_for_store,
            account_store_currency_info: $collections.account_store_currency_info,
            account_store_storefront_state: $collections.account_store_storefront_state,
            last_account_store_storefront_info_request: $runtime
                .last_account_store_storefront_info_request,
            account_store_categories: $collections.account_store_categories,
            account_store_items: $collections.account_store_items,
            action_bar_state: ActionBarStateInfo::default(),
            spell_range_visualization: Default::default(),
            action_combat_range: Default::default(),
            bank_reagent_object: super::globals::real::bank_reagents::unknown_character_default(),
            action_bar_page: 1,
            has_vehicle_action_bar: false,
            vehicle_bar_index: 12,
            has_override_action_bar: false,
            override_bar_skin: None,
            override_bar_shows_health_bar: false,
            override_bar_shows_mana_bar: false,
            override_bar_index: 14,
            has_temp_shapeshift_action_bar: false,
            temp_shapeshift_bar_index: 1,
            has_bonus_action_bar: false,
            bonus_bar_index: 0,
            gamepad_stance_slots: HashMap::new(),
            spell_labels: HashMap::new(),
            action_bars: $collections.action_bars,
            action_flyout_ids: HashMap::new(),
            action_collections: HashMap::new(),
            #[cfg(feature = "client-ptr")]
            actionbar_cooldown_update_pending: false,
            action_repeat_active_slots: HashSet::new(),
            #[cfg(feature = "retail-12-0-5")]
            special_bar_spells: HashSet::new(),
            #[cfg(feature = "retail-12-0-5")]
            action_use_counts: HashMap::new(),
            spell_action_usability: HashMap::new(),
            action_outfits: $collections.action_outfits,
            action_macros: $collections.action_macros,
            equipped_gear_outfit_action_slots: $collections.equipped_gear_outfit_action_slots,
            plain_global_inputs: Default::default(),
            assisted_combat: AssistedCombatState::default(),
            action_highlights: ActionHighlightState::default(),
            extra_action_button: ExtraActionButtonState::default(),
            equipped_artifact: None,
            artifact_point_costs: HashMap::new(),
            allied_races: HashMap::new(),
            model_scenes: HashMap::new(),
            active_player_interactions: HashSet::new(),
            last_confirmed_interaction: None,
            #[cfg(feature = "client-wowforever")]
            shard_transfer: Default::default(),
            generic_widget_display: Default::default(),
            outdoor_pvp_world_state: Default::default(),
            should_use_hybrid_minimap: None,
            minimap_tracking_mask: None,
            // Preserve the prior simulator scenario radius; native zoom defaults are unknown.
            minimap_view_radius: 200.0,
            minimap_inset: None,
            party_item_levels: Default::default(),
            inspected_azerite_powers: Default::default(),
            equipped_relic_slots: Default::default(),
            battleground_enlistment: Default::default(),
            pvp_reward_caches: Default::default(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            available_brawl: None,
            azerite_item: None,
            scrapping_machine_name: String::new(),
            scrapping_selection: Default::default(),
            owned_item_context: Default::default(),
            item_overlay_flags: HashSet::new(),
            azerite_essence: AzeriteEssenceState::default(),
            azerite_empowered: AzeriteEmpoweredItemState::default(),
            barber_shop: BarberShopState::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            wow_survey_last_moment: None,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            wow_survey_opens: 0,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            expansion_trial_dialog_clicks: 0,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            expansion_trial_dialog_shown: 0,
            #[cfg(feature = "client-retail")]
            transmog_usable_refreshes: 0,
            #[cfg(feature = "client-retail")]
            transmog_camera_calls: 0,
            damage_meter: crate::c_api::c_damage_meter::DamageMeterInput::default(),
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            combat_log_history: crate::c_api::combat_log_history::CombatLogHistory::default(),
            item_interaction: None,
            item_interaction_tooltip_input: None,
            possession_spell_id: None,
            possession_object: None,
            major_factions: HashMap::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            major_faction_weekly_renown_caps: HashMap::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            major_factions_hidden: HashSet::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            renown_npc_faction_id: 0,
            reincarnation: Default::default(),
            major_faction_renown_levels: HashMap::new(),
            major_faction_renown_rewards: HashMap::new(),
            recent_allies: crate::c_api::c_recent_allies::RecentAlliesInput::default(),
            latest_transmog_appearance: None,
            account_wide_reputation_factions: HashSet::new(),
            reputation: Default::default(),
            perks_activities: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            perks_program: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            islands_queue: Default::default(),
            faction_paragon: HashMap::new(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            active_brawl: None,
            pvp_area_inputs: Default::default(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            special_event_brawl: None,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            transmog_collectable_sources: HashMap::new(),
            #[cfg(any(
                feature = "retail-12-0-0",
                feature = "client-mists",
                feature = "client-era",
                feature = "client-anniversary",
                feature = "client-wowforever"
            ))]
            transmog_appearance_sources: HashMap::new(),
            #[cfg(feature = "client-wowforever")]
            forever_appearance_item_ids: HashMap::new(),
            transmog_new_sources: HashSet::new(),
            #[cfg(any(
                feature = "retail-12-0-0",
                feature = "client-mists",
                feature = "client-era",
                feature = "client-anniversary",
                feature = "client-wowforever"
            ))]
            transmog_illusions: Vec::new(),
            #[cfg(any(
                feature = "retail-12-0-0",
                feature = "client-mists",
                feature = "client-era",
                feature = "client-anniversary",
                feature = "client-wowforever"
            ))]
            viewed_outfit_slots: HashMap::new(),
            #[cfg(any(
                feature = "retail-12-0-0",
                feature = "client-mists",
                feature = "client-era",
                feature = "client-anniversary",
                feature = "client-wowforever"
            ))]
            pending_transmog_cost: None,
            transmog_outfit_locks: HashSet::new(),
            #[cfg(any(
                feature = "retail-12-0-0",
                feature = "client-mists",
                feature = "client-era",
                feature = "client-anniversary",
                feature = "client-wowforever"
            ))]
            transmog_outfit_catalog: crate::c_api::c_transmog_outfit_info::OutfitCatalog::default(),
            #[cfg(any(
                feature = "retail-12-0-0",
                feature = "client-mists",
                feature = "client-era",
                feature = "client-anniversary",
                feature = "client-wowforever"
            ))]
            transmog_outfits: crate::c_api::c_transmog_outfit_info::OutfitState::default(),
            #[cfg(any(
                feature = "retail-12-0-0",
                feature = "client-mists",
                feature = "client-era",
                feature = "client-anniversary",
                feature = "client-wowforever"
            ))]
            active_transmog_outfit_id: None,
            #[cfg(any(
                feature = "retail-12-0-0",
                feature = "client-mists",
                feature = "client-era",
                feature = "client-anniversary",
                feature = "client-wowforever"
            ))]
            viewed_transmog_outfit_id: None,
            // Simulator initial policy; native default is unverified.
            outfit_situations_enabled: false,
            heirloom_class_filter: 0,
            heirloom_filters: Default::default(),
            heirloom_spec_filter: 0,
            heirloom_upgrade_targeting: Default::default(),
            transmog_set_filters: HashMap::new(),
            transmog_sets: crate::c_api::c_transmog_sets::TransmogSets::default(),
            #[cfg(any(
                feature = "retail-12-0-0",
                feature = "client-mists",
                feature = "client-era",
                feature = "client-anniversary",
                feature = "client-wowforever"
            ))]
            transmog_custom_sets: crate::c_api::c_transmog_collection::CustomSets::default(),
            #[cfg(feature = "client-retail")]
            inspect_transmog: Default::default(),
            equipped_outfit_locked: false,
            locked_action_slots: HashSet::new(),
            level_link_locked_spells: HashSet::new(),
            is_active_battlefield: false,
            spell_trade_skill_links: HashMap::new(),
            spell_id_aliases: HashMap::new(),
            #[cfg(modern_retail_api)]
            spell_passive_attribute_masks: HashMap::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            spell_ui_flags: HashMap::new(),
            #[cfg(modern_retail_api)]
            spell_presentation: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            spell_override_observations: HashMap::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            spellbook_override_observations: HashMap::new(),
            spell_tooltip_inputs: HashMap::new(),
            trait_rank_descriptions: HashMap::new(),
            recipe_rank_tooltip_cache: Default::default(),
            aura_tooltip_inputs: HashMap::new(),
            spell_tooltip_cost_contexts: HashMap::new(),
            #[cfg(feature = "maw-power-model")]
            maw_powers: Default::default(),
            has_active_delve: false,
            has_active_lair: false,
            active_lair_is_lfg: false,
            title_friend_requests: Vec::new(),
            club_battle_tag_friend_requests: Vec::new(),
            clubs: crate::c_api::club_model::ClubState::default(),
            club_finder: crate::c_api::c_club_finder::ClubFinderState::default(),
            spell_cooldown_categories: HashMap::new(),
            spellbook_auto_cast: HashMap::new(),
            #[cfg(modern_retail_api)]
            pending_spell_intros: Default::default(),
            spellbook_low_rank: HashSet::new(),
            spellbook_class_talents: HashSet::new(),
            spellbook_loose_flyout_members: HashSet::new(),
            spell_cooldown_item_sources: HashMap::new(),
            active_blocked_rolesets: Vec::new(),
            active_allowed_rolesets: Vec::new(),
            encounter_events: Default::default(),
            quest_hub_related_quests: HashMap::new(),
            quest_hub_related_area_pois: HashMap::new(),
            neighborhood_task_reward_scales: HashMap::new(),
            #[cfg(feature = "retail-12-0-7")]
            delve_entrance_title: None,
            #[cfg(feature = "client-retail")]
            delve_entrance_background_widget_set_id: crate::c_api::c_delves_entrance::FUNGAL_FOLLY_BACKGROUND_SET,
            #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
            last_bnet_invite_game_account_id: None,
            tiered_entrance_pde_id: 0,
            tiered_entrance_affix_tree_id: None,
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            tiered_entrance_type: crate::c_api::c_delves_entrance::TIERED_ENTRANCE_TYPE_DELVE,
            #[cfg(feature = "retail-12-0-7")]
            player_controlled_vehicle_sources: HashSet::new(),
            #[cfg(feature = "retail-12-0-7")]
            known_shipped_asset_ids: HashSet::new(),
            #[cfg(feature = "retail-12-0-7")]
            known_loose_asset_paths: HashSet::new(),
            last_delve_eligibility_map_id: None,
            curio_links: HashMap::new(),
            #[cfg(feature = "retail-12-0-5")]
            click_bindable_spells: HashSet::new(),
            #[cfg(feature = "unit-aura-queries")]
            cooldown_aura_associations: Default::default(),
            aura_spell_classifications: Default::default(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            private_aura_sound_registrations: Default::default(),
            #[cfg(feature = "aura-instance-enumeration")]
            spell_aura_durations: HashMap::new(),
            #[cfg(feature = "base-spell-relationships")]
            base_spell_relationships: Default::default(),
            spell_loss_of_control: HashMap::new(),
            player_has_full_control: true,
            active_loss_of_control: HashMap::new(),
            spell_flyouts: HashMap::new(),
            #[cfg(feature = "client-wowforever")]
            spell_flyout_order: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            call_pet_spell_indices: HashMap::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            player_call_pet_names: Vec::new(),
            action_profession_quality: HashMap::new(),
            addon_base_paths: $collections.addon_base_paths,
            texture_manager: Default::default(),
            suppress_runtime_on_load_depth: $runtime.suppress_runtime_on_load_depth,
            defer_xml_frame_anchors: $runtime.defer_xml_frame_anchors,
            mouse_position: $runtime.mouse_position,
            mouse_delta: (0.0, 0.0),
            mouse_disabled: None,
            mouse_force_available: false,
            mouse_availability_inhibited: false,
            mouse_inhibition_cancelled: false,
            mouse_availability_source: false,
            mouse_available_cursor_requested: None,
            mouse_available: None,
            hovered_frame: $runtime.hovered_frame,
            active_drag_frame: $runtime.active_drag_frame,
            active_slider_thumb_drag_frame: $runtime.active_slider_thumb_drag_frame,
            mouse_buttons: $runtime.mouse_buttons,
            #[cfg(feature = "simulated-mouse-input")]
            simulated_mouse_inputs: ::std::collections::VecDeque::new(),
            next_report_token: $runtime.next_report_token,
            party_members: $collections.party_members,
            party_group_active: $runtime.party_group_active,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            party_policy_flags: Default::default(),
            #[cfg(modern_retail_api)]
            raid_list_status: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            instance_abandon_vote: Default::default(),
            party_is_raid: None,
            home_subgroup_roster: None,
            instance_subgroup_roster: None,
            group_member_counts: GroupMemberCountsState::default(),
            #[cfg(all(
                feature = "retail-12-0-5",
                any(feature = "profile-retail", feature = "client-ptr")
            ))]
            identity_secret_guids: HashSet::new(),
            #[cfg(all(
                feature = "retail-12-0-5",
                any(feature = "profile-retail", feature = "client-ptr")
            ))]
            instance_identity: Default::default(),
            wrath_relic_slot: Default::default(),
            #[cfg(feature = "client-wrath")]
            wrath_unit_tap_states: HashMap::new(),
            current_target: $runtime.current_target,
            unit_target_guids: HashMap::new(),
            unit_threats: HashMap::new(),
            threat_palette: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            unit_effectively_tank_auras: HashMap::new(),
            #[cfg(feature = "charged-power-points")]
            unit_charged_power_points: HashMap::new(),
            #[cfg(feature = "client-wowforever")]
            specialization_system: 0,
            unit_guid_overrides: HashMap::new(),
            player_owned_or_controlled_unit_guids: HashSet::new(),
            previous_target: None,
            target_priority_highlight: Default::default(),
            previous_hostile_guid: None,
            previous_friendly_guid: None,
            current_focus: $runtime.current_focus,
            #[cfg(feature = "retail-12-0-5")]
            npc_follower_guids: HashSet::new(),
            soft_interact_target: None,
            preferred_gamepad_interact_guid: None,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            last_interacted_guid: None,
            #[cfg(modern_retail_api)]
            unit_cursor_art: HashMap::new(),
            enemy_pool: Vec::new(),
            #[cfg(feature = "client-retail")]
            nearest_target_world: None,
            #[cfg(feature = "client-retail")]
            nearest_target_list: None,
            unit_raid_target_icons: HashMap::new(),
            sound_manager: $runtime.sound_manager,
            #[cfg(classic_client_api)]
            mists_combat_audio_alert_state_gate: $runtime.mists_combat_audio_alert_state_gate,
            #[cfg(classic_client_api)]
            mists_combat_audio_spec_settings: Default::default(),
            #[cfg(classic_client_api)]
            mists_combat_audio_voice_count: 0,
            #[cfg(feature = "client-retail")]
            managed_frame_visibility: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            game_message_info: crate::lua_api::globals::real::game_message_info::default_rows(),
            #[cfg(feature = "client-wowforever")]
            vocal_error_sound_kits: Default::default(),
            #[cfg(feature = "client-wowforever")]
            supplied_ui_colors: Some(crate::c_api::c_ui_color::forever_default_colors()),
            last_sound_kit_requested: $runtime.last_sound_kit_requested,
            item_sound_kits: HashMap::new(),
            #[cfg(feature = "client-wrath")]
            last_ui_error_message: None,
            #[cfg(feature = "client-wrath")]
            last_sound_name_requested: None,
            cooldown_viewer_cooldowns: Default::default(),
            cooldown_viewer_group_buffs: Vec::new(),
            cooldown_viewer_layout_data: String::new(),
            cooldown_viewer_availability: Default::default(),
            #[cfg(feature = "spell-classification-queries")]
            spell_classifications: Default::default(),
            #[cfg(feature = "nameplate-configuration")]
            nameplate_configuration: Default::default(),
            recipe_quality_inputs: Default::default(),
            recipe_source_text: Default::default(),
            crafted_item_quality: Default::default(),
            pvp_catalog: Default::default(),
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            prey_inputs: Default::default(),
            button_header_inputs: Default::default(),
            ui_widget_inputs: crate::c_api::ui_widget_manager::seed_demo_world_quest_widgets(),
            #[cfg(feature = "rest-policy-flags")]
            combat_log_restricted: false,
            #[cfg(feature = "rest-policy-flags")]
            pet_bonus_slot_available: false,
            #[cfg(feature = "rest-policy-flags")]
            limited_input_allowed: [false; 4],
            #[cfg(feature = "action-spell-range")]
            action_spell_ranges: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            spell_range_checks: Default::default(),
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            weekly_reward_progress: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            auto_complete_realms: Vec::new(),
            weekly_rewards: Default::default(),
            vault_season: Default::default(),
            #[cfg(feature = "encounter-warning-settings")]
            encounter_warning_settings: Default::default(),
            #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
            last_sound_request: None,
            #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
            headless_playback: Default::default(),
            last_sound_file_requested: $runtime.last_sound_file_requested,
            last_stopped_sound_handle: $runtime.last_stopped_sound_handle,
            combat_audio_speaker_speed: 0.0,
            combat_audio_known_targets: Vec::new(),
            combat_text_active_unit: None,
            current_combat_text: None,
            combat_audio_speaker_volume: 100.0,
            combat_audio_format_settings: HashMap::new(),
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            combat_audio_spec_settings: HashMap::new(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            combat_audio_categories: Default::default(),
            #[cfg(not(feature = "client-wrath"))]
            combat_audio_throttles: HashMap::new(),
            neighborhood_tracked_tasks: BTreeSet::new(),
            weapon_enchants: Default::default(),
            last_launched_url: $runtime.last_launched_url,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            indexed_urls: HashMap::new(),
            highlighted_map_scene_character_guid: $runtime.highlighted_map_scene_character_guid,
            secure_attribute_drivers: $collections.secure_attribute_drivers,
            secure_state_dispatch_ready: false,
            rot_damage_level: $runtime.rot_damage_level,
            fps: $runtime.fps,
            start_time: $runtime.start_time,
            casting: $runtime.casting,
            channeling: $runtime.channeling,
            next_cast_id: $runtime.next_cast_id,
            gcd: $runtime.gcd,
            spell_cooldowns: $collections.spell_cooldowns,
            spell_charges: ::std::collections::HashMap::new(),
            ranged_auto_attack_spell_id: 0,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            deadly_debuff_info: HashMap::new(),
            spell_cast_context_is_null: None,
            #[cfg(feature = "retail-12-1-5")]
            spell_identifier_metadata_source: None,
            spell_learn_levels: ::std::collections::HashMap::new(),
            #[cfg(feature = "retail-12-0-0")]
            spell_cast_counts: ::std::collections::HashMap::new(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            spell_reagent_pairs: ::std::collections::HashMap::new(),
            #[cfg(modern_retail_api)]
            spell_reagent_inventory: Default::default(),
            spell_visibility_results: None,
            cooldowns_restricted: false,
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            spell_max_cumulative_aura_applications: ::std::collections::HashMap::new(),
            pvp_match_active: false,
            pvp_match_winner: None,
            pvp_timer_running: false,
            pvp_timer_deadline_ms: 0,
            pvp_request_transport: Default::default(),
            aura_filter_facts: Default::default(),
            #[cfg(feature = "aura-instance-enumeration")]
            group_buff_settings: Default::default(),
            target_auras: crate::lua_api::globals::auras::target_fixture_auras(),
            inventory_item_cooldowns: ::std::collections::HashMap::new(),
            item_cooldowns: ::std::collections::HashMap::new(),
            action_ui_buttons: $collections.action_ui_buttons,
            cursor_item: $runtime.cursor_item,
            cursor_storage: Default::default(),
            container_actions: Default::default(),
            item_upgrade_eligibility: Default::default(),
            item_upgrade_previews: Default::default(),
            reforge: Default::default(),
            r88s_inventory_inputs: Default::default(),
            loading_addon_index: $runtime.loading_addon_index,
            loading_addon_stack: $runtime.loading_addon_stack,
            loading_addon_secure_env: $runtime.loading_addon_secure_env,
            executing_addon_index: $runtime.executing_addon_index,
            loading_nil_symbol_environment: None,
            xml_load_addon_depth: $runtime.xml_load_addon_depth,
            loading_forbidden: $runtime.loading_forbidden,
            loading_full_lockdown: $runtime.loading_full_lockdown,
            loading_scoped_script_env: $runtime.loading_scoped_script_env,
            loading_add_to_secure_env: $runtime.loading_add_to_secure_env,
            loading_hide_from_global_env: $runtime.loading_hide_from_global_env,
            loading_use_forbidden_object_table: $runtime.loading_use_forbidden_object_table,
            loading_allow_untainted_creation: $runtime.loading_allow_untainted_creation,
            app_frame_metrics: AppFrameMetrics {
                profile_sample_started: Some(std::time::Instant::now()),
                ..Default::default()
            },
            addon_performance_messages_shown: HashSet::new(),
            talents: super::talent_state::TalentState::new(),
            lua_errors: $collections.lua_errors,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            error_callstack_height: None,
            lua_error_records: $collections.lua_error_records,
            lua_error_counts: $collections.lua_error_counts,
            nil_symbol_accesses: $collections.nil_symbol_accesses,
            global_publications: HashSet::new(),
            secure_global_publications: HashSet::new(),
            pending_nested_addon_diagnostics: HashMap::new(),
            pending_warnings: Vec::new(),
            warning_operations: Vec::new(),
            xml_intrinsics: HashMap::new(),
            toc_file_locations: HashMap::new(),
            runtime_addon_diagnostics: LoadDiagnostics::default(),
            global_show_hide_depth: 0,
            anim_sync_times: $collections.anim_sync_times,
            #[cfg(feature = "retail-12-0-5")]
            nearest_party_member_token: None,
            #[cfg(feature = "retail-12-0-5")]
            aura_entry_ids: crate::c_api::aura_entry_ids::AuraEntryIds::default(),
            unit_health_knowledge: HashMap::new(),
            expansion_landing_page_unlocked: false,
            content_tracking: Default::default(),
            player: PlayerState::seeded(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            remote_player_identity: HashMap::new(),
            war_mode: crate::c_api::c_pvp::war_mode::WarModeState::default(),
            pvp_talents: crate::c_api::c_spec::PvpTalentState::default(),
            #[cfg(feature = "client-retail")]
            pvp_talent_tooltip:
                crate::c_api::c_tooltip_info_pvp_talent::PvpTalentTooltipInputs::default(),
            #[cfg(feature = "client-wowforever")]
            forever_pvp_talent_spell_ids: HashMap::new(),
            player_xp: PlayerXpState::default(),
            account_type: crate::lua_api::state_types::AccountTypeState::default(),
            bind_location: "Stormwind City".into(),
            pvp_honor: PvpHonorState::default(),
            world: super::state_types::seeded_world_state(),
            encounter_policy: Default::default(),
            bag_items: $collections.bag_items,
            new_bag_items: HashSet::new(),
            #[cfg(feature = "client-retail")]
            bag_battle_pet_tooltip_acceptance: HashMap::new(),
            #[cfg(feature = "client-retail")]
            bag_battle_pet_tooltip_snapshots: HashMap::new(),
            bag_item_repair_costs: HashMap::new(),
            item_equip: crate::c_api::item_spell::item_equip::ItemEquipState::default(),
            container_item_quests: HashMap::new(),
            bag_info: super::state_defaults::default_bag_info(),
            tracked_recipes: $collections.tracked_recipes,
            crafting: CraftingState::default(),
            trainer: crate::c_api::trainer_service::TrainerState::default(),
            net_stats: NetStats::default(),
            game_clock: GameClock::default(),
            store_frame_shown: false,
            store_visibility: Default::default(),
            timerunning_season_id: None,
            active_timerunning_season_id: 0,
            #[cfg(feature = "client-wowforever")]
            live_event_clicks: Vec::new(),
            timerunning_season_seconds_remaining: 0,
            modifier_keys: ModifierKeys::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            modified_clicks: crate::lua_api::globals::real::modifier_keys::stock_modified_clicks(),
            pressed_keys: HashSet::new(),
            game_rules: GameRulesState::default(),
            credits: Default::default(),
            discord: DiscordState::default(),
            forever_startup: crate::c_api::forever_startup::StartupInputs::stock(),
            #[cfg(feature = "client-wowforever")]
            tutorial_start_choices: Vec::new(),
            external_event_url: Default::default(),
            player_choice: PlayerChoiceState::default(),
            housing_service_enabled: true,
            housing: HousingState::default(),
            catalog_shop_products: crate::c_api::c_catalog_shop_products::CatalogShopProducts::with_navigation_defaults(),
            #[cfg(feature = "client-ptr")]
            catalog_shop_interaction: Default::default(),
            store_public_eligibility: Default::default(),
            housing_bundles: Default::default(),
            pet_battles: PetBattleState::default(),
            pet: PetState::default(),
            lfg_list_counts: LfgListCounts::default(),
            lfg_applicants: Vec::new(),
            lfg_active_entry: None,
            can_use_premade_group: true,
            premade_group_finder_style: Default::default(),
            lfr_availability: crate::c_api::stock_lfr_availability(),
            lfr_access: (true, String::new()),
            click_binding_tutorial_shown: true,
            visible_inventory_slots: HashMap::new(),
            secondary_transmog_inventory_slots: HashSet::new(),
            transmog_availability: crate::c_api::transmog_availability::TransmogAvailability::stock(
            ),
            spectating: false,
            commentator_match: Default::default(),
            scenario_finder_availability: None,
            mists_party_min_level: None,
            lfg_category_info: default_lfg_category_info(),
            lfg_queue_entries: Vec::new(),
            lfg_lock_states: Vec::new(),
            lfg_dungeon_catalog: Default::default(),
            group_finder_access: None,
            dungeon_finder_access: None,
            lfg_active_categories: ::std::collections::HashSet::new(),
            lfg_queued_dungeons: ::std::collections::HashMap::new(),
            lfg_comment: String::new(),
            lfg_suspended_players: Default::default(),
            lfg_expand_prompt: None,
            inspect_specialization_cache: None,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            inspect_honor: Default::default(),
            #[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-mists"
))]
            pvp_ratings: Default::default(),
            lfg_queue_pop_delay_seconds: DEFAULT_LFG_QUEUE_POP_DELAY_SECONDS,
            lfg_queue_pop_due_at: None,
            lfg_active_proposal: None,
            lfg_proposal_encounters: crate::c_api::lfg_proposal_catalog::default_encounters(),
            lfg_encounter_masks: Default::default(),
            lfg_random_cooldown_units: ::std::collections::HashSet::new(),
            lfg_activity_groups: default_lfg_activity_groups(),
            lfg_activities: default_lfg_activities(),
            lfg_search_text_filter: None,
            lfg_search_result_ids: Vec::new(),
            lfg_advertisement_reports: Vec::new(),
            lfg_search_timer_ids: Vec::new(),
            lfg_applications: Vec::new(),
            lfg_next_application_id: 1,
            lfg_advanced_filter: LfgAdvancedFilter::default(),
            lfg_language_filter: {
                let mut m = std::collections::HashMap::new();
                m.insert("enUS".to_string(), true);
                m
            },
            #[cfg(feature = "client-retail")]
            lfd_lock_requests: Default::default(),
            lfd_deserter_expiration: None,
            lfg_roles: LfgRoleSelection::default(),
            current_region: Default::default(),
            web_ticket: Default::default(),
            release_timer: None,
            no_release_aura: None,
            lfg_role_check: None,
            lfg_role_check_response: None,
            lfg_ready_check: Default::default(),
            mythic_plus_leaver: false,
            lfd_dungeons: default_lfd_dungeons(),
            lfg_tooltip_rewards_ready: false,
            lfd_shortage_offers: HashMap::new(),
            lfd_role_restrictions: Default::default(),
            lfg_tooltip_reward_groups: Vec::new(),
            #[cfg(feature = "client-retail")]
            lfg_completion: None,
            #[cfg(feature = "client-retail")]
            lfg_boot_proposal: None,
            lfd_enabled_dungeons: ::std::collections::HashMap::new(),
            lfd_collapsed_headers: Default::default(),
            lfd_random_members: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            active_client_scenes: HashSet::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            quest_session: Default::default(),
            photo_sharing_authorized: false,
            photo_sharing_enabled: false,
            tutorial_flags: $collections.tutorial_flags,
            wowlabs: WowLabsState::default(),
            archaeology: ArchaeologyState::default(),
            arrow_callouts: ArrowCalloutState::default(),
            gardenweald: GardenwealdState::default(),
            viewed_artifact: ViewedArtifactState::default(),
            relic_forge_at_forge: false,
            artifact_relic_items: HashSet::new(),
            quest_log: Vec::new(),
            quest_watch_types: crate::c_api::seed_quest_watch_types(&quest_log_entries.entries),
            quest_log_entries,
            super_track: Default::default(),
            navigation_frame_active: false,
            quest_war_mode_eligibility: HashSet::new(),
            pending_quest_offer: None,
            quest_choice_id: None,
            quest_choice_response_id: None,
            quest_poi_map_id: None,
            selected_quest_log_id: None,
            quest_reward_spell_cache: HashMap::new(),
            quest_reward_spell_info: HashMap::new(),
            quest_detail_reward_spells: None,
            #[cfg(feature = "retail-12-0-5")]
            quest_favor: Default::default(),
            quest_short_expiration_warnings: ::std::collections::HashSet::new(),
            abandon_quest_id: None,
            tracked_achievements: Vec::new(),
            // Simulator initial policy matches the cached trainer panel constants.
            #[cfg(feature = "client-wrath")]
            wrath_trainer_filters: [true, true, false],
            bank_frame_open: false,
            guild_bank_frame_open: false,
            bank_purchased_slots: 0,
            bank_slot_purchase_pending: false,
            #[cfg(feature = "client-mists")]
            guild_bank_money: 123_456,
            #[cfg(not(feature = "client-mists"))]
            guild_bank_money: 0,
            // Mists starts with no money limit, as before rank inputs.
            guild_bank_withdraw_money_remaining: if cfg!(feature = "client-mists") {
                -1
            } else {
                0
            },
            guild_bank_can_repair: false,
            guild_bank_tab_cost: 0,
            guild_bank_text: ::std::collections::HashMap::new(),
            current_guild_bank_tab: 1,
            guild_bank_items: ::std::collections::HashMap::new(),
            guild_bank_tabs: Vec::new(),
            merchant_frame_open: false,
            merchant_npc: None,
            // Inferred default scenario: no configured repair service.
            merchant_repair_capable: false,
            #[cfg(any(
                feature = "client-retail",
                feature = "client-wowforever",
                feature = "client-wrath"
            ))]
            merchant_repair_pricing: None,
            merchant_sell_all_junk_feature_enabled: false,
            tabard_frame_open: false,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            tabard_vendor: Default::default(),
            trainer_frame_open: false,
            socket_frame_open: false,
            loot_frame_open: false,
            legacy_loot_mode: false,
            guild_registrar_open: false,
            pet_stables_open: false,
            stable_active_pets: None,
            stable_pet_slots: HashMap::new(),
            stable_pet_spec_infos: None,
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            allow_recent_allies_see_location: true,
            #[cfg(modern_retail_api)]
            stable_reads: crate::c_api::c_stable_info::forever::StableReadState::default(),
            #[cfg(feature = "interaction-dialogs")]
            interaction_dialogs: Default::default(),
            #[cfg(feature = "player-requests")]
            player_requests: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            session_logging: Default::default(),
            merchant_items: Vec::new(),
            merchant_filter: 0,
            merchant_item_refundable: HashMap::new(),
            purchase_inputs: Default::default(),
            inventory_candidates: Default::default(),
            merchant_links: Default::default(),
            // No extended-cost record is observed until the host supplies one.
            merchant_offer_costs: HashMap::new(),
            merchant_offer_categories: HashMap::new(),
            merchant_item_requirements: HashMap::new(),
            merchant_player_ratings: HashMap::new(),
            #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
            merchant_currencies: Vec::new(),
            // Explicit empty buyback scenario; not a native account-state default.
            merchant_buyback_items: Vec::new(),
            loot_slots: Vec::new(),
            loot_claimed_slots: HashSet::new(),
            last_loot_roll_choice: None,
            auction_browse_items: Vec::new(),
            #[cfg(feature = "client-wrath")]
            refer_a_friend_linked_guids: HashSet::new(),
            summon_friend_cooldown: Default::default(),
            raf_versions: Vec::new(),
            raf_service: Default::default(),
            raf_linked_guids: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            raf_recruit_accounts: Default::default(),
            raf_system_enabled: false,
            raf_recruitment_refresh_pending: false,
            raf_system_supported: false,
            loot_method: LootMethodState::default(),
            loot_history: LootHistoryState::default(),
            gossip: GossipState::default(),
            torghast: TorghastState::default(),
            titles: Vec::new(),
            title_display_formats: HashMap::new(),
            current_title: -1,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            runes: Default::default(),
            shapeshift_forms: if cfg!(feature = "client-wowforever") {
                Vec::new()
            } else {
                default_paladin_aura_forms()
            },
            shapeshift_cooldowns: ::std::collections::HashMap::new(),
            pet_actions: vec![PetActionSlot::default(); 10],
            glyph: GlyphState::default(),
            currency_info: super::globals::currency_data::seeded_currency_info_map(),
            currency_tooltip_inputs: HashMap::new(),
            wrath_currency: super::globals::real::wrath_currency::CurrencyListState::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            currency_list: crate::c_api::currency_list::CurrencyListState::default(),
            #[cfg(feature = "client-mists")]
            mists_currency_watch_overrides: HashMap::new(),
            currency_war_mode_bonus: HashMap::new(),
            currency_faction_grants: HashMap::new(),
            currency_link_buffer: String::new(),
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            currency_transfer_in_progress: false,
            mount_item_relations: HashMap::new(),
            equipment_manager: EquipmentManagerState::new(),
            maps: default_maps(),
            #[cfg(feature = "client-wowforever")]
            map_area_names: crate::c_api::c_map::default_forever_area_names(),
            map_highlights: HashMap::new(),
            map_highlight_pulses: HashMap::new(),
            pending_obliterate_item: None,
            runeforge_availability: Default::default(),
            soulbind_view: Default::default(),
            chromie_campaigns: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            contribution_collectors: Default::default(),
            vignettes: crate::c_api::vignette_info::VignetteState::default(),
            taxi_map: Default::default(),
            quest_log_selected_map_id: None,
            user_waypoint: None,
            map_display_hide_icons: HashMap::new(),
            map_world_rects: HashMap::new(),
            bounty_set_maps: HashMap::new(),
            achievements: default_achievements(),
            can_show_achievement_ui: true,
            achievement_eligibility: AchievementEligibilityInputs::default(),
            achievement_superceding: HashMap::new(),
            calendar_now: Default::default(),
            weekly_reset_schedule: Default::default(),
            date_and_time_observation: Default::default(),
            #[cfg(modern_retail_api)]
            is_day_time: false,
            calendar_displayed_month: Default::default(),
            calendar_next_club_id: None,
            calendar_club_events: Vec::new(),
            calendar_event_types: crate::c_api::c_calendar::event_types::default_event_types(),
            calendar_context_policy: Default::default(),
            calendar_opened_selection: None,
            calendar_context_selection: None,
            calendar_guild_selections: Vec::new(),
            calendar_pending_invite_event_ids: HashSet::new(),
            calendar_texture_lists: Default::default(),
            calendar_clipboard: None,
            calendar_event_indices: HashMap::new(),
            calendar_day_events: HashMap::new(),
            achievement_guild_rep: ::std::collections::HashMap::new(),
            achievement_statistics: ::std::collections::HashMap::new(),
            achievement_comparison_unit: None,
            achievement_comparison_data: AchievementComparisonData::default(),
            guild_achievement_members: ::std::collections::HashMap::new(),
            achievement_search: AchievementSearchState::default(),
            focused_achievement: None,
            area_pois: default_area_pois(),
            #[cfg(any(feature = "retail-12-0-7", feature = "retail-12-1-0"))]
            quest_hub_dragonriding_races: ::std::collections::HashMap::new(),
            bnet_friends: default_bnet_friends(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            bnet_selected_friend_index: None,
            #[cfg(modern_retail_api)]
            player_bnet_info: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            player_bnet_account_present: false,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            bnet_connection: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            bnet_account_features: Default::default(),
            bnet_friend_invites: Vec::new(),
            #[cfg(feature = "client-retail")]
            bnet_outgoing_friend_requests: Vec::new(),
            bnet_appear_offline: false,
            #[cfg(feature = "bnet-chat")]
            bnet_custom_message: String::new(),
            social_friends: default_social_friends(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            friend_list_manager_available: true,
            #[cfg(any(
                feature = "client-retail",
                feature = "client-wowforever",
                feature = "client-wrath"
            ))]
            social_ignores: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            social_ignored_guids: HashSet::new(),
            #[cfg(any(modern_retail_api, feature = "client-wrath"))]
            bnet_blocked_entries: Vec::new(),
            #[cfg(any(
                feature = "client-retail",
                feature = "client-wowforever",
                feature = "client-wrath"
            ))]
            selected_social_ignore: None,
            #[cfg(any(
                feature = "client-retail",
                feature = "client-wowforever",
                feature = "client-wrath"
            ))]
            selected_social_friend: None,
            #[cfg(any(modern_retail_api, feature = "client-wrath"))]
            selected_bnet_block: None,
            social_restrictions: SocialRestrictionsState::default(),
            #[cfg(feature = "cinematic-summary")]
            cinematic_summaries: HashMap::new(),
            #[cfg(feature = "cinematic-summary")]
            current_cinematic_id: 0,
            restricted_actions,
            restricted_actions_natural: [false; 6],
            restriction_chat_client_flag: false,
            restriction_map_matches: false,
            restricted_actions_dispatching: false,
            #[cfg(feature = "client-wrath")]
            selected_friend_guid: None,
            auction_browse_results: default_auction_browse_results(),
            auction_replicate_items: default_auction_replicate_items(),
            auction_owned: Vec::new(),
            auction_posted_items: HashMap::new(),
            auction_bids: Vec::new(),
            auction_item_searches: ::std::collections::HashMap::new(),
            auction_commodity_searches: ::std::collections::HashMap::new(),
            auction_sell_search_results: ::std::collections::HashMap::new(),
            auction_last_browse_query: None,
            auction_queued_browse_query: None,
            auction_favorites: HashSet::new(),
            auction_sell_quote: None,
            auction_sell_item: None,
            legacy_auction: LegacyAuctionState::default(),
            selected_auction_list: 0,
            selected_auction_bidder: 0,
            selected_auction_owner: 0,
            auction_index: ::std::collections::HashMap::new(),
            commodity_purchase_quote: None,
            auction_commodity_reply_queued: false,
            auction_item_purchase_replies: Vec::new(),
            auction_throttle_ready: true,
            auction_should_auto_populate_price: true,
            wow_token: WowTokenState::default(),
            mythic_plus: MythicPlusState::default(),
            player_expansion_level: crate::client_profile::ACTIVE.current_expansion_level(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            character_creation: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            character_customizations: None,
            name_reservation_feature_status: 0,
            character_create_name_validation: HashMap::new(),
            #[cfg(feature = "client-ptr")]
            ptr_character_creation: Default::default(),
            character_create_starting_zone_choices: Default::default(),
            character_create_facing_radians: 0.0,
            character_create_beginner_mode: false,
            character_create_blocked_races: Default::default(),
            character_create_class_requirements: Default::default(),
            character_create_allied_race_requirements: Default::default(),
            character_create_selected_race_id: 1,
            character_create_selected_class_id: 1,
            character_create_reset: crate::c_api::c_character_creation::CreationResetInput::offline_fixture(),
            character_create_racial_abilities: Default::default(),
            character_create_selected_sex: 0,
            character_create_type: 0,
            character_create_timerunning_season: None,
            character_create_valid_races: Default::default(),
            character_create_background_model: 0,
            character_create_model_alpha: 0.0,
            character_create_templates: Vec::new(),
            character_create_using_template: false,
            character_create_forcing_template: false,
            character_create_new_player_restricted: false,
            character_create_trial_account_restricted: false,
            character_create_altered_form_races: ::std::collections::HashSet::new(),
            character_create_viewing_altered_form: false,
            character_create_blur_enabled: false,
            // PTR initial zero is INFERRED (R83); existing RF policy is unchanged.
            character_create_camera_zoom: 0,
            character_create_camera_zoom_is_custom: false,
            character_create_default_facing_by_race_sex: ::std::collections::HashMap::new(),
            #[cfg(feature = "client-wowforever")]
            login_subregions: Default::default(),
            #[cfg(feature = "client-wowforever")]
            available_super_district_ids: Vec::new(),
            super_district_info_by_id: ::std::collections::HashMap::new(),
            selected_super_district_id: 0,
            character_services: CharacterServicesState::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            class_trial: crate::c_api::c_class_trial::ClassTrialState::default(),
            shared_character_services:
                crate::c_api::c_shared_character_services::SharedCharacterServicesState::default(),
            trial_boost_level:
                crate::c_api::c_character_creation_trial_boost::TrialBoostLevelState::default(),
            scenario: ScenarioState::default(),
            scenario_presentation: Default::default(),
            death_recaps: Vec::new(),
            self_resurrect_options: Vec::new(),
            resurrection_blocked: false,
            // Cached FrameXMLBase/Constants.lua: MAX_TOTEMS = 4.
            totem_slots: vec![None; 4],
            totem_cannot_dismiss: BTreeSet::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            death_release: Default::default(),
            #[cfg(any(
                feature = "client-retail",
                feature = "client-wowforever",
                feature = "client-wrath"
            ))]
            player_actions: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            pending_guild_invite: None,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            guild_achievements_enabled: true,
            #[cfg(any(
                feature = "client-retail",
                feature = "client-ptr",
                feature = "client-wowforever",
                feature = "client-mists"
            ))]
            pvp_match: Default::default(),
            #[cfg(any(
                feature = "client-retail",
                feature = "client-ptr",
                feature = "client-wowforever",
                feature = "client-mists"
            ))]
            scoreboard: Default::default(),
            #[cfg(feature = "client-wowforever")]
            pending_talent_wipe: None,
            #[cfg(feature = "vehicle-seats")]
            vehicle_seats: Default::default(),
            chat_bubbles: Vec::new(),
            summon_request: SummonRequestState::default(),
            #[cfg(not(feature = "client-wowforever"))]
            player_map_position: (0.5, 0.5),
            #[cfg(feature = "client-wowforever")]
            player_world_position: crate::c_api::c_map::PlayerWorldPosition::from_map_position(
                crate::c_api::c_map::DEFAULT_PLAYER_MAP_ID, (0.5, 0.5),
            ).expect("Forever initial map has a world assignment"),
            factions: Vec::new(),
            selected_faction_index: 0,
            watched_faction_index: 0,
            #[cfg(feature = "client-mists")]
            last_watched_reputation_slot_request: None,
            battlefield_vehicles: ::std::collections::HashMap::new(),
            pvp_match_observations: Default::default(),
            max_battlefield_id: 3,
            battlefield_queue: BattlefieldQueue::default(),
            battlefield_minimap_visible: false,
            chat_channels: Vec::new(),
            pending_chat_channel_invites: HashSet::new(),
            #[cfg(local_channel_api)]
            selected_display_channel: None,
            #[cfg(local_channel_api)]
            chat_display_headers: Vec::new(),
            macros: Vec::new(),
            macro_icons: MacroIconInputs::default(),
            macro_run: Default::default(),
            chat_windows: crate::lua_api::globals::chat_window_verbs::initial_windows(),
            chat_reserved_windows: 0,
            chat_type_colors: ::std::collections::HashMap::new(),
            chat_type_class_colors: ::std::collections::HashSet::new(),
            pending_duel: None,
            pending_resurrect: None,
            corpse_available: false,
            corpse_map_positions: HashMap::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            death_release_positions: HashMap::new(),
            active_trade: None,
            #[cfg(any(
                feature = "client-retail",
                feature = "client-ptr",
                feature = "client-wowforever",
                feature = "client-wrath"
            ))]
            pickup_trade_money_restricted: false,
            #[cfg(any(
                feature = "client-retail",
                feature = "client-ptr",
                feature = "client-wowforever"
            ))]
            secure_transfer: None,
            open_panels: ::std::collections::HashSet::new(),
            is_party_lfg: false,
            party_lfg_slot: None,
            #[cfg(feature = "client-ptr")]
            ptr_party_lfg_backfill_allowed: false,
            #[cfg(feature = "client-ptr")]
            ptr_character_newly_boosted: false,
            #[cfg(feature = "client-ptr")]
            ptr_current_arena_season: 0,
            #[cfg(feature = "client-ptr")]
            ptr_display_raid_roles_in_social_frame: false,
            #[cfg(feature = "client-retail")]
            lfg_backfill_dungeon_rows: Default::default(),
            #[cfg(feature = "client-retail")]
            party_lfg_observations: Default::default(),
            everyone_assistant: false,
            #[cfg(any(feature = "retail-12-0-7", feature = "client-wrath"))]
            party_assistants: HashSet::new(),
            #[cfg(feature = "retail-12-0-7")]
            party_assistant_exclusions: HashSet::new(),
            #[cfg(feature = "retail-12-0-7")]
            party_operations_restricted: false,
            #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
            party_category_guids: HashMap::new(),
            #[cfg(feature = "client-retail")]
            party_category_unit_flags: HashMap::new(),
            #[cfg(feature = "retail-12-0-7")]
            solo_follower_dungeon: false,
            #[cfg(feature = "retail-12-0-7")]
            solo_group_category: None,
            #[cfg(feature = "retail-12-0-7")]
            solo_group_guid: None,
            #[cfg(feature = "retail-12-0-7")]
            solo_group_last: None,
            #[cfg(feature = "unit-role-assignment")]
            unit_roles: HashMap::new(),
            #[cfg(any(
                feature = "client-retail",
                feature = "client-wowforever",
                feature = "client-wrath"
            ))]
            raid_assignments: Default::default(),
            party_leader_index: None,
            player_raid_subgroup: None,
            ready_check: ReadyCheckState::default(),
            voice_chat: VoiceChatState::default(),
            #[cfg(feature = "client-retail")]
            voice_active_guids: Default::default(),
            #[cfg(feature = "client-wrath")]
            legacy_unit_voice: HashMap::new(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            voice_channels: Vec::new(),
            #[cfg(feature = "lfg-endgame-edit-policy")]
            lfg_endgame_policy: Default::default(),
            arena_opponents: HashMap::new(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            arena_crowd_control: HashMap::new(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            arena_crowd_control_spells: HashMap::new(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            hidden_spell_item_enchantments: std::collections::HashSet::new(),
            #[cfg(feature = "bnet-presence")]
            bnet_presence: Default::default(),
            #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
            voice_chat_speak_requests: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            tts_language_proficiency: Default::default(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            combat_audio_speak_requests: Vec::new(),
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            next_combat_audio_utterance_id: 1,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            pending_combat_audio_utterance_ids: Default::default(),
            voice_chat_speak_stop_count: 0,
            achievement_telemetry: Vec::new(),
            item_search_text: String::new(),
            container_preferences: Default::default(),
            social_contract_accepted: true,
            spell_activation_overlays: ::std::collections::HashSet::new(),
            challenge_completion: Default::default(),
            keystone: Default::default(),
            challenge_run: Default::default(),
            manual_clock: None,
            wrath_spell_slots: Default::default(),
            wrath_spell_selection: (None, None),
            known_spells: ::std::collections::HashSet::new(),
            harmful_spells: ::std::collections::HashSet::new(),
            helpful_spells: ::std::collections::HashSet::new(),
            pet_spells: ::std::collections::HashSet::new(),
            pvp_last_honor_gain: 0,
            item_dressability: HashMap::new(),
            item_families: HashMap::new(),
            item_children: crate::c_api::item_spell::item_child::default_child_equipment(),
            item_spec_records: HashMap::new(),
            item_set_names: HashMap::new(),
            item_use_eligibility: HashMap::new(),
            item_use_power_bar_id: None,
            pending_item_use: None,
            item_confirmations: Default::default(),
            limited_currency_items: Default::default(),
            item_reward_classifications: Default::default(),
            equippable_items: ::std::collections::HashSet::new(),
            consumable_items: ::std::collections::HashSet::new(),
            current_item_ids: ::std::collections::HashSet::new(),
            can_replace_guild_master: false,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            guild_roster_last_request: None,
            #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
            guild_news_last_request: None,
            auto_decline_guild_invites: false,
            // INFERRED simulator initial preference, not a native default.
            auto_decline_neighborhood_invites: false,
            #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
            dye_colors: Default::default(),
            guild_roster_show_offline: true,
            menu_open: false,
            xp_disabled: false,
            can_teleport: true,
            has_hearthstone: true,
            message_log: Vec::new(),
            keybindings: Keybindings::default(),
            debug_borders: false,
            debug_anchors: false,
            simulator_exit_requested: false,
            pending_window_mode: None,
        }
    }};
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
pub use crate::c_api::c_pvp::{PvpBrawlInfo, SpecialEventBrawlInfo};
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub use crate::c_api::c_transmog_collection::AppearanceSourceInfo;
#[cfg(any(
    feature = "retail-12-0-0",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
pub use crate::c_api::c_transmog_outfit_info::ViewedOutfitSlotInfo;

// Re-export game data types so existing `crate::lua_api::state::X` imports keep working.
pub use super::game_data::SpellCooldownState;
pub use super::game_data::{AuraIcon, AuraInfo};
pub use super::game_data::{
    CLASS_LABELS, CastTargetSnapshot, CastingState, EmpowerTiming, PartyMember, RACE_DATA,
    ROT_DAMAGE_LEVELS, SubgroupMemberRecord, SubgroupOwnerRoster, XP_LEVELS, tick_party_health,
};
use super::game_data::{
    default_action_bars, default_allied_races, default_major_faction_renown_levels,
    default_major_factions, default_model_scenes, default_party, default_player_buffs,
};
pub use super::state_types::{
    AchievementComparisonData, AchievementEligibilityCriterion, AchievementEligibilityInputs,
    AchievementEligibilityNode, AchievementEligibilityOperation, AchievementGuildRep,
    AchievementInfo, AchievementSearchState, AchievementStatistic, AddonEnableSnapshot, AddonInfo,
    AddonPerformanceMessageKey, AddonRuntimeMetrics, AppFrameMetrics, AreaPoiInfo,
    AuctionBrowseResult, AuctionItemClassFilter, AuctionReplicateItem, AuctionRowInfo,
    AuctionSellQuote, AuctionSellQuoteKind, AuctionSortSpec, AzeriteEssenceInfo,
    AzeriteEssenceMilestoneInfo, AzeriteEssenceState, BarberShopAlternateFormRace,
    BarberShopCategory, BarberShopCharacterData, BarberShopOption, BarberShopState, BidAuction,
    BnetBlockedEntry, BnetFriend, BnetFriendInvite, BnetGameAccount, BrowseQuery,
    CharacterNameSeparator, ChatBubble, CollectionAction, CommodityPurchaseQuote,
    CommoditySearchResultInfo, CommoditySearchResults, CraftingState, CurrencyInfo, CursorInfo,
    CursorItemOrigin, DeathRecapEntry, DeathRecapEventInfo, EquipmentManagerState, EquipmentSet,
    EquippedItem, GreatVaultActivity, GreatVaultActivityReward, GroupMemberCountsMember,
    GroupMemberCountsState, GuildBankRankPermissions, GuildBankTab, GuildMember, GuildNewsRow,
    GuildRank, HeirloomData, ItemSearchKey, ItemSearchResultInfo, ItemSearchResults,
    KillingBlowInfo, LegacyAuctionCategory, LegacyAuctionQuery, LegacyAuctionSort,
    LegacyAuctionState, LfdDungeonInfo, LfgActivityGroupInfo, LfgActivityInfo, LfgAdvancedFilter,
    LfgApplication, LfgBootProposal, LfgCategoryInfo, LfgRoleSelection, LfgTooltipReward,
    LfgTooltipRewardGroup, LoadDiagnosticAttribution, LoadDiagnostics, LootHistoryState,
    LootRollEligibility, LootRollInfo, LootRollTexture, LootSlot, LuaErrorRecord, MacroInfo,
    MapChildRect, MapData, MapRect, MirrorTimer, MissingRequirement, MissingRequirementKind,
    MovementState, MythicPlusAffix, MythicPlusLastWeeklyChest, MythicPlusRatingMapSummary,
    MythicPlusRatingSummary, MythicPlusRun, MythicPlusState, MythicPlusWeeklyBest, NilSymbolAccess,
    NilSymbolEnvironment, NilSymbolObservation, NilSymbolObservationKind, OwnedAuction,
    OwnedKeystone, PendingTimer, PetJournalOwnedFlags, PlayerChoiceInfo,
    PlayerChoiceOptionButtonInfo, PlayerChoiceOptionInfo, PlayerChoiceOptionRewardInfo,
    PlayerChoiceRewardCurrencyInfo, PlayerChoiceRewardItemInfo, PlayerChoiceRewardReputationInfo,
    PlayerChoiceState, PlayerState, PlayerXpState, ProvingGroundsWave, PvpHonorState,
    SEEDED_LOCAL_CHARACTER_GUID, SEEDED_LOCAL_CHARACTER_NAME, SavedInstanceEncounter,
    SavedInstanceRow, SavedWorldBoss, ScenarioMapIcon, ScenarioMapPois, ScenarioState,
    ScenarioStep, SecondaryPowerState, SocialFriend, SocialRestrictionsState, SummonRequestState,
    TokenAuctionInfo, ToyData, WorldState, WowTokenState,
};
#[cfg(feature = "explicit-stat-inputs")]
pub use super::state_types::{EffectiveAttackPower, PowerRegen, WeaponAttackPower};
pub use super::tracked_recipes::TrackedRecipes;
pub use sim_input::TargetInfo;
#[cfg(feature = "client-retail")]
pub use sim_input::{NearestTargetUnit, NearestTargetWorld};
pub use sim_inventory::{AppliedTransmog, BagItem};

// Per-frame side-table state (quest blobs, UnitPositionFrame, etc.)
// lives in `frame_substates.rs`; re-exported for existing
// `crate::lua_api::state::X` call sites.
pub use super::frame_substates::{
    FogOfWarFrameState, PendingPlayerReport, QuestBlobState, UnitPositionFrameState,
    UnitPositionPlayerPingTexture, UnitPositionUnit,
};
pub(crate) mod classic_bag_layout;
mod cursor_tooltips;
mod defaults;
#[cfg(feature = "client-wowforever")]
pub(crate) mod forever_stances;
mod inventory;
mod shipped_scenario;
mod sim_state;
mod support_types;
mod ui_reload;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub use super::state_types::CraftingOrderMail;
pub use super::state_types::{
    FriendOfFriend, GuildRecipeMember, LfgLocaleProvider, MountDisplayRow, MountLinkAppearance,
    RetailMountLinkInputs, RewardPack,
};
pub use crate::c_api::c_click_bindings::ClickBindingInfo;
use defaults::*;
pub(crate) use sim_state::RegisteredLoadWith;
pub use sim_state::SimState;
pub use support_types::*;

// Small admin-facing state structs (NetStats, ModifierKeys,
// PetBattleState, LfgListCounts,
// Keybindings) live in `sim_substates.rs`; re-exported here so existing
// `crate::lua_api::state::X` call sites keep working.
#[cfg(feature = "client-wrath")]
pub use super::sim_substates::WrathQuestRow;
pub use super::sim_substates::{
    ArchaeologyArtifact, ArchaeologyRace, ArchaeologyState, ArrowCalloutInfo, ArrowCalloutState,
    ArtifactAppearanceInfo, ArtifactAppearanceSetInfo, ArtifactArtInfo, ArtifactPowerInfo,
    BattlefieldQueue, BattlefieldStatus, ChatChannel, ChatWindow, ColorRgb, FactionEntry,
    GameClock, GardenwealdState, GossipOption, GossipQuestRow, GossipState, Keybindings,
    LfgListCounts, LootMethodState, MessageLogEntry, MetaPowerEntry, ModifierKeys, MouseButtons,
    NetStats, PetBattlePet, PetBattleState, PetOrder, PetState, QuestBounty, QuestLogEntry,
    QuestLogState, QuestRewardCurrency, QuestRewardItem, QuestRewardSpell, RelicSlotInfo,
    SelectedArtifact, TorghastState, TradeState, ViewedArtifactState, VoiceChannel, VoiceChatState,
    VoiceMember, WowLabsAreaInfo, WowLabsCircleInfo, WowLabsDataManagerState,
    WowLabsMatchmakingState, WowLabsPartyInvite, WowLabsPartyMember, WowLabsPoint, WowLabsState,
};

pub use sim_game_rules::{GameRuleKey, GameRuleValue, GameRulesState};

#[derive(Default)]
struct EmptyStateCollections {
    console_output: Vec<String>,
    timers: VecDeque<PendingTimer>,
    addons: Vec<AddonInfo>,
    lua_errors: Vec<String>,
    lua_error_records: Vec<LuaErrorRecord>,
    lua_error_counts: HashMap<String, usize>,
    nil_symbol_accesses: Vec<NilSymbolAccess>,
    tooltips: HashMap<u64, TooltipData>,
    blocked_auras_by_unit: HashMap<String, HashSet<i32>>,
    quest_blobs: HashMap<u64, QuestBlobState>,
    fog_of_war_frames: HashMap<u64, FogOfWarFrameState>,
    unit_position_frames: HashMap<u64, UnitPositionFrameState>,
    pending_player_reports: HashMap<i64, PendingPlayerReport>,
    account_store_category_items: HashMap<i64, Vec<i64>>,
    account_store_currency_for_store: HashMap<i64, i64>,
    account_store_currency_info: HashMap<i64, AccountStoreCurrencyInfo>,
    account_store_storefront_state: HashMap<i64, i64>,
    account_store_categories: HashMap<i64, AccountStoreCategoryInfo>,
    account_store_items: HashMap<i64, AccountStoreItemInfo>,
    message_frames: HashMap<u64, MessageFrameData>,
    animation_groups: HashMap<u64, AnimGroupState>,
    active_animation_groups: HashSet<u64>,
    anim_sync_times: HashMap<String, std::time::Duration>,
    anim_frame_to_group: HashMap<u64, u64>,
    anim_frame_to_anim: HashMap<u64, (u64, usize)>,
    on_update_frames: HashSet<u64>,
    pending_hit_grid_changes: Vec<(u64, bool)>,
    pending_texture_preloads: BTreeSet<String>,
    action_bars: HashMap<u32, u32>,
    action_outfits: HashMap<u32, i64>,
    action_macros: HashMap<u32, u32>,
    equipped_gear_outfit_action_slots: HashSet<u32>,
    addon_base_paths: Vec<PathBuf>,
    spell_cooldowns: HashMap<u32, SpellCooldownState>,
    action_ui_buttons: Vec<(u64, u32)>,
    secure_attribute_drivers: HashMap<u64, HashMap<String, String>>,
    party_members: Vec<PartyMember>,
    bag_items: HashMap<(i32, i32), BagItem>,
    tracked_recipes: TrackedRecipes,
    tutorial_flags: HashSet<u32>,
}

impl EmptyStateCollections {
    fn new() -> Self {
        let mut c = Self::empty();
        c.bag_items = default_backpack_items();
        c
    }
    fn empty() -> Self {
        Self::default()
    }
}

struct EmptyRuntimeState {
    focused_frame_id: Option<u64>,
    visible_on_update_cache: Option<Vec<u64>>,
    strata_buckets: Option<Vec<Vec<u64>>>,
    suppress_runtime_on_load_depth: u32,
    defer_xml_frame_anchors: bool,
    mouse_position: Option<(f32, f32)>,
    hovered_frame: Option<u64>,
    active_drag_frame: Option<u64>,
    active_slider_thumb_drag_frame: Option<u64>,
    mouse_buttons: MouseButtons,
    next_report_token: i64,
    party_group_active: bool,
    current_target: Option<TargetInfo>,
    current_focus: Option<TargetInfo>,
    sound_manager: Option<SoundManager>,
    #[cfg(classic_client_api)]
    mists_combat_audio_alert_state_gate: bool,
    last_sound_kit_requested: Option<u32>,
    last_sound_file_requested: Option<String>,
    last_stopped_sound_handle: Option<u32>,
    last_launched_url: Option<String>,
    highlighted_map_scene_character_guid: Option<String>,
    casting: Option<CastingState>,
    channeling: Option<CastingState>,
    gcd: Option<(f64, f64)>,
    cursor_item: Option<CursorInfo>,
    loading_addon_index: Option<u16>,
    loading_addon_stack: Vec<u16>,
    loading_addon_secure_env: Option<bool>,
    executing_addon_index: Option<u16>,
    xml_load_addon_depth: u32,
    loading_forbidden: bool,
    loading_full_lockdown: bool,
    loading_scoped_script_env: Option<rilua::Val>,
    loading_add_to_secure_env: bool,
    loading_hide_from_global_env: bool,
    loading_use_forbidden_object_table: bool,
    loading_allow_untainted_creation: bool,
    next_anim_group_id: u64,
    next_cast_id: u32,
    screen_width: f32,
    screen_height: f32,
    screen_kind: ScreenKind,
    is_logged_in: bool,
    screen_first_display_state: u8,
    account_save_enabled: bool,
    account_save_in_progress: bool,
    account_locked_post_save: bool,
    last_account_store_purchase_request: Option<i64>,
    account_store_begin_purchase_succeeds: bool,
    last_account_store_refund_request: Option<i64>,
    account_store_refund_succeeds: bool,
    last_account_store_storefront_info_request: Option<i64>,
    fps: f32,
    rot_damage_level: usize,
    start_time: Instant,
}

macro_rules! build_empty_runtime_state {
    (
        start_time: $start_time:expr,
        next_report_token: $next_report_token:expr,
        next_anim_group_id: $next_anim_group_id:expr,
        next_cast_id: $next_cast_id:expr,
        screen_width: $screen_width:expr,
        screen_height: $screen_height:expr
    ) => {
        EmptyRuntimeState {
            focused_frame_id: None,
            visible_on_update_cache: None,
            strata_buckets: None,
            suppress_runtime_on_load_depth: 0,
            defer_xml_frame_anchors: false,
            mouse_position: None,
            hovered_frame: None,
            active_drag_frame: None,
            active_slider_thumb_drag_frame: None,
            mouse_buttons: MouseButtons::default(),
            next_report_token: $next_report_token,
            party_group_active: false,
            current_target: None,
            current_focus: None,
            sound_manager: None,
            #[cfg(classic_client_api)]
            mists_combat_audio_alert_state_gate: true,
            last_sound_kit_requested: None,
            last_sound_file_requested: None,
            last_stopped_sound_handle: None,
            last_launched_url: None,
            highlighted_map_scene_character_guid: None,
            casting: None,
            channeling: None,
            gcd: None,
            cursor_item: None,
            loading_addon_index: None,
            loading_addon_stack: Vec::new(),
            loading_addon_secure_env: None,
            executing_addon_index: None,
            xml_load_addon_depth: 0,
            loading_forbidden: false,
            loading_full_lockdown: false,
            loading_scoped_script_env: None,
            loading_add_to_secure_env: false,
            loading_hide_from_global_env: false,
            loading_use_forbidden_object_table: false,
            loading_allow_untainted_creation: false,
            next_anim_group_id: $next_anim_group_id,
            next_cast_id: $next_cast_id,
            screen_width: $screen_width,
            screen_height: $screen_height,
            screen_kind: ScreenKind::Game,
            is_logged_in: false,
            screen_first_display_state: 0,
            account_save_enabled: false,
            account_save_in_progress: false,
            account_locked_post_save: false,
            last_account_store_purchase_request: None,
            account_store_begin_purchase_succeeds: true,
            last_account_store_refund_request: None,
            account_store_refund_succeeds: true,
            last_account_store_storefront_info_request: None,
            fps: 0.0,
            rot_damage_level: 0,
            start_time: $start_time,
        }
    };
}

const INITIAL_REPORT_TOKEN: i64 = 1;
const INITIAL_ANIM_GROUP_ID: u64 = 1;
const INITIAL_CAST_ID: u32 = 1;
const DEFAULT_SCREEN_WIDTH: f32 = 1024.0;
const DEFAULT_SCREEN_HEIGHT: f32 = 768.0;

fn default_paladin_aura_forms() -> Vec<ShapeshiftForm> {
    const PALADIN_AURA_FORMS: &[(u32, &str)] = &[
        (465, "Devotion Aura"),
        (32223, "Crusader Aura"),
        (183435, "Retribution Aura"),
    ];

    PALADIN_AURA_FORMS
        .iter()
        .map(|(spell_id, fallback_name)| ShapeshiftForm {
            name: spell_name_or_fallback(*spell_id, fallback_name).to_string(),
            texture: spell_texture_path(*spell_id),
            spell_id: *spell_id,
            is_active: false,
            is_castable: true,
        })
        .collect()
}

#[cfg(feature = "client-retail")]
const TRAVEL_FORM: u32 = 783;

#[cfg(feature = "client-retail")]
fn retail_class_forms(class_id: i32) -> Vec<ShapeshiftForm> {
    // INFERRED scenario membership and order. Spell IDs and icons are catalog data.
    let spells: &[u32] = match class_id {
        1 => &[386164, 386208, 386196],
        2 => return default_paladin_aura_forms(),
        4 => &[1784],
        11 => &[768, 5487, TRAVEL_FORM],
        _ => &[],
    };
    spells
        .iter()
        .copied()
        .filter_map(retail_class_form)
        .collect()
}

#[cfg(feature = "client-retail")]
fn retail_class_form(spell_id: u32) -> Option<ShapeshiftForm> {
    // The spellbook catalog records Travel Form's display data under its learned entry.
    const TRAVEL_FORM_LEARNED_ENTRY: u32 = 159456;
    let display_id = if spell_id == TRAVEL_FORM {
        TRAVEL_FORM_LEARNED_ENTRY
    } else {
        spell_id
    };
    let (name, _, icon) = super::globals::spellbook_data::spell_metadata(display_id)?;
    Some(ShapeshiftForm {
        name: name.to_owned(),
        texture: icon.to_string(),
        spell_id,
        is_active: false,
        is_castable: true,
    })
}

fn spell_name_or_fallback<'a>(spell_id: u32, fallback: &'a str) -> &'a str {
    crate::spells::get_spell(spell_id)
        .map(|spell| spell.name)
        .unwrap_or(fallback)
}

fn spell_texture_path(spell_id: u32) -> String {
    crate::spells::get_spell(spell_id)
        .and_then(|spell| crate::manifest_interface_data::get_texture_path(spell.icon_file_data_id))
        .unwrap_or("Interface/Icons/INV_Misc_QuestionMark")
        .to_string()
}

impl EmptyRuntimeState {
    fn new() -> Self {
        build_initialized_empty_runtime_state(Instant::now())
    }
}

fn build_initialized_empty_runtime_state(start_time: Instant) -> EmptyRuntimeState {
    build_empty_runtime_state!(
        start_time: start_time,
        next_report_token: INITIAL_REPORT_TOKEN,
        next_anim_group_id: INITIAL_ANIM_GROUP_ID,
        next_cast_id: INITIAL_CAST_ID,
        screen_width: DEFAULT_SCREEN_WIDTH,
        screen_height: DEFAULT_SCREEN_HEIGHT
    )
}

impl Default for SimState {
    fn default() -> Self {
        let (path, session) = crate::paths::default_constructor_session_wtf_path();
        let mut state = Self::with_session_wtf_path(path);
        state.cvars.retain_test_session(session);
        state
    }
}

impl SimState {
    /// The item lookup of all readers; see `ItemOverrides::item_info`.
    pub fn item_info(&self, item_id: u32) -> Option<&'static crate::items::ItemInfo> {
        self.item_overrides.item_info(item_id)
    }

    /// The icon of an item; `None` without a row or an icon.
    pub(crate) fn item_icon(&self, item_id: u32) -> Option<u32> {
        self.item_info(item_id)
            .map(|item| item.icon_file_data_id)
            .filter(|&icon| icon != 0)
    }

    /// Like `item_info`, but an `Item` row is sufficient.
    pub(crate) fn item_kind(&self, item_id: u32) -> Option<crate::items::ItemKind> {
        self.item_overrides
            .get(item_id)
            .map(crate::items::detailed_item_kind)
            .or_else(|| crate::items::item_kind(item_id))
    }

    /// Allocate the next opaque timer id for this environment.
    pub(crate) fn allocate_timer_id(&mut self) -> u64 {
        let id = self.next_timer_id;
        self.next_timer_id += 1;
        id
    }

    pub(crate) fn with_session_wtf_path(session_wtf_path: PathBuf) -> Self {
        let mut state = Self::build_empty_state(
            EmptyStateCollections::new(),
            EmptyRuntimeState::new(),
            session_wtf_path,
        );
        state.seed_default_game_state();
        state
    }

    fn seed_default_game_state(&mut self) {
        // VERIFIED (tooltip-320): Blizzard_PetCollection.lua:8 stores the
        // slot-1 unlock spell id as the digit string "119467" and feeds
        // it to GameTooltip:SetSpellByID (:754). The strict identifier
        // resolver resolves digit strings only through this alias table
        // (tooltip-spell-mount-identifiers.md), so seed the identity
        // alias on Retail. Native acceptance remains UNKNOWN.
        #[cfg(feature = "client-retail")]
        self.spell_id_aliases.insert("119467".to_string(), 119467);
        self.calendar_event_indices = crate::c_api::c_calendar::seeded_event_indices();
        self.action_bars = default_action_bars();
        self.party_members = default_party();
        self.party_group_active = false;
        self.allied_races = default_allied_races();
        self.model_scenes = default_model_scenes();
        self.major_factions = default_major_factions();
        self.major_faction_renown_levels = default_major_faction_renown_levels();
        crate::c_api::c_major_factions::legacy_track::seed_catalog(self);
        crate::lua_api::globals::keybindings::init_keybindings(self);
        self.player.name = SEEDED_LOCAL_CHARACTER_NAME.to_string();
        self.player.power = 50_000;
        self.player.power_max = 100_000;
        self.player.buffs = default_player_buffs();
        #[cfg(feature = "client-wowforever")]
        self.update_class_stances();
        self.seed_titles();
        #[cfg(feature = "client-mists")]
        {
            self.engraving =
                crate::c_api::engraving_inputs::EngravingInputs::mists_native_defaults();
        }
    }

    fn seed_titles(&mut self) {
        if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Retail {
            // R88h261 VERIFIED 70783 enUS CharTitles mask IDs and formats.
            let records = [
                (47, "%s the Explorer"),
                (98, "Ambassador %s"),
                (137, "%s the Patient"),
            ];
            self.titles.resize(137, String::new());
            for (mask, format) in records {
                self.titles[mask as usize - 1] = format.replace("%s", "").trim().to_owned();
                self.title_display_formats.insert(mask, format.to_owned());
            }
            return;
        }
        self.titles = vec![
            "the Patient".to_string(),
            "the Explorer".to_string(),
            "Champion of the Naaru".to_string(),
            "Hand of A'dal".to_string(),
            "the Argent Champion".to_string(),
        ];
    }

    fn build_empty_state(
        c: EmptyStateCollections,
        r: EmptyRuntimeState,
        session_wtf_path: PathBuf,
    ) -> Self {
        build_empty_sim_state!(c, r, session_wtf_path)
    }

    pub fn set_screen_kind(&mut self, screen_kind: ScreenKind) {
        self.screen_kind = screen_kind;
        self.glue_login.reset_connection();
        #[cfg(feature = "client-ptr")]
        {
            self.glue_login.ptr_connection =
                crate::c_api::c_login::ptr_state::PtrConnectionState::for_screen(screen_kind);
        }
        // Host policy: R88ad.8 leaves any reset of the native first-display state UNKNOWN.
        self.screen_first_display_state = 0;
        if screen_kind.is_glue() {
            self.is_logged_in = false;
        }
    }

    pub fn mark_post_event_workarounds_applied(&mut self) -> bool {
        if self.post_event_workarounds_applied {
            return false;
        }
        self.post_event_workarounds_applied = true;
        true
    }

    pub(crate) fn is_addon_loading(&self, addon_name: &str) -> bool {
        self.loading_addon_stack.iter().any(|loading_idx| {
            self.addons
                .get(*loading_idx as usize)
                .is_some_and(|addon| addon.folder_name == addon_name)
        })
    }

    pub fn set_mouse_position(&mut self, pos: Option<(f32, f32)>) {
        // INFERRED R88h117: use screen axes; first sample and re-entry reset motion.
        if let (Some((old_x, old_y)), Some((x, y))) = (self.mouse_position, pos) {
            self.mouse_delta.0 += x - old_x;
            self.mouse_delta.1 += old_y - y;
        } else {
            self.mouse_delta = (0.0, 0.0);
        }
        self.mouse_position = pos;
        let Some((mx, my)) = pos else {
            return;
        };
        cursor_tooltips::reanchor_visible_cursor_tooltips(self, mx, my);
    }

    pub fn set_active_drag_frame(&mut self, frame_id: Option<u64>) {
        self.active_drag_frame = frame_id;
    }

    pub fn set_active_slider_thumb_drag_frame(&mut self, frame_id: Option<u64>) {
        self.active_slider_thumb_drag_frame = frame_id;
    }

    pub fn set_mouse_button_down(&mut self, button: &str, down: bool) -> bool {
        self.mouse_buttons.set_down(button, down)
    }

    pub fn enqueue_texture_preloads<I>(&mut self, paths: I)
    where
        I: IntoIterator<Item = String>,
    {
        self.pending_texture_preloads.extend(paths);
    }

    pub fn drain_texture_preloads(&mut self) -> Vec<String> {
        std::mem::take(&mut self.pending_texture_preloads)
            .into_iter()
            .collect()
    }
}

#[cfg(test)]
mod tests;
