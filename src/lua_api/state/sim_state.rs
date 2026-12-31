use super::*;
use crate::class_power::{class_power_type, pool_at_rest};
use crate::client_profile::DEFAULT_MAX_PLAYER_LEVEL;
use crate::spell_power::{ENERGY_POWER_TYPE, RAGE_POWER_TYPE};
use sim_game_rules::GameRulesState;

#[derive(Clone, Debug)]
pub(crate) struct RegisteredLoadWith {
    pub addon_name: String,
    pub enabled: bool,
    pub targets: Vec<String>,
}

/// A `Box` around a domain state keeps the layout of `SimState` when that state gets a new field.
/// Without it, all code that uses `SimState` compiles again.
pub struct SimState {
    pub encounter_events: crate::c_api::c_encounter_events::EncounterEvents,
    pub unit_portraits: HashMap<String, u32>,
    pub creature_portraits: HashMap<u32, u32>,
    /// FontStrings linked to each Font object. The Lua font-object store keeps the keys alive.
    pub(crate) font_dependents: HashMap<
        rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
        std::collections::BTreeSet<u64>,
    >,
    pub click_binding_profile: Vec<ClickBindingInfo>,
    #[cfg(collections_api)]
    pub(crate) collection_observation: crate::c_api::collection_observation::CollectionObservation,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) scenario_observations: Box<crate::c_api::scenario_observations::Observations>,
    #[cfg(modern_retail_api)]
    pub(crate) gamepad_configuration_ids: Vec<crate::c_api::gamepad_configuration::ConfigId>,
    #[cfg(modern_retail_api)]
    pub(crate) gamepad_runtime: crate::c_api::gamepad_runtime::GamepadRuntime,
    #[cfg(any(modern_retail_api, classic_client_api))]
    pub(crate) unit_observations:
        crate::lua_api::globals::real::unit_observations::UnitObservations,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) unit_power_bars: crate::lua_api::globals::real::unit_power_bars::PowerBars,
    pub(crate) legacy_sound_drivers: crate::lua_api::globals::real::sound_drivers::SoundDrivers,
    pub(crate) guild_bank_logs: crate::lua_api::globals::real::guild_bank_logs::GuildBankLogs,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) global_observations:
        Box<crate::lua_api::globals::real::global_observations::GlobalObservations>,
    /// VERIFIED R88ap.1: zero initially and after CinematicFinished.
    #[cfg(feature = "cinematic-summary")]
    pub current_cinematic_id: u32,
    /// INFERRED simulator source for Movie DB2 rows/summary refs (R88ap.1).
    /// Missing key = no row; None = no summary ref. No native data is fabricated.
    #[cfg(feature = "cinematic-summary")]
    pub cinematic_summaries: HashMap<u32, Option<String>>,
    /// INFERRED host input for the talking-head consumers of Retail and Forever; native fields remain UNKNOWN.
    #[cfg(modern_retail_api)]
    pub talking_head: crate::c_api::c_talking_head::TalkingHeadState,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) scripted_animation_effects:
        Option<Vec<crate::c_api::scripted_animations::ScriptedAnimationEffect>>,
    /// INFERRED: active specialization system of Forever, Era and Anniversary; TalentTab by default.
    #[cfg(any(feature = "client-wowforever", vanilla_client_api))]
    pub specialization_system: u32,
    /// INFERRED receipt records supplied through behavioral notification consumers (R88fm).
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) behavioral_messaging_receipts:
        Vec<crate::c_api::c_behavioral_messaging::BehavioralMessagingReceipt>,
    /// INFERRED host-supplied warning records; native behavior is pending R88du.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) configuration_warnings:
        Vec<crate::lua_api::globals::real::configuration_warnings::ConfigurationWarning>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) system_requirements_checked: bool,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) active_event_continent_name: Option<String>,
    /// INFERRED (R88ft (native evidence pending)): per-account script permission, session-only here.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) dangerous_scripts_allowed: bool,
    /// INFERRED (R88fs (native evidence pending)): host-supplied beta script policy.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) scripts_disallowed_for_beta: bool,
    /// INFERRED (R88fd; native evidence pending): host-supplied kiosk session.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) kiosk_session: crate::c_api::kiosk::KioskSession,
    pub ranged_slot: crate::c_api::ranged_slot::RangedSlotState,
    pub(crate) reincarnation: crate::c_api::reincarnation::ReincarnationState,
    /// Explicit empty-default R88q host inputs; no automatic server records.
    pub store_glue: Box<crate::c_api::store_glue_model::StoreGlueState>,
    pub hyperlink_tooltip: crate::c_api::c_tooltip_info_hyperlink::inputs::HyperlinkTooltipInputs,
    /// INFERRED host input for the opaque crafting-UI helper; not player state.
    pub trade_skill_crafting_ui_inputs:
        crate::c_api::c_trade_skill_crafting_ui::TradeSkillCraftingUiInputs,
    /// Host-supplied Black Market listings; native semantics are pending R88em.
    #[cfg(black_market_api)]
    pub(crate) black_market: Box<crate::c_api::c_black_market::BlackMarketState>,
    /// Host-supplied rows and selection for Retail/Forever class trainer consumers.
    pub trainer: crate::c_api::trainer_service::TrainerState,
    /// Selected loot specialization; zero follows the active specialization.
    pub loot_specialization: u32,
    pub(crate) loot_spec_window: Option<(std::time::Instant, u8)>,
    pub(crate) pending_loot_specs: Vec<i64>,
    pub world_loot_objects: crate::c_api::world_loot_object::WorldLootObjects,
    pub wrath_relic_slot: crate::lua_api::globals::real::wrath_relic_slot::RelicSlotState,
    pub plain_global_inputs: crate::lua_api::globals::real::publication_12_0_0::PlainGlobalInputs,
    /// Frames that `GetClickFrame` found, by name.
    pub(crate) click_frames: HashMap<String, u64>,
    pub(crate) private_aura_anchors: crate::c_api::private_aura_anchors::PrivateAuraAnchors,
    pub private_aura_data: crate::c_api::private_aura_data::PrivateAuraData,
    /// Explicit pending records only; empty default and lifecycle are simulator policy.
    pub(crate) pending_spell_confirmation_prompts: HashMap<
        u64,
        crate::lua_api::globals::real::spell_confirmation_prompts::SpellConfirmationPrompt,
    >,
    /// The journal instance and encounter of a bonus roll spell. The host supplies them.
    #[cfg(modern_retail_api)]
    pub(crate) spell_journal_info: HashMap<i32, (i32, i32)>,
    #[cfg(feature = "nameplate-hit-test-insets")]
    pub(crate) nameplate_hit_test_insets: crate::c_api::c_nameplate_manager::NamePlateHitTestInsets,
    pub(crate) input_interface_style: sim_input::InputInterfaceStyle,
    #[cfg(feature = "client-wowforever")]
    pub(crate) swing_range: crate::c_api::c_swing_timer::SwingRangeState,
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    pub(crate) gamepad_cursor_control_enabled: bool,
    pub(crate) edit_mode_cache: sim_edit_mode::EditModeCacheState,
    /// Set only in a session that saves Edit Mode changes.
    pub(crate) edit_mode_store: Option<crate::edit_mode_store::EditModeStore>,
    /// `cached_clock_ms` of the last mouse move or button; None before the first one.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub last_mouse_input_timestamp: Option<u32>,
    /// VERIFIED-neutral host seam for the last gamepad input timestamp; None maps to native zero.
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    pub last_gamepad_input_timestamp: Option<u32>,
    /// INFERRED supplied host adapters; names and classifications are scenario inputs.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub gx_adapter_info: Vec<crate::c_api::video_window::GxAdapterInfoDetails>,
    /// INFERRED host byte projection, independent of CVars and GPU detection.
    pub video_capability_bytes: Box<crate::c_api::video_capabilities::VideoCapabilityBytes>,
    /// Stored `Get/SetCurrentGraphicsSetting` value (0 = normal, 1 = raid).
    #[cfg(modern_retail_api)]
    pub(crate) current_graphics_setting: i32,
    /// UNKNOWN live protocol values. INFERRED (simulator mapping): None means
    /// no host pair is supplied.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub performance_bar_protocol_types:
        Option<crate::c_api::performance_bar::PerformanceProtocolTypes>,
    /// Explicit mapped-stick input; None means no configured snapshot, not device absence.
    #[cfg(modern_retail_api)]
    pub gamepad_mapped_sticks: Option<crate::c_api::c_game_pad::MappedStickSnapshot>,
    /// Independent free-look-hover policy; false default is a simulator guess.
    #[cfg(ptr_forever_api)]
    pub(crate) gamepad_allow_hover_events_with_free_look: bool,
    /// Explicit Wrath RAF link snapshot, keyed by represented unit GUID.
    #[cfg(feature = "client-wrath")]
    pub refer_a_friend_linked_guids: HashSet<String>,
    pub summon_friend_cooldown: crate::c_api::c_recruit_a_friend::SummonFriendCooldown,
    pub raf_versions: Vec<crate::c_api::c_recruit_a_friend::RafVersionInfo>,
    pub(crate) raf_service: crate::c_api::c_recruit_a_friend::RafService,
    pub(crate) raf_linked_guids: std::collections::HashSet<String>,
    /// Supplied recruit WoW account GUIDs, independent of character GUIDs.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub raf_recruit_accounts: HashSet<String>,
    /// Explicit account/service availability, independent of the version catalog.
    pub raf_system_enabled: bool,
    pub raf_recruitment_refresh_pending: bool,
    pub raf_system_supported: bool,
    pub widgets: WidgetRegistry,
    /// Test-only diagnostic: anchor-target resolver visits across queries.
    #[cfg(any(test, feature = "test-support"))]
    pub geometry_resolver_visits: std::cell::Cell<u64>,
    /// Test-only diagnostic: pending-geometry scans across queries.
    #[cfg(any(test, feature = "test-support"))]
    pub geometry_pending_scans: std::cell::Cell<u64>,
    /// Test-only diagnostic: query layout-computation calls across reads.
    #[cfg(any(test, feature = "test-support"))]
    pub geometry_layout_computations: std::cell::Cell<u64>,
    /// Shared suffix exclusions used by AddSourceLocationExclude and CreateTexture.
    pub(crate) source_location_exclusions: Vec<Vec<u8>>,
    #[cfg(feature = "weather-state")]
    pub(crate) weather: crate::c_api::c_weather::WeatherState,
    pub(crate) encounter_timeline: crate::c_api::c_encounter_timeline::Timeline,
    pub events: EventQueue,
    pub(crate) screenshot: crate::lua_api::globals::real::screenshot::ScreenshotState,
    pub scripts: ScriptRegistry,
    pub console_output: Vec<String>,
    #[cfg(not(feature = "client-wrath"))]
    pub last_exception_report:
        Option<crate::lua_api::globals::real::exception_report::ExceptionReport>,
    pub(crate) console_font_height: f64,
    pub(crate) console_colors: HashMap<u32, [f64; 3]>,
    /// Requested Covenant reservoir actions, not settled deposits.
    pub anima_deposit_actions: Vec<u32>,
    /// Best-guess default; native passed time-event snapshot producer is unknown.
    pub passed_time_events: HashSet<u32>,
    pub engraving: Box<crate::c_api::engraving_inputs::EngravingInputs>,
    pub timers: VecDeque<PendingTimer>,
    pub rilua_timers: VecDeque<crate::lua_api::timer_layout::RiluaPendingTimer>,
    /// Next opaque timer id for this environment. Native WoW has one timer-id
    /// space per client; each `WowLuaEnv` is a separate simulated client.
    pub(crate) next_timer_id: u64,
    /// Diagnostic strings only; remains empty without handler timing opt-in.
    pub(crate) timer_callback_sources:
        HashMap<u64, crate::lua_api::handler_timing::TimerCallbackSource>,
    #[cfg(feature = "timed-signal-maps")]
    pub(crate) timed_signal_maps: HashMap<u64, crate::c_api::timed_signal_map::TimedSignalMapState>,
    pub focused_frame_id: Option<u64>,
    pub addons: Vec<AddonInfo>,
    /// Registered `LoadWith` declarations in registration order.
    pub(crate) registered_load_with: Vec<RegisteredLoadWith>,
    /// Lazily indexed target-to-follower map built from registered declarations.
    pub(crate) load_with_followers: Option<HashMap<String, Vec<String>>>,
    /// TOC files parsed in this UI session; ReloadUI starts a new session.
    pub(crate) toc_cache: std::rc::Rc<crate::toc::TocCache>,
    pub(crate) addon_message_prefixes: crate::c_api::addon_message_prefixes::AddonMessagePrefixes,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) social_queue: crate::c_api::c_social_queue::SocialQueueState,
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) party_invite_confirmations:
        crate::c_api::c_party_info::pending_invites::PendingInviteConfirmations,
    pub addon_saved_enable_state: Option<AddonEnableSnapshot>,
    pub addon_saved_version_check_enabled: Option<bool>,
    pub system_chat_log: Vec<String>,
    pub adventure_map: AdventureMapState,
    pub encounter_journal: EncounterJournalState,
    /// VERIFIED (Forever 1.60.1.70707) / INFERRED (Retail 12.1.5.70688) R88fb: host-supplied raid-lock rows.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) completed_encounters: Vec<crate::c_api::c_raid_locks::RaidLockRow>,
    /// Supplied A_Admin.SetRaidDifficultyRedirects rows (R88fb lockout sharing).
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) raid_difficulty_redirects: Vec<crate::c_api::c_raid_locks::DifficultyRedirect>,
    #[cfg(feature = "client-wowforever")]
    pub(crate) forever_difficulty_info: HashMap<
        u32,
        crate::lua_api::globals::real::forever_difficulty_info::DifficultyInfoObservation,
    >,
    /// Preserve each asynchronous RequestRaidInfo reply until a later timer tick.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) pending_raid_info_replies: VecDeque<()>,
    /// Preserve every asynchronous GetPlayerOwnedHouses response until a timer tick.
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) pending_owned_house_replies:
        VecDeque<Vec<crate::c_api::c_housing::current_house::HouseInfo>>,
    /// Preserve House Finder list and plot responses until a later timer tick.
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) pending_house_finder_replies:
        VecDeque<crate::c_api::c_housing::house_finder::HouseFinderReply>,
    pub pet_journal_hover: crate::c_api::c_pet_journal_hover::PetJournalHoverState,
    pub(crate) pet_journal_search: crate::c_api::collection_name_search::CollectionNameSearch,
    pub anima_diversion: AnimaDiversionState,
    #[cfg(modern_retail_api)]
    pub garrison_talents: Box<GarrisonTalentState>,
    pub monument: crate::c_api::c_trophy::MonumentState,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub garrison_mission_lists: crate::c_api::c_garrison_mission_lists::GarrisonMissionLists,
    #[cfg(feature = "garrison-host-inputs")]
    pub garrison_trees: crate::c_api::c_garrison_trees::GarrisonTrees,
    #[cfg(feature = "garrison-host-inputs")]
    pub garrison_landing_page: crate::c_api::c_garrison_landing_page::GarrisonLandingPage,
    #[cfg(feature = "garrison-host-inputs")]
    pub garrison_followers: crate::c_api::c_garrison_followers::GarrisonFollowers,
    #[cfg(feature = "garrison-host-inputs")]
    pub garrison_shipments: crate::c_api::c_garrison_shipments::GarrisonShipments,
    pub clipboard: ClipboardState,
    pub chat_edit_open_state: Option<ChatEditOpenState>,
    /// INFERRED explicit host ingress; empty per environment.
    #[cfg(feature = "retail-12-0-7")]
    pub host_chat_inputs: crate::lua_api::host_chat_inputs::HostChatInputs,
    #[cfg(any(
        feature = "retail-12-0-7",
        feature = "client-wowforever",
        classic_client_api
    ))]
    pub performance_inputs: crate::lua_api::performance_inputs::PerformanceInputs,
    /// Host-supplied rows for the original Glue cinematic menu.
    #[cfg(feature = "retail-12-1-5")]
    pub ui_cinematics: Vec<crate::c_api::c_cinematic_list::UiCinematic>,
    /// Host-supplied playback readiness by movie ID, independent of file presence.
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        classic_client_api
    ))]
    pub playable_movies: HashSet<i32>,
    /// The calls of `C_AddOnProfiler.MeasureCall` that run now, the innermost last.
    #[cfg(not(feature = "client-wrath"))]
    pub measured_calls: Vec<crate::c_api::c_addon_profiler::MeasuredCall>,
    /// Host-supplied lore, independent of campaign progress and metadata.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub campaign_lore: HashMap<i32, Vec<crate::c_api::c_lore_text::LoreTextEntry>>,
    /// Owned account expansion, independent of the server build and selected character.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub account_expansion_level: Option<i32>,
    #[cfg(feature = "retail-12-0-7")]
    pub url_texture_inputs: crate::c_api::url_texture_inputs::UrlTextureInputs,
    /// INFERRED unsupported-token set; empty default preserves modeled units.
    #[cfg(feature = "retail-12-0-7")]
    pub unsupported_unit_tokens: HashSet<String>,
    /// Explicit chat restriction input; false default is simulator policy, not a native producer.
    #[cfg(chat_lockdown_api)]
    pub chat_messaging_lockdown: bool,
    /// Supplied addon-message restriction, independent of normal chat lockdown.
    pub outgoing_addon_chat_restricted: bool,
    /// Local emote requests, not acknowledged animation state.
    pub emote_requests: Vec<super::EmoteRequest>,
    /// INFERRED host censorship observations keyed by the original chat line ID.
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) censored_chat_lines: HashSet<i64>,
    /// Supplied confirmation IDs: None = pending, Some(true) = confirm, Some(false) = drop.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) cautionary_chat_messages: HashMap<i64, Option<bool>>,
    /// Host-observed chat language eligibility keyed by language ID.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) chat_language_eligibility: HashMap<i32, bool>,
    pub(crate) chat_channel_observations:
        crate::c_api::chat_channel_observations::ChannelObservations,
    pub(crate) retained_chat_lines:
        HashMap<i64, crate::c_api::retained_chat_lines::RetainedChatLine>,
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub chat_expression_inputs: crate::c_api::chat_expressions::ChatExpressionInputs,
    /// C_PartyInfo restriction enum input; None (0) is an inferred simulator default.
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub party_ping_restriction: u8,
    /// Local countdown request; visual expiry does not mutate request state.
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) party_countdown_request:
        Option<crate::c_api::c_party_info::countdown::CountdownRequest>,
    pub quest_portrait_state: Option<QuestPortraitState>,
    /// Writable session storage selected before any persisted state is loaded.
    pub session_wtf_path: PathBuf,
    pub cvars: Box<CVarStorage>,
    /// INFERRED helper-result input for the Retail Midnight landing-page unlock; defaults locked.
    pub expansion_landing_page_unlocked: bool,
    /// Explicit host-supplied content-tracking lists; empty does not claim native initial state.
    pub content_tracking: crate::c_api::c_content_tracking::ContentTrackingState,
    /// User-approved signed legacy gamma; simulator state only, never host gamma.
    #[cfg(feature = "client-wrath")]
    pub legacy_gamma: f64,
    /// Zero means none; other values are one-based guild roster indexes.
    pub guild_roster_selection: usize,
    /// INFERRED R88fq (native evidence pending): supplied guild-calendar capability; false by default.
    pub guild_events_enabled: bool,
    pub(crate) guild_news_filters: [bool; crate::c_api::c_guild_info::NEWS_FILTER_COUNT],
    pub(crate) guild_encounter_news_enabled: bool,
    /// INFERRED R88fq (native evidence pending): supplied guild-reputation capability; false by default.
    pub guild_reputation_enabled: bool,
    /// INFERRED R88fq (native evidence pending): supplied guild locale-change capability.
    pub guild_can_change_locale: bool,
    /// INFERRED R88fq (native evidence pending): supplied guild datacenter-change capability.
    pub guild_can_change_datacenter_locality: bool,
    #[cfg(modern_retail_api)]
    pub(crate) guild_preferred_play: crate::c_api::c_guild_info::preferred_play::PreferredPlay,
    pub guild_request_inputs: crate::c_api::c_guild_info::GuildRequestInputs,
    #[cfg(community_api)]
    pub guild_rewards: Vec<crate::lua_api::globals::real::guild_rewards::GuildReward>,
    pub guild_rename_status: Option<crate::c_api::c_guild_info::GuildRenameStatus>,
    #[cfg(community_api)]
    pub(crate) guild_rename_checked_name: Option<String>,
    pub pending_guild_rename_status:
        std::collections::VecDeque<crate::c_api::c_guild_info::GuildRenameStatus>,
    pub runeforge_interaction: crate::c_api::c_legendary_crafting::RuneforgeInteraction,
    /// Set while a restriction report dispatches; nested refusals are not reported.
    pub restriction_report_active: bool,
    /// Retail 12.1.5 ping radial frame, created once by `C_PingSecure.CreateFrame`.
    pub ping_radial_frame: Option<u64>,
    /// Supplied pending hit-test target; the simulator has no world hit selection.
    pub ping_pending: crate::c_api::c_ping_secure::PingPendingTarget,
    pub ping_burst: crate::c_api::c_ping_secure::PingBurst,
    #[cfg(feature = "client-wowforever")]
    pub ping_action_observations: crate::c_api::c_ping_secure::forever_actions::ActionObservations,
    #[cfg(feature = "client-wowforever")]
    pub ping_world_hits: crate::c_api::c_ping_secure::forever_world::WorldHits,
    pub profession_spec_inputs: crate::c_api::profession_spec_inputs::ProfessionSpecInputs,
    /// Host-observed availability of the guild profession roster.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub guild_trade_skills_enabled: bool,
    /// Explicit Wrath scenario inputs; empty means unsupplied.
    pub wrath_glyph_sockets: HashMap<(u32, u32), WrathGlyphSocket>,
    pub wrath_unspent_talent_points: HashMap<u32, u32>,
    pub wrath_talent_tabs: HashMap<(u32, u32), WrathTalentTab>,
    pub wrath_talent_rows: HashMap<(u32, u32), Vec<WrathTalentRow>>,
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    pub wrath_legacy: Box<crate::lua_api::globals::real::wrath_legacy_state::WrathLegacyState>,
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    pub classic_talents: crate::c_api::classic_talents::ClassicTalentState,
    #[cfg(any(
        feature = "client-wrath",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    pub classic_professions: Box<crate::c_api::classic_professions::ClassicProfessionState>,
    #[cfg(ptr_forever_api)]
    pub skill_info: crate::c_api::c_skill_info::SkillInfoState,
    pub who_routing: crate::c_api::who_routing::WhoRouting,
    /// `C_LFGListRoles` live and persisted solo roles.
    pub lfg_list_roles: crate::c_api::c_lfg_list_roles::LfgListRoles,
    pub tooltips: HashMap<u64, TooltipData>,
    /// Host-only call inputs for the simulator's q4 inset access test seam.
    pub clamp_inset_access_input: crate::widget::ClampInsetAccessInput,
    /// Explicit host-supplied item metadata, taking precedence over the generated catalog.
    pub item_overrides: crate::items::ItemOverrides,
    /// Item IDs whose failed `GetItemInfo` lookup has its event.
    pub missing_items: std::collections::HashSet<u32>,
    /// Failed lookups whose event waits for the next timer boundary.
    pub missing_item_replies: Vec<u32>,
    /// UNKNOWN live R88l.1 condition outcomes; absent inputs select no color override.
    pub item_level_color_condition_23: Option<bool>,
    pub item_level_color_condition_24: Option<bool>,
    /// Explicit exact-link fixtures only; initially empty, no catalog producer.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    pub item_stats: crate::c_api::ItemStatsState,
    /// Explicit (specialization, item) lists only; initially empty.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    pub item_set_bonuses: crate::c_api::ItemSetBonuses,
    /// Whole host-supplied mapping, empty by default; not a native kit catalog.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    pub ping_texture_kits: crate::c_api::PingTextureKits,
    /// Supplied default ping-wheel rows; native defaults remain unknown (R88ds).
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub ping_default_options: crate::c_api::PingDefaultOptions,
    /// Explicit AI identities only; initially empty, no membership producer.
    #[cfg(feature = "retail-12-0-0")]
    pub party_ai_guids: HashSet<String>,
    /// Explicit item-level overrides only; empty default, no native variant catalog.
    #[cfg(feature = "retail-12-0-5")]
    pub item_tooltip_levels: HashMap<crate::c_api::ItemTooltipContext, u16>,
    /// R80 final item-mod amounts and metadata, keyed by item ID and resolved level.
    pub item_tooltip_inputs: HashMap<(u32, u16), crate::c_api::item_tooltip::ItemTooltipInput>,
    /// INFERRED (simulator mapping): explicit calculated unit prices keyed by item ID and working level.
    /// Empty by default; unknown price calculations do not produce a row.
    pub item_tooltip_sell_price_unit_prices: HashMap<(u32, u16), u32>,
    /// INFERRED (simulator mapping): explicit Retail bag-item status snapshots for R88aw.
    /// Empty by default; no status input does not imply an unsuppressed row.
    pub bag_item_tooltip_sell_price_statuses:
        HashMap<(i32, i32), crate::c_api::item_tooltip::SellPriceStatusInput>,
    /// UNKNOWN Retail SellPrice inputs: item ID to (current, prepared maximum) quantity.
    /// Empty by default; these values are not derived from Stackable.
    pub item_tooltip_sell_price_quantities: HashMap<u32, (u32, u32)>,
    /// Explicit opaque GUIDs for equipped-copy tooltip requests; empty by default.
    pub equipped_item_tooltip_guids: HashMap<i32, String>,
    /// Host-supplied current and maximum durability by equipped inventory slot.
    pub equipped_item_durability: HashMap<i32, (u32, u32)>,
    /// Host-supplied socket metadata copied from a selected bag instance.
    pub item_tooltip_socket_projections: HashMap<u64, Vec<sim_inventory::ItemSocketProjectionRow>>,
    pub blocked_auras_by_unit: HashMap<String, HashSet<i32>>,
    /// Explicit test scenario only; no combat or spell-secrecy inference.
    #[cfg(feature = "client-wowforever")]
    pub auras_secret_in_context: bool,
    /// Explicit stat-output policy input; no combat or aura activation inference.
    pub unit_stats_restricted: bool,
    /// Explicit weapon contributions keyed by existing unit GUID; rows do not create units.
    #[cfg(feature = "explicit-stat-inputs")]
    pub weapon_attack_power: HashMap<String, crate::lua_api::state_types::WeaponAttackPower>,
    pub quest_blobs: HashMap<u64, QuestBlobState>,
    /// Supplied per-quest minimap containment observations.
    pub minimap_quest_blob_inside: HashMap<i32, bool>,
    /// INFERRED (R88el (native evidence pending)); only explicit map-story inputs are returned.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub zone_story_info: HashMap<i32, (i32, i32)>,
    pub fog_of_war_frames: HashMap<u64, FogOfWarFrameState>,
    pub unit_position_frames: HashMap<u64, UnitPositionFrameState>,
    /// Scenario-supplied reporting eligibility; no target or account policy inference.
    pub report_player_eligible: bool,
    pub report_major_categories: HashMap<u32, Vec<u32>>,
    pub(crate) report_minor_categories:
        HashMap<(u32, u32), crate::c_api::c_report_system::MinorCategoryPolicy>,
    pub pending_player_reports: HashMap<i64, PendingPlayerReport>,
    pub submitted_reports: Vec<crate::c_api::c_report_system::SubmittedReport>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub afk_report_requests: Vec<String>,
    pub message_frames: HashMap<u64, MessageFrameData>,
    /// Frames with an `OnUpdate` or `OnPostUpdate` script.
    pub on_update_frames: super::on_update_frames::OnUpdateFrames,
    /// Animation groups and animations with an `OnUpdate` script. The step of
    /// the group calls it, not the frame dispatch.
    pub on_update_animations: HashSet<u64>,
    /// Explicit ScrollFrame range requests, drained after OnUpdate and animations.
    pub(crate) pending_scroll_range_updates: HashSet<u64>,
    pub strata_buckets: Option<Vec<Vec<u64>>>,
    /// The mouse list, cached and invalidated like `strata_buckets`.
    pub(crate) mouse_buckets: Option<Vec<Vec<u64>>>,
    /// Last value the raise operation wrote.
    pub(crate) raise_counter: u64,
    pub pending_hit_grid_changes: Vec<(u64, bool)>,
    pub pending_texture_preloads: BTreeSet<String>,
    pub animation_groups: HashMap<u64, AnimGroupState>,
    pub active_animation_groups: HashSet<u64>,
    pub(crate) active_animation_template_nodes: HashSet<String>,
    pub(crate) templates_in_use: Vec<crate::lua_api::globals::create_frame::TemplateUse>,
    pub next_anim_group_id: u64,
    pub anim_frame_to_group: HashMap<u64, u64>,
    pub anim_frame_to_anim: HashMap<u64, (u64, usize)>,
    /// Base layout canvas dimensions, before UIParent scale.
    pub screen_width: f32,
    pub screen_height: f32,
    pub physical_screen_width: f32,
    /// Host backend DPI scale, independent of the in-game UI scale.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub screen_dpi_scale: f32,
    /// Current and reference sizes supplied by the DPI backend, not canvas dimensions.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) screen_dpi_sizes: (u32, u32),
    pub physical_screen_height: f32,
    pub(crate) display_scale_inputs: (f64, f64, f64),
    pub screen_kind: ScreenKind,
    pub in_character_create: bool,
    pub glue_login: Box<crate::c_api::c_login::LoginState>,
    /// Race, class, look and pending events of the Classic character screens.
    pub(crate) classic_creation:
        Box<crate::c_api::c_character_creation::classic_glue::ClassicCreation>,
    pub glue_state: Box<crate::lua_api::globals::real::glue_state::GlueHostState>,
    #[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
    pub(crate) glue_feature_status:
        crate::lua_api::globals::real::glue_feature_status::GlueFeatureStatus,
    pub is_logged_in: bool,
    /// INFERRED (R88bn): the 19,000 ms phase ends after initial PLAYER_ENTERING_WORLD.
    pub(crate) startup_script_watchdog_phase: bool,
    pub(crate) script_watchdog_timeout_override: Option<std::time::Duration>,
    pub post_event_workarounds_applied: bool,
    /// R88ad.8 native first-display state: 0, 1, then 2 before the event.
    pub screen_first_display_state: u8,
    pub account_save_enabled: bool,
    pub account_save_in_progress: bool,
    pub account_locked_post_save: bool,
    pub last_account_store_purchase_request: Option<i64>,
    pub account_store_begin_purchase_succeeds: bool,
    pub last_account_store_refund_request: Option<i64>,
    pub account_store_refund_succeeds: bool,
    pub account_store_category_items: HashMap<i64, Vec<i64>>,
    pub account_store_currency_for_store: HashMap<i64, i64>,
    pub account_store_currency_info: HashMap<i64, AccountStoreCurrencyInfo>,
    pub account_store_storefront_state: HashMap<i64, i64>,
    pub last_account_store_storefront_info_request: Option<i64>,
    pub account_store_categories: HashMap<i64, AccountStoreCategoryInfo>,
    pub account_store_items: HashMap<i64, AccountStoreItemInfo>,
    #[cfg(feature = "spell-classification-queries")]
    pub spell_classifications: crate::c_api::c_spell_classification::SpellClassifications,
    #[cfg(feature = "nameplate-configuration")]
    pub nameplate_configuration: crate::c_api::c_nameplate_manager::NamePlateConfiguration,
    pub recipe_quality_inputs: crate::c_api::c_trade_skill_quality::RecipeQualityInputs,
    /// Host-supplied recipe source text, keyed by recipe ID.
    pub recipe_source_text: HashMap<u32, String>,
    /// Explicit per-item supplied quality; independent of recipe inputs, initially empty.
    pub crafted_item_quality:
        HashMap<u32, crate::c_api::c_trade_skill_quality::CraftingQualityInfo>,
    pub pvp_catalog: Box<crate::c_api::c_pvp::catalog::PvpCatalog>,
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    pub prey_inputs: crate::c_api::c_prey::PreyInputs,
    /// Explicit supplied ButtonHeader records; no generated catalog/default DTOs.
    pub button_header_inputs: crate::c_api::ui_widget_manager::ButtonHeaderInputs,
    pub ui_widget_inputs: crate::c_api::ui_widget_manager::UiWidgetInputs,
    /// INFERRED host policy snapshots, initially inactive; not combat-derived.
    #[cfg(feature = "rest-policy-flags")]
    pub combat_log_restricted: bool,
    #[cfg(feature = "rest-policy-flags")]
    pub pet_bonus_slot_available: bool,
    #[cfg(feature = "rest-policy-flags")]
    pub limited_input_allowed: [bool; 4],
    /// INFERRED empty host range inputs and tier-completion snapshots.
    #[cfg(feature = "action-spell-range")]
    pub action_spell_ranges: HashMap<u32, crate::c_api::action_spell_range::ActionSpellRange>,
    #[cfg(not(feature = "client-wrath"))]
    pub action_range_checks: crate::c_api::action_range_check::RangeChecks,
    #[cfg(not(feature = "client-wrath"))]
    pub spell_range_checks: crate::c_api::action_range_check::RangeChecks,
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    pub weekly_reward_progress:
        HashMap<i32, Vec<crate::c_api::c_weekly_rewards::ActivityTierProgress>>,
    /// INFERRED connected-realm inputs for Retail and Forever autocomplete (R88ci).
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub auto_complete_realms: Vec<String>,
    /// WM97 DQ8 host seam: exact 64-bit keys with independent ready state.
    pub weekly_rewards: crate::c_api::c_tooltip_info_weekly::WeeklyRewards,
    pub vault_season: crate::c_api::c_weekly_rewards::vault::VaultSeason,
    /// Host-supplied SpellLabel IDs keyed by spell; empty when no label records are supplied.
    pub spell_labels: HashMap<i32, HashSet<i32>>,
    pub action_bars: HashMap<u32, u32>,
    pub action_collections: HashMap<u32, crate::lua_api::state_types::CollectionAction>,
    /// Pending unique cooldown refresh; multiple slot changes coalesce per update.
    pub(crate) actionbar_cooldown_update_pending: bool,
    /// Explicit slot-owned input; no cast/attack/spell-lifetime inference.
    pub(crate) action_repeat_active_slots: HashSet<u32>,
    /// INFERRED host-declared resolved spell IDs on special bars; empty by default.
    /// Independent of direct assignments and bar visibility.
    #[cfg(feature = "retail-12-0-5")]
    pub special_bar_spells: HashSet<u32>,
    /// Explicit slot-keyed use counts; stored spell identity must match the current binding.
    pub action_use_counts: HashMap<u32, crate::c_api::ActionUseCountInfo>,
    /// Explicit spell-ID usability inputs; missing entries classify as usable.
    pub spell_action_usability: HashMap<u32, crate::c_api::action_usability::ActionUsability>,
    pub usability_watch: crate::c_api::action_usability::UsabilityWatch,
    pub stock_watch: crate::c_api::owned_stock::StockWatch,
    pub action_outfits: HashMap<u32, i64>,
    pub action_macros: HashMap<u32, u32>,
    pub equipped_gear_outfit_action_slots: HashSet<u32>,
    pub assisted_combat: AssistedCombatState,
    pub action_bar_page: u32,
    pub has_override_action_bar: bool,
    pub has_vehicle_action_bar: bool,
    pub vehicle_bar_index: i32,
    pub override_bar_skin: Option<i32>,
    /// Override-bar flags read by `ShouldOverrideBarShow{Health,Mana}Bar`.
    pub override_bar_shows_health_bar: bool,
    pub override_bar_shows_mana_bar: bool,
    pub override_bar_index: i32,
    pub has_temp_shapeshift_action_bar: bool,
    pub temp_shapeshift_bar_index: i32,
    pub has_bonus_action_bar: bool,
    pub bonus_bar_index: i32,
    /// The bonus bar changed since the last `UPDATE_BONUS_ACTIONBAR`.
    pub(crate) bonus_bar_changed: bool,
    /// The aura of the mount changed since the last frame, which sends `UNIT_AURA`.
    pub(crate) mount_aura_changed: bool,
    pub action_bar_state: ActionBarStateInfo,
    pub spell_range_visualization: crate::c_api::action_button_hover::SpellRangeVisualizationState,
    pub action_combat_range: crate::c_api::action_combat_range_check::ActionCombatRangeState,
    /// None = no player object; Some(permission) = supplied bank-reagent permission bit.
    pub bank_reagent_object: Option<bool>,
    pub action_highlights: ActionHighlightState,
    pub extra_action_button: ExtraActionButtonState,
    pub equipped_artifact: Option<ArtifactInfo>,
    pub artifact_point_costs: HashMap<(i32, i32), i64>,
    pub allied_races: HashMap<i64, AlliedRaceInfo>,
    pub active_player_interactions: HashSet<i32>,
    pub last_confirmed_interaction: Option<i32>,
    #[cfg(feature = "client-wowforever")]
    pub shard_transfer: crate::c_api::c_player_interaction_manager::shard_transfer::ShardTransfer,
    pub generic_widget_display: crate::c_api::generic_widget_display::GenericWidgetDisplay,
    pub outdoor_pvp_world_state: crate::c_api::c_pvp::OutdoorPvpWorldState,
    /// INFERRED (R88ec, native evidence pending): host-supplied hybrid minimap choice.
    pub should_use_hybrid_minimap: Option<bool>,
    pub minimap_tracking_mask: Option<u32>,
    /// The tracking spell that the player chose on Wrath, Mists, Era or Anniversary.
    #[cfg(not(modern_retail_api))]
    pub tracking_spell: Option<u32>,
    /// INFERRED host observation in world yards, independent of tracking settings.
    pub minimap_view_radius: f64,
    /// Angular inset supplied by the landing-page overlay (min, max, scalar).
    pub minimap_inset: Option<(f64, f64, f64)>,
    #[cfg(feature = "client-ptr")]
    pub(crate) minimap_inset_id: Option<String>,
    /// Supplied item levels by category and active group-member name.
    pub party_item_levels: HashMap<(i32, String), f64>,
    /// Supplied inspect powers by unit token and equipment slot.
    pub inspected_azerite_powers: HashMap<(String, i32), Vec<u32>>,
    /// Equipped relic compatibility by (artifact item ID, relic item ID, slot), with unlock state.
    pub equipped_relic_slots: HashMap<(i32, i32, i32), bool>,
    pub battleground_enlistment: crate::c_api::c_pvp::BattlegroundEnlistmentInputs,
    pub pvp_reward_caches: Box<crate::c_api::c_pvp::reward_cache::PvpRewardCaches>,
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub available_brawl: Option<crate::c_api::c_pvp::available_brawl::AvailableBrawlCache>,
    pub azerite_item: Option<AzeriteItemState>,
    pub azerite_essence: AzeriteEssenceState,
    pub azerite_empowered: AzeriteEmpoweredItemState,
    pub barber_shop: Box<BarberShopState>,
    /// INFERRED (retail-ui86): `C_WowSurvey` receipts. Serve moments and
    /// opens are recorded as called; no `SURVEY_DELIVERED` dispatch is
    /// modeled (retained native text shows none). Native timing UNKNOWN.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub wow_survey_last_moment: Option<i32>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub wow_survey_opens: u32,
    /// INFERRED (retail-ui86): `C_ExpansionTrial` dialog receipts; native
    /// telemetry payloads UNKNOWN.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub expansion_trial_dialog_clicks: u32,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub expansion_trial_dialog_shown: u32,
    /// INFERRED (retail-ui86): recorded `C_TransmogCollection`
    /// usable-refresh calls. The refresh itself is a recorded no-op;
    /// no collected/known state is mutated. Predicate UNKNOWN.
    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    pub transmog_usable_refreshes: u32,
    /// INFERRED (retail-ui86): recorded `GetAppearanceCameraIDBySource`
    /// calls (permanent 3D-gap placeholder; see transmog_collection.rs).
    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    pub transmog_camera_calls: u32,
    /// Explicit DamageMeter snapshots; combat publication is blocked pending secrecy.
    pub damage_meter: crate::c_api::c_damage_meter::DamageMeterInput,
    /// INFERRED host-supplied history; no automatic combat events are invented.
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-wowforever",
        feature = "client-mists"
    ))]
    pub combat_log_history: crate::c_api::combat_log_history::CombatLogHistory,
    pub item_interaction: Option<crate::c_api::c_item_interaction::ItemInteractionInfo>,
    /// One host-supplied item-interaction tooltip input; native writers are not modeled.
    pub item_interaction_tooltip_input: Option<crate::c_api::ItemInteractionTooltipInput>,
    /// Shared possession spell ID; None represents unseeded host state.
    pub possession_spell_id: Option<u32>,
    /// INFERRED current-player object snapshot with host-supplied candidates.
    pub possession_object: Option<crate::c_api::c_tooltip_info_possession::PossessionObjectInput>,
    pub major_factions: HashMap<i64, MajorFactionData>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub major_faction_weekly_renown_caps: HashMap<i64, i32>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub major_factions_hidden: HashSet<i64>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub renown_npc_faction_id: i64,
    pub major_faction_renown_levels: HashMap<i64, Vec<RenownLevelInfo>>,
    /// Explicit pair-keyed reward inputs only; no fabricated default rows.
    pub major_faction_renown_rewards:
        HashMap<(i64, i32), Vec<crate::c_api::c_major_factions::RenownRewardInfo>>,
    /// Explicit Recent Allies input; disabled and empty by inferred default policy.
    pub recent_allies: crate::c_api::c_recent_allies::RecentAlliesInput,
    /// Most recent visual and category collected during this simulator session.
    pub latest_transmog_appearance: Option<(i32, i32)>,
    pub reputation: Box<crate::c_api::reputation_model::ReputationModel>,
    pub perks_activities: crate::c_api::perks_activities::PerksActivities,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) perks_program: crate::c_api::c_perks_program::PerksProgramState,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) islands_queue: crate::c_api::c_islands_queue::IslandsQueueState,
    pub faction_paragon: HashMap<i64, FactionParagonInfo>,
    /// Explicit active-brawl input only; no native default record is assumed.
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub active_brawl: Option<PvpBrawlInfo>,
    /// Supplied current area and AreaTable flags for PvP queries.
    pub pvp_area_inputs: crate::c_api::c_pvp::area_poi::AreaPvpInputs,
    /// Explicit special-event brawl record, independent of the active brawl.
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub special_event_brawl: Option<SpecialEventBrawlInfo>,
    /// Explicit ordered illusion inputs only; no fabricated native catalog.
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    pub transmog_illusions: Vec<crate::c_api::c_transmog_collection::IllusionInfo>,
    #[cfg(collections_api)]
    pub transmog_collectable_sources: HashMap<i64, bool>,
    /// Explicit itemModifiedAppearanceID-keyed inputs only.
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    pub transmog_appearance_sources: HashMap<i64, AppearanceSourceInfo>,
    /// INFERRED host relation from Forever appearance IDs to item IDs; empty by default.
    #[cfg(feature = "client-wowforever")]
    pub forever_appearance_item_ids: HashMap<i32, u32>,
    /// Supplied source IDs marked new; acquisition and clearing policy is unknown.
    pub transmog_new_sources: HashSet<i64>,
    /// Explicit (slot, type, option) inputs only; no viewed-outfit synthesis.
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    pub viewed_outfit_slots: HashMap<(i32, i32, i32), ViewedOutfitSlotInfo>,
    /// Explicit host snapshot only; absence does not fabricate a price.
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    pub pending_transmog_cost: Option<crate::c_api::c_transmog_outfit_info::PendingTransmogCost>,
    pub transmog_outfit_locks: HashSet<i64>,
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    pub transmog_outfit_catalog: crate::c_api::c_transmog_outfit_info::OutfitCatalog,
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    pub transmog_outfits: crate::c_api::c_transmog_outfit_info::OutfitState,
    /// Explicit applied selection; independent of viewed/pending outfit metadata.
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    pub active_transmog_outfit_id: Option<i64>,
    /// Explicit catalog-backed viewed selection; independent of active/pending state.
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    pub viewed_transmog_outfit_id: Option<i64>,
    /// Global setting only; no per-outfit or pending-situation behavior.
    pub outfit_situations_enabled: bool,
    /// Explicit class/spec heirloom filters; both zero means unfiltered
    /// (`Blizzard_ClassMenu/Blizzard_ClassMenu.lua:1-2`).
    pub heirloom_class_filter: i32,
    pub heirloom_filters: crate::c_api::c_heirloom::filters::Filters,
    pub heirloom_spec_filter: i32,
    /// Host-supplied pending upgrade target. None reports no pending upgrade;
    /// the native targeting flow is UNKNOWN.
    pub heirloom_upgrade_targeting: crate::c_api::c_heirloom::HeirloomUpgradeTargeting,
    /// Explicit filter values only; native defaults and set filtering are unmodeled.
    pub transmog_set_filters: HashMap<i32, bool>,
    pub transmog_sets: crate::c_api::c_transmog_sets::TransmogSets,
    #[cfg(any(
        feature = "retail-12-0-0",
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ))]
    pub transmog_custom_sets: crate::c_api::c_transmog_collection::CustomSets,
    #[cfg(modern_retail_api)]
    pub(crate) inspect_transmog: std::collections::BTreeMap<
        String,
        Vec<crate::c_api::c_transmog_collection::ItemTransmogInfo>,
    >,
    pub equipped_outfit_locked: bool,
    pub locked_action_slots: HashSet<i32>,
    /// Explicit spell-lock input; no inferred level progression.
    pub level_link_locked_spells: HashSet<i32>,
    pub is_active_battlefield: bool,
    pub spell_trade_skill_links: HashMap<u32, String>,
    pub spell_id_aliases: HashMap<String, u32>,
    /// Host-supplied passive masks (R88i.14), before the attribute of the client table.
    pub spell_passive_attribute_masks: HashMap<u32, u32>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub press_hold_release_spells: HashMap<u32, bool>,
    #[cfg(modern_retail_api)]
    pub(crate) spell_presentation: crate::c_api::c_spell::presentation::SpellPresentation,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    /// Base spell to replacing spell, as an aura gives it: see `spell_overrides`.
    pub supplied_spell_overrides: HashMap<u32, u32>,
    /// The overrides that the last events reported.
    #[cfg(modern_retail_api)]
    pub announced_spell_overrides: std::collections::BTreeMap<u32, u32>,
    pub spell_tooltip_inputs: HashMap<u32, crate::c_api::spell_tooltip::SpellTooltipInput>,
    pub recipe_rank_tooltip_cache: crate::c_api::recipe_rank_tooltip::RecipeRankTooltipCache,
    pub aura_tooltip_inputs: HashMap<i32, crate::c_api::spell_tooltip::AuraTooltipInput>,
    pub spell_tooltip_cost_contexts:
        HashMap<u32, crate::c_api::spell_tooltip_cost::SpellTooltipCostContext>,
    /// Host-declared Maw power atlas/link strings by resolved spell ID; empty by default.
    #[cfg(feature = "maw-power-model")]
    pub maw_powers: crate::c_api::c_spell_maw_powers::MawPowers,
    /// Explicit host active-delve state, independent of undeclared query arguments.
    pub has_active_delve: bool,
    /// Host lair state: the party has an active lair (a delve variant).
    pub has_active_lair: bool,
    /// Whether the active lair group was formed through LFG matchmaking.
    pub active_lair_is_lfg: bool,
    /// Outgoing in-game ("title") friend requests by character name.
    pub title_friend_requests: Vec<String>,
    /// Guild club member names sent a Battle.net friend request via `C_Club`.
    pub club_battle_tag_friend_requests: Vec<String>,
    pub clubs: Box<crate::c_api::club_model::ClubState>,
    pub(crate) club_finder: crate::c_api::c_club_finder::ClubFinderState,
    /// Host spell data: cooldown category of each spell that has one.
    pub spell_cooldown_categories: HashMap<u32, i32>,
    /// Supplied autocast flags, keyed by spellbook slot and bank.
    pub spellbook_auto_cast: HashMap<(u32, i32), crate::c_api::c_spell_book::SpellBookItemAutoCast>,
    /// Learned spells whose action slot waits for `SetBarSlotFromIntro`.
    pub spell_intro_queue: Vec<crate::spell_auto_place::QueuedSpell>,
    /// Supplied low-rank spell IDs for the current scenario. Forever computes them.
    #[cfg(feature = "client-ptr")]
    pub spellbook_low_rank: HashSet<u32>,
    /// Class talent spell IDs supplied by the current talent catalog.
    pub spellbook_class_talents: HashSet<u32>,
    /// Supplied spell IDs represented in a flyout.
    pub spellbook_loose_flyout_members: HashSet<u32>,
    /// Item whose use started a spell's current cooldown, keyed by spell ID.
    pub spell_cooldown_item_sources: HashMap<u32, i32>,
    /// `C_Roleset.ApplyRolesetFilters` blocklist, in applied order.
    pub active_blocked_rolesets: Vec<String>,
    /// `C_Roleset.ApplyRolesetFilters` allowlist, in applied order.
    pub active_allowed_rolesets: Vec<String>,
    /// Quests currently tied to each quest hub, keyed by hub area POI ID.
    pub quest_hub_related_quests: HashMap<i32, HashSet<i32>>,
    /// Host-supplied related area POIs, keyed by hub area POI ID (not quest ID).
    pub quest_hub_related_area_pois: HashMap<i32, HashSet<i32>>,
    /// Host reward multipliers for neighborhood initiative tasks; absent is unscaled.
    pub neighborhood_task_reward_scales: HashMap<i32, f64>,
    /// Host-owned entrance title; None is no title, not a synthetic location.
    #[cfg(feature = "retail-12-0-7")]
    pub delve_entrance_title: Option<String>,
    /// Host-supplied Retail entrance background widget set ID.
    #[cfg(feature = "retail-12-1-5")]
    pub delve_entrance_background_widget_set_id: u32,
    /// INFERRED most recent numeric game-account request, not service success.
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
    pub last_bnet_invite_game_account_id: Option<i32>,
    /// Explicit host entrance PDEID; INFERRED zero default, not a native sentinel.
    pub tiered_entrance_pde_id: u32,
    /// Host-supplied optional affix tree, absent when no tree is known.
    pub tiered_entrance_affix_tree_id: Option<u32>,
    /// Host `Enum.TieredEntranceType` of the entrance in use; INFERRED Delve
    /// default, matching the seeded delve entrance surface.
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub tiered_entrance_type: i32,
    /// INFERRED source-token ownership and live aura-query timing; empty by default.
    #[cfg(feature = "retail-12-0-7")]
    pub player_controlled_vehicle_sources: HashSet<String>,
    /// INFERRED explicit client catalog; GetFileID resolution does not imply membership.
    #[cfg(feature = "retail-12-0-7")]
    pub known_shipped_asset_ids: HashSet<u32>,
    /// INFERRED loaded-root file paths, normalized lowercase/slash; native table inclusion UNKNOWN.
    #[cfg(feature = "retail-12-0-7")]
    pub known_loose_asset_paths: HashSet<String>,
    /// INFERRED observable request input only; no eligibility response or event model.
    pub last_delve_eligibility_map_id: Option<i32>,
    /// Explicit host links keyed by resolved spell ID and rarity; no fabricated links.
    pub curio_links: HashMap<(u32, u32), String>,
    /// INFERRED host-declared click-bindable resolved spell IDs; empty by default.
    /// Selected interaction/spell bindings do not establish eligibility.
    #[cfg(feature = "retail-12-0-5")]
    pub click_bindable_spells: HashSet<u32>,
    #[cfg(feature = "unit-aura-queries")]
    pub cooldown_aura_associations:
        crate::c_api::c_unit_aura_cooldown_spells::CooldownAuraAssociations,
    /// INFERRED explicit spell flags only; no classification catalog or acquisition.
    pub aura_spell_classifications:
        crate::c_api::c_unit_aura_classification::AuraSpellClassifications,
    /// INFERRED sound registrations and aura-change playback observations.
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub private_aura_sound_registrations:
        crate::c_api::private_aura_sounds::PrivateAuraSoundRegistrations,
    /// Explicit recast metadata only; empty means unknown, never current aura duration.
    #[cfg(not(feature = "client-wrath"))]
    pub spell_aura_durations: HashMap<u32, crate::c_api::aura_duration::SpellAuraDuration>,
    #[cfg(feature = "base-spell-relationships")]
    pub base_spell_relationships: crate::c_api::spell_base::BaseSpellRelationships,
    pub spell_activation_overlays: HashSet<u32>,
    pub challenge_completion: crate::c_api::c_challenge_mode::ChallengeCompletionInfo,
    pub keystone: Box<crate::c_api::c_challenge_mode::KeystoneState>,
    pub(crate) challenge_run: Box<crate::c_api::challenge_run::ChallengeState>,
    pub(crate) manual_clock: Option<crate::lua_api::manual_clock::ManualClock>,
    pub spell_loss_of_control: HashMap<u32, LossOfControlInfo>,
    pub(crate) player_has_full_control: bool,
    pub active_loss_of_control:
        HashMap<String, Vec<crate::c_api::c_loss_of_control::ActiveLossOfControlData>>,
    pub spell_flyouts: HashMap<u32, SpellFlyoutInfo>,
    #[cfg(not(feature = "client-wrath"))]
    pub spell_flyout_order: Vec<u32>,
    /// Host-supplied call-pet spell membership and slot-index candidates.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub call_pet_spell_indices: HashMap<u32, i32>,
    /// Host-supplied current-player call-pet names indexed by slot; absent names stay absent.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub player_call_pet_names: Vec<Option<String>>,
    pub action_profession_quality: HashMap<i32, ProfessionQualityInfo>,
    pub addon_base_paths: Vec<PathBuf>,
    pub texture_manager: std::rc::Rc<std::cell::RefCell<crate::texture::TextureManager>>,
    pub suppress_runtime_on_load_depth: u32,
    pub defer_xml_frame_anchors: bool,
    pub xml_load_addon_depth: u32,
    pub mouse_position: Option<(f32, f32)>,
    /// Pending pointer displacement in unscaled screen coordinates.
    pub mouse_delta: (f32, f32),
    /// Shared mouse-disable state; absent until the client or host sets it.
    pub mouse_disabled: Option<bool>,
    /// Supplied availability calculation inputs (force, inhibitor, cancel, source).
    pub mouse_force_available: bool,
    pub mouse_availability_inhibited: bool,
    pub mouse_inhibition_cancelled: bool,
    pub mouse_availability_source: bool,
    /// Requested cursor visibility when available; absent when not supplied.
    pub mouse_available_cursor_requested: Option<bool>,
    pub mouse_available: Option<bool>,
    pub hovered_frame: Option<u64>,
    /// Mouse frames were shown or hidden since the last hit test at `mouse_position`.
    pub pointer_focus_stale: bool,
    pub(crate) mouseover: Box<crate::lua_api::mouseover::MouseoverState>,
    pub active_drag_frame: Option<u64>,
    pub active_slider_thumb_drag_frame: Option<u64>,
    pub next_report_token: i64,
    pub party_members: Vec<PartyMember>,
    pub party_group_active: bool,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) party_policy_flags: crate::c_api::c_party_info::PartyPolicyFlags,
    #[cfg(modern_retail_api)]
    pub(crate) raid_list_status: crate::c_api::c_party_info::raid_list::RaidListStatus,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) instance_abandon_vote: crate::c_api::c_party_info::InstanceAbandonVoteState,
    /// INFERRED group-kind input; None keeps the roster-size heuristic.
    pub party_is_raid: Option<bool>,
    /// INFERRED (simulator mapping): owner roster inputs are empty until supplied.
    pub home_subgroup_roster: Option<SubgroupOwnerRoster>,
    pub instance_subgroup_roster: Option<SubgroupOwnerRoster>,
    /// Retail PartyInfo roster input used by `GetGroupMemberCounts`.
    pub group_member_counts: GroupMemberCountsState,
    /// INFERRED: host-owned identity classification; no automatic context inference.
    #[cfg(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ))]
    pub identity_secret_guids: HashSet<String>,
    /// Explicit host instance/group/control context; no token-name classification.
    #[cfg(all(
        feature = "retail-12-0-5",
        any(feature = "profile-retail", feature = "client-ptr")
    ))]
    pub instance_identity:
        crate::lua_api::globals::real::instanced_identity::InstanceIdentityContext,
    #[cfg(feature = "client-wrath")]
    pub wrath_unit_tap_states: HashMap<String, crate::lua_api::state::WrathUnitTapState>,
    pub current_target: Option<TargetInfo>,
    /// Supplied target GUIDs for target, focus, and party unit tokens.
    pub unit_target_guids: HashMap<String, String>,
    pub unit_threats:
        HashMap<(String, String), crate::lua_api::globals::real::unit_threat::ThreatEntry>,
    pub(crate) threat_palette: crate::lua_api::globals::real::unit_threat::ThreatStatusPalette,
    /// INFERRED (R88dz (native evidence pending)): host-supplied effective tank aura state.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub unit_effectively_tank_auras: HashMap<String, bool>,
    #[cfg(feature = "charged-power-points")]
    pub unit_charged_power_points: HashMap<String, Vec<i32>>,
    /// Host-supplied GUIDs for unit tokens not resolved by the built-in inputs.
    pub unit_guid_overrides: HashMap<String, String>,
    /// Host-supplied GUIDs owned or controlled by the player.
    pub player_owned_or_controlled_unit_guids: HashSet<String>,
    pub previous_target: Option<TargetInfo>,
    /// R88h260: active priority-highlight request, independent of selection.
    pub target_priority_highlight:
        crate::lua_api::globals::targeting_verbs::PriorityHighlightRequest,
    pub(crate) previous_hostile_guid: Option<String>,
    pub(crate) previous_friendly_guid: Option<String>,
    pub current_focus: Option<TargetInfo>,
    /// Explicit host NPC-follower identities for player-style display.
    /// INFERRED: no followers until host input; does not change human identity.
    #[cfg(feature = "retail-12-0-5")]
    pub npc_follower_guids: std::collections::HashSet<String>,
    /// Soft interaction selection aliases an existing target/focus/enemy token.
    pub soft_interact_target: Option<String>,
    /// Preferred gamepad interaction identity; independent of target aliases.
    pub preferred_gamepad_interact_guid: Option<String>,
    pub last_interacted_guid: Option<String>,
    #[cfg(modern_retail_api)]
    pub unit_cursor_art: HashMap<String, String>,
    pub enemy_pool: Vec<TargetInfo>,
    #[cfg(feature = "retail-12-1-5")]
    pub nearest_target_world: Option<sim_input::NearestTargetWorld>,
    #[cfg(feature = "retail-12-1-5")]
    pub(crate) nearest_target_list: Option<sim_input::NearestTargetList>,
    /// Unit raid target icons keyed by GUID; independent of world markers.
    pub(crate) unit_raid_target_icons: HashMap<String, u8>,
    /// Modeled setting only; not linked to CVar state or audio playback.
    pub combat_audio_speaker_speed: f64,
    /// Unit tokens are resolved again when the targeting list is scanned.
    pub combat_audio_known_targets: Vec<CombatAudioUnitToken>,
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub combat_audio_categories: crate::c_api::c_combat_audio_alert::CategorySettings,
    /// Explicit selection only; no combat-text event routing or native identity.
    pub combat_text_active_unit: Option<String>,
    pub current_combat_text: Option<Vec<crate::c_api::c_combat_text::PayloadValue>>,
    /// Independent setting only; not linked to CVar state or audio playback.
    pub combat_audio_speaker_volume: f64,
    /// Numeric unit/type setting state only; no formatting or CVar coupling.
    pub combat_audio_format_settings: HashMap<(i32, i32), f64>,
    /// INFERRED per-active-spec-index settings; unconfigured zero, no CVar/playback coupling.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    pub combat_audio_spec_settings: HashMap<(i32, i32), f64>,
    /// INFERRED shared throttle seconds by throttle type; unconfigured zero.
    #[cfg(not(feature = "client-wrath"))]
    pub combat_audio_throttles: HashMap<i32, f64>,
    /// Simulator tracking membership; empty initially, independent of task records.
    pub neighborhood_tracked_tasks: BTreeSet<i32>,
    pub multi_cast_totems: crate::lua_api::globals::real::totems::multi_cast::MultiCastTotems,
    pub totem_slots: Vec<Option<crate::lua_api::globals::real::totems::Totem>>,
    /// Live 1-based totem slots the host marked as not dismissible.
    pub totem_cannot_dismiss: BTreeSet<usize>,
    /// Ghost form, resurrect-offer attributes, area spirit healer and cemetery inputs.
    pub death_release: Box<crate::lua_api::globals::real::death_release::DeathReleaseState>,
    /// Sheath, follow, low-level raid, out-of-bounds and unit-control inputs.
    pub player_actions: crate::lua_api::globals::real::player_actions::PlayerActionState,
    /// Guild invite awaiting AcceptGuild/DeclineGuild (`A_Admin.OfferGuildInvite`).
    pub pending_guild_invite:
        Option<crate::lua_api::globals::real::guild_membership::PendingGuildInvite>,
    /// `C_AchievementInfo.AreGuildAchievementsEnabled` input (INFERRED default true).
    #[cfg(community_api)]
    pub guild_achievements_enabled: bool,
    /// Brawl / solo-shuffle / factional flags of the current PvP match.
    #[cfg(not(feature = "client-wrath"))]
    pub pvp_match: crate::c_api::pvp_match_type::PvpMatchFlags,
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) scoreboard: Box<crate::c_api::pvp_match_type::Scoreboard>,
    #[cfg(feature = "client-mists")]
    pub(crate) mists_talents: Box<crate::c_api::mists_talents::LearnedTalents>,
    pub(crate) talent_wipe: Box<crate::lua_api::globals::real::talent_wipe::TalentWipe>,
    /// Host vehicle seats and seat-indicator layouts (`A_Admin.EnterVehicle`).
    pub vehicle_seats: Box<crate::lua_api::globals::real::vehicle_seats::VehicleSeatState>,
    pub weapon_enchants: [Vec<crate::c_api::weapon_enchants::WeaponEnchant>; 3],
    pub sound_manager: Option<SoundManager>,
    /// Mists alert-settings loaded state (R88ai); off makes `IsEnabled` false
    /// and every spec setting read 0. UNKNOWN: audio-failure mapping and the
    /// engine lifecycle that loads it; neutral on by default.
    #[cfg(classic_client_api)]
    pub mists_combat_audio_alert_state_gate: bool,
    /// Mists in-memory combat-audio spec setting lists (R88ai).
    #[cfg(classic_client_api)]
    pub(crate) mists_combat_audio_spec_settings: crate::c_api::mists_r88ai::CombatAudioSpecSettings,
    /// Host input: length of the voice list that bounds Voice spec settings.
    /// UNKNOWN runtime data; empty by default.
    #[cfg(classic_client_api)]
    pub mists_combat_audio_voice_count: usize,
    /// Host-supplied visibility by `UIFrameType`; false when unset.
    #[cfg(feature = "retail-12-1-5")]
    pub(crate) managed_frame_visibility: [bool; 2],
    /// Host metadata keyed by game-error index; absent entries are unsupplied.
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        classic_client_api
    ))]
    pub(crate) game_message_info:
        HashMap<u32, crate::lua_api::globals::real::game_message_info::GameMessageInfo>,
    #[cfg(feature = "client-wowforever")]
    pub vocal_error_sound_kits: HashMap<u32, u32>,
    #[cfg(feature = "client-wowforever")]
    pub supplied_ui_colors: Option<Vec<(String, [f64; 4])>>,
    pub last_sound_kit_requested: Option<u32>,
    /// Supplied ordinary item sound-kit slots keyed by (item ID, ItemSoundType).
    pub item_sound_kits: HashMap<(u32, u32), u32>,
    /// Last formatted Wrath UI error requested by the modeled quest feedback path.
    #[cfg(feature = "client-wrath")]
    pub last_ui_error_message: Option<String>,
    /// Last legacy string bytes, including unknown/ambiguous names; no playback implied.
    #[cfg(feature = "client-wrath")]
    pub last_sound_name_requested: Option<Vec<u8>>,
    #[cfg(feature = "encounter-warning-settings")]
    pub encounter_warning_settings: crate::c_api::c_encounter_warnings::WarningSettings,
    /// `C_CooldownViewer` entries keyed by cooldownID; empty until populated.
    pub cooldown_viewer_cooldowns:
        std::collections::BTreeMap<i32, crate::c_api::c_cooldown_viewer::CooldownViewerCooldown>,
    /// EMULATED: no group-buff catalog until supplied by the host.
    pub cooldown_viewer_group_buffs: Vec<crate::c_api::c_cooldown_viewer::GroupBuffItem>,
    pub cooldown_viewer_layout_data: String,
    /// Explicit supplied availability; independent of cooldown catalog and UI settings.
    pub cooldown_viewer_availability: crate::c_api::c_cooldown_viewer::CooldownViewerAvailability,
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    pub last_sound_request: Option<crate::c_api::c_sound::PlaySoundRequest>,
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    pub(crate) headless_playback: crate::c_api::c_sound::HeadlessPlayback,
    pub last_sound_file_requested: Option<String>,
    pub last_stopped_sound_handle: Option<u32>,
    pub last_launched_url: Option<String>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub indexed_urls: HashMap<(u32, Option<i32>), String>,
    pub highlighted_map_scene_character_guid: Option<String>,
    pub rot_damage_level: usize,
    /// Frames per second for `GetFramerate`. One frame is one `OnUpdate` tick.
    pub fps: f32,
    pub start_time: Instant,
    pub casting: Option<CastingState>,
    pub channeling: Option<CastingState>,
    pub next_cast_id: u32,
    pub gcd: Option<(f64, f64)>,
    pub spell_cooldowns: HashMap<u32, SpellCooldownState>,
    /// Charges that casts spent or the host supplied. Read them with `read_charge_state`.
    pub spell_charges: HashMap<u32, crate::c_api::charge_state::SpellChargeState>,
    /// The spell that is cast when its cooldown and the running cast are over.
    pub queued_cast: Option<crate::lua_api::game_data::QueuedCast>,
    /// Explicit ranged identifier input; zero is the pre-runtime image value, not a login claim.
    pub ranged_auto_attack_spell_id: u32,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) deadly_debuff_info:
        HashMap<u32, crate::c_api::c_spell_deadly_debuff::DeadlyDebuffInfo>,
    /// Host null override; None uses the INFERRED active-player context.
    pub spell_cast_context_is_null: Option<bool>,
    /// UNKNOWN native value; INFERRED mapping: None means no metadata-source input.
    #[cfg(feature = "retail-12-1-5")]
    pub spell_identifier_metadata_source: Option<i32>,
    /// Supplied learned-level metadata keyed by spell ID.
    pub spell_learn_levels: HashMap<u32, u32>,
    /// Explicit simulator input for older C_Spell and spellbook count queries.
    #[cfg(any(feature = "retail-12-0-0", spell_display_api))]
    pub spell_cast_counts: HashMap<u32, u32>,
    /// Generic verified selector pairs; native SpellReagents field mapping is not modeled.
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub spell_reagent_pairs: HashMap<u32, Vec<(i32, i32)>>,
    /// Empty-default reagent metadata and nested-container input relationships.
    #[cfg(modern_retail_api)]
    pub spell_reagent_inventory: crate::c_api::spell_reagent_inventory::SpellReagentInventory,
    /// Host-supplied visibility rows; a missing row publishes three false values on success.
    pub spell_visibility_results: Option<HashMap<(u32, u8), (bool, bool, bool)>>,
    /// Explicit cooldown-output policy input, independent of combat and unit stats.
    pub cooldowns_restricted: bool,
    /// Explicit spell-keyed maximum aura stack input; empty means undeclared, never applied stacks.
    #[cfg(spell_display_api)]
    pub spell_max_cumulative_aura_applications: HashMap<u32, u32>,
    /// Explicit unit-aura output policy input, independent of cooldowns and unit stats.
    /// INFERRED host input: active PvP match, not queue/instance presence.
    pub pvp_match_active: bool,
    /// Host-supplied completed-match outcome; None means no known winner.
    pub pvp_match_winner: Option<i32>,
    /// R88ei: supplied PvP status flag used by both timer queries.
    pub pvp_timer_running: bool,
    /// R88ei: absolute deadline on the simulator's millisecond clock.
    pub pvp_timer_deadline_ms: u32,
    /// Explicit aura-filter classification and raid dispel capabilities.
    pub aura_filter_facts: crate::lua_api::game_data::AuraFilterFacts,
    /// Session-scoped settings read by the Blizzard group-buff consumers.
    #[cfg(feature = "aura-instance-enumeration")]
    pub(crate) group_buff_settings: crate::lua_api::globals::auras::GroupBuffSettings,
    /// Live target auras; seeded with the legacy target fixture.
    pub target_auras: Vec<crate::lua_api::game_data::AuraInfo>,
    /// The own cooldown of each item, by item ID. A use of the item starts it.
    pub item_cooldowns: HashMap<u32, SpellCooldownState>,
    /// The cooldown of each spell category; its spells also have it in `spell_cooldowns`.
    pub category_cooldowns: HashMap<u32, SpellCooldownState>,
    pub action_ui_buttons: Vec<(u64, u32)>,
    pub cursor_item: Option<CursorInfo>,
    /// Retail native cursor storage beside the payload (WM46).
    pub cursor_storage: Box<crate::lua_api::globals::real::cursor_model::CursorStorage>,
    pub item_upgrade_eligibility: crate::c_api::item_upgrade_eligibility::ItemUpgradeEligibility,
    pub(crate) item_upgrade_previews: crate::c_api::item_upgrade_preview::ItemUpgradePreviews,
    pub(crate) reforge: crate::c_api::c_reforge::ReforgeState,
    /// Explicit R88s inventory-bound evidence; missing values remain UNKNOWN.
    pub r88s_inventory_inputs: crate::c_api::item_location::R88sInventoryInputs,
    /// One bit for each hidden `Enum.UISystemType`.
    #[cfg(modern_retail_api)]
    pub(crate) hidden_ui_systems: u32,
    pub loading_addon_index: Option<u16>,
    pub loading_addon_stack: Vec<u16>,
    /// Entries of `loading_addon_stack` whose files are done. Their `ADDON_LOADED` handlers and
    /// followers still need the entry, but it no longer counts for the load depth (answer 190).
    pub(crate) finished_addon_loads: usize,
    pub loading_addon_secure_env: Option<bool>,
    pub executing_addon_index: Option<u16>,
    pub loading_nil_symbol_environment: Option<NilSymbolEnvironment>,
    pub loading_full_lockdown: bool,
    pub loading_scoped_script_env: Option<rilua::Val>,
    pub loading_add_to_secure_env: bool,
    pub loading_hide_from_global_env: bool,
    pub loading_use_forbidden_object_table: bool,
    /// ScopedModifier `allowUntaintedCreation`: intrinsics declared in a forbidden-object-table
    /// scope without it reject CreateFrame from tainted callers.
    pub loading_allow_untainted_creation: bool,
    pub app_frame_metrics: AppFrameMetrics,
    pub addon_performance_messages_shown: HashSet<AddonPerformanceMessageKey>,
    pub talents: crate::lua_api::talent_state::TalentState,
    pub lua_errors: Vec<String>,
    /// Height of the failing function while the error handler runs, or the height that
    /// `SetErrorCallstackHeight` stored.
    pub(crate) error_callstack_height: Option<f64>,
    pub lua_error_records: Vec<LuaErrorRecord>,
    pub lua_error_counts: HashMap<String, usize>,
    pub nil_symbol_accesses: Vec<NilSymbolAccess>,
    pub global_publications: HashSet<(u16, String)>,
    pub secure_global_publications: HashSet<(u16, String)>,
    pub pending_nested_addon_diagnostics: HashMap<u16, LoadDiagnostics>,
    /// Callback errors the client reports only as `LUA_WARNING`, with their
    /// occurrence counts, in first-seen order. `lua-errors` lists them.
    pub lua_warnings: Vec<(String, usize)>,
    pub(crate) pending_warnings: Vec<String>,
    pub(crate) warning_operations: Vec<Vec<String>>,
    pub(crate) xml_intrinsics: HashMap<String, crate::xml::XmlIntrinsic>,
    pub(crate) toc_file_locations: HashMap<String, usize>,
    pub runtime_addon_diagnostics: LoadDiagnostics,
    /// The saved variables of the addons that loaded during the game, until the session save.
    /// `None` without persistence.
    pub(crate) on_demand_saved_variables:
        Option<Box<crate::saved_variables::SavedVariablesManager>>,
    pub(crate) visibility_queue: super::visibility_queue::VisibilityQueue,
    pub(crate) attribute_permissions: super::attribute_permissions::AttributePermissions,
    pub anim_sync_times: HashMap<String, std::time::Duration>,

    /// Explicit host-selected nearest party token; no roster/distance inference.
    #[cfg(feature = "retail-12-0-5")]
    pub nearest_party_member_token: Option<String>,
    /// Host-provided identifiers for the next encounter/M+/PvP entry.
    #[cfg(feature = "retail-12-0-5")]
    pub aura_entry_ids: crate::c_api::aura_entry_ids::AuraEntryIds,
    /// Explicit exact-health knowledge by unit token; absent entries are unknown.
    pub unit_health_knowledge: HashMap<String, bool>,
    pub player: Box<PlayerState>,
    #[cfg(not(feature = "client-wrath"))]
    pub remote_player_identity:
        HashMap<String, crate::c_api::c_player_info_guid::supplemental::RemotePlayerIdentity>,
    pub war_mode: crate::c_api::c_pvp::war_mode::WarModeState,
    pub pvp_talents: crate::c_api::c_spec::PvpTalentState,
    /// Retail GetPvpTalent catalog and state inputs; all maps are host-supplied.
    #[cfg(feature = "retail-12-1-5")]
    pub pvp_talent_tooltip: crate::c_api::c_tooltip_info_pvp_talent::PvpTalentTooltipInputs,
    /// INFERRED host relation from Forever PvP talent IDs to spell IDs; empty by default.
    #[cfg(feature = "client-wowforever")]
    pub forever_pvp_talent_spell_ids: HashMap<i32, u32>,
    pub player_xp: PlayerXpState,
    pub account_type: crate::lua_api::state_types::AccountTypeState,
    pub bind_location: String,
    pub pvp_honor: PvpHonorState,
    pub world: Box<WorldState>,
    pub encounter_policy: crate::c_api::c_instance_encounter::EncounterPolicy,
    pub bag_items: HashMap<(i32, i32), BagItem>,
    pub(crate) new_bag_items: HashSet<(i32, i32)>,
    /// UNKNOWN native branch acceptance; host inputs are empty by default.
    #[cfg(feature = "retail-12-1-5")]
    pub bag_battle_pet_tooltip_acceptance: HashMap<(i32, i32), bool>,
    /// UNKNOWN upstream writer; explicit battle-pet snapshots are empty by default.
    #[cfg(feature = "retail-12-1-5")]
    pub bag_battle_pet_tooltip_snapshots:
        HashMap<(i32, i32), crate::c_api::BattlePetTooltipSnapshot>,
    /// Explicit Retail bag repair quotes; UNKNOWN calculation/writers stay unmodeled.
    /// Empty by default; coordinates refer to the host-supplied bag snapshot.
    pub bag_item_repair_costs: HashMap<(i32, i32), i32>,
    /// Owned-item identity, local equip requests and lock inputs.
    pub item_equip: Box<crate::c_api::item_spell::item_equip::ItemEquipState>,
    /// Host-supplied metadata keyed by item ID, not bag coordinates.
    pub container_item_quests:
        HashMap<u32, crate::c_api::container_quest::ContainerItemQuestMetadata>,
    pub bag_info: HashMap<i32, sim_inventory::BagInfo>,
    pub tracked_recipes: TrackedRecipes,
    pub crafting: Box<CraftingState>,
    pub net_stats: NetStats,
    pub game_clock: GameClock,
    pub store_frame_shown: bool,
    /// The last public store visibility notification, not the actual window state.
    pub store_visibility: crate::c_api::store_public_eligibility::StoreVisibilityObservation,
    /// Host observations; absence is not evidence of an ineligible group.
    pub store_public_eligibility:
        crate::c_api::store_public_eligibility::GroupEligibilityObservations,
    pub timerunning_season_id: Option<u32>,
    pub active_timerunning_season_id: i32,
    #[cfg(modern_retail_api)]
    pub live_event_clicks: Vec<crate::c_api::c_live_event::LiveEventClick>,
    pub timerunning_season_seconds_remaining: u64,
    pub modifier_keys: ModifierKeys,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub modified_clicks: HashMap<String, String>,
    pub pressed_keys: HashSet<String>,
    pub mouse_buttons: MouseButtons,
    /// Accepted `SimulateMouse*` input awaiting the GUI mouse dispatcher.
    #[cfg(feature = "simulated-mouse-input")]
    pub simulated_mouse_inputs:
        VecDeque<crate::lua_api::globals::real::simulate_mouse::SimulatedMouseInput>,
    pub game_rules: Box<GameRulesState>,
    pub credits: crate::c_api::credits::CreditsState,
    pub discord: DiscordState,
    pub player_choice: PlayerChoiceState,
    pub housing_service_enabled: bool,
    pub housing: Box<HousingState>,
    /// Explicit catalog shop product/display records; empty until host-seeded.
    pub catalog_shop_products: crate::c_api::c_catalog_shop_products::CatalogShopProducts,
    /// R75 neutral host inputs; native mode/session writers remain unknown.
    #[cfg(feature = "client-ptr")]
    pub catalog_shop_interaction: crate::c_api::ptr_store_override::CatalogShopInteraction,
    /// One bundle record store; preserves the existing simulator storefront seed.
    pub housing_bundles: crate::c_api::c_housing_bundles::HousingBundles,
    pub pet_battles: PetBattleState,
    pub pet: Box<PetState>,
    pub lfg_list_counts: LfgListCounts,
    pub lfg_applicants: Vec<crate::c_api::c_lfg_list_applicants::Applicant>,
    pub lfg_active_entry: Option<crate::lua_api::state_types::LfgActiveEntry>,
    pub can_use_premade_group: bool,
    /// Supplied premade group finder style, from the documented enum.
    pub premade_group_finder_style: crate::c_api::c_lfg_info::PremadeGroupFinderStyle,
    /// Supplied Mists LFR service availability; None leaves native policy unknown.
    pub lfr_availability: Option<bool>,
    /// Supplied modern raid-finder eligibility and failure reason.
    pub lfr_access: (bool, String),
    /// Whether the click-binding tutorial has been dismissed in this scenario.
    pub click_binding_tutorial_shown: bool,
    /// Explicit inventory slot visibility observations.
    pub visible_inventory_slots: HashMap<i32, bool>,
    /// Inventory slots with supplied secondary-appearance capability.
    pub secondary_transmog_inventory_slots: HashSet<i32>,
    /// Supplied transmog availability; None leaves native policy unknown.
    pub transmog_availability: crate::c_api::transmog_availability::TransmogAvailability,
    /// Supplied spectating scenario; false is a simulator default, not a native observation.
    pub spectating: bool,
    pub account_preferred_play: crate::c_api::account_preferred_play::AccountPreferredPlay,
    pub spectate: crate::c_api::c_spectating_ui::SpectateState,
    #[cfg(not(feature = "client-wrath"))]
    pub survey_cases: crate::lua_api::globals::real::survey_cases::SurveyCases,
    pub(crate) commentator_match: crate::c_api::c_commentator::CommentatorMatch,
    /// Supplied Mists scenario eligibility and failure reason; None leaves policy unknown.
    pub scenario_finder_availability: Option<(bool, String)>,
    /// Supplied Mists active-party minimum; None leaves native policy unknown.
    pub mists_party_min_level: Option<f64>,
    pub lfg_category_info: std::collections::HashMap<i32, LfgCategoryInfo>,
    pub lfg_queue_entries: Vec<crate::lua_api::state_types::collections::LfgQueueEntry>,
    pub lfg_lock_states: Vec<crate::lua_api::state_types::collections::LfgLockState>,
    /// Host-supplied LFG dungeon info rows projected by `C_LFGInfo.GetDungeonInfo`.
    pub(crate) lfg_dungeon_catalog: crate::c_api::lfg_dungeon_catalog::LfgDungeonCatalog,
    pub(crate) group_finder_access: Option<crate::c_api::c_lfg_info::FinderAccess>,
    pub(crate) dungeon_finder_access: Option<crate::c_api::c_lfg_info::FinderAccess>,
    pub lfg_active_categories: std::collections::HashSet<i32>,
    pub(crate) lfg_suspended_players: HashMap<i32, Vec<String>>,
    pub lfg_queued_dungeons: std::collections::HashMap<i32, std::collections::BTreeSet<i32>>,
    /// Comment shown with the player's Dungeon Finder or Raid Browser listing.
    pub lfg_comment: String,
    /// Host-supplied expand-search prompt key and opaque data.
    pub lfg_expand_prompt: Option<(u64, Vec<u8>)>,
    /// Host-supplied inspect response identity and specialization ID.
    pub inspect_specialization_cache: Option<(String, u32)>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) inspect_honor: crate::lua_api::globals::real::inspect_honor::InspectHonor,
    #[cfg(feature = "client-mists")]
    pub(crate) world_pvp_queues: crate::lua_api::globals::real::mists_pvp_queues::WorldPvpQueues,
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) war_games: crate::lua_api::globals::real::war_games::WarGames,
    #[cfg(classic_client_api)]
    pub(crate) classic_inspect: crate::lua_api::globals::real::classic_inspect_pvp::ClassicInspect,
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-mists"
    ))]
    pub(crate) pvp_ratings: crate::c_api::c_pvp::rating_observations::RatingObservations,
    pub lfg_queue_pop_delay_seconds: f64,
    pub lfg_queue_pop_due_at: Option<Instant>,
    pub lfg_active_proposal: Option<LfgProposalState>,
    pub lfg_proposal_encounters: HashMap<i32, Vec<LfgProposalEncounter>>,
    /// Supplied encounter mask and per-row bit selection, read at publication time.
    pub lfg_encounter_masks: HashMap<i32, (u32, Vec<u32>)>,
    pub lfg_random_cooldown_units: std::collections::HashSet<String>,
    pub lfg_activity_groups: Vec<LfgActivityGroupInfo>,
    pub lfg_activities: Vec<LfgActivityInfo>,
    pub lfg_search_text_filter: Option<crate::c_api::c_lfg_list_search::SearchTextFilter>,
    pub lfg_search_result_ids: Vec<u32>,
    pub lfg_advertisement_reports: Vec<u32>,
    pub lfg_search_timer_ids: Vec<u64>,
    pub lfg_applications: Vec<LfgApplication>,
    pub lfg_next_application_id: u64,
    pub lfg_advanced_filter: LfgAdvancedFilter,
    pub lfg_language_filter: std::collections::HashMap<String, bool>,
    #[cfg(feature = "retail-12-1-5")]
    pub lfd_lock_requests: crate::lua_api::globals::real::lfd_lock_requests::LfdLockRequestState,
    pub(crate) lfd_deserter_expiration: Option<f64>,
    pub lfg_roles: LfgRoleSelection,
    /// Account region read by `GetCurrentRegion` and `GetCurrentRegionName`.
    pub current_region: crate::lua_api::globals::real::region::RegionInfo,
    /// Supplied web-ticket state read by `GetWebTicket` (keep-models-87).
    pub(crate) web_ticket: crate::lua_api::globals::real::web_ticket::WebTicketState,
    /// Supplied spirit-release timer read by `GetReleaseTimeRemaining`; `None` when alive.
    pub release_timer: Option<crate::lua_api::globals::real::release_timer::ReleaseTimer>,
    /// Supplied cannot-release effect read by `HasNoReleaseAura`.
    pub no_release_aura: Option<crate::lua_api::globals::real::release_timer::ReleaseTimer>,
    /// LFG role check in progress read by `GetLFGRoleUpdate`; `None` when idle.
    pub lfg_role_check: Option<crate::lua_api::globals::real::lfg_role_check::LfgRoleCheck>,
    /// Most recent local role-check response, not a queue acknowledgement.
    pub lfg_role_check_response: Option<bool>,
    pub lfg_ready_check: crate::lua_api::globals::real::lfg_ready_check::LfgReadyCheck,
    pub(crate) mythic_plus_leaver: bool,
    pub lfd_dungeons: Vec<LfdDungeonInfo>,
    /// Host-supplied LFG tooltip reward cache; empty and not ready by default.
    pub lfg_tooltip_rewards_ready: bool,
    pub lfg_tooltip_reward_groups: Vec<LfgTooltipRewardGroup>,
    #[cfg(group_finder_api)]
    pub lfg_boot_proposal: Option<LfgBootProposal>,
    #[cfg(group_finder_api)]
    pub(crate) lfg_completion: Option<crate::lua_api::globals::real::lfg_completion::Completion>,
    #[cfg(group_finder_api)]
    pub(crate) lfd_shortage_offers:
        HashMap<(i32, u8), crate::lua_api::globals::real::lfd_role_shortage::Offer>,
    pub(crate) lfd_role_restrictions: std::collections::BTreeMap<u32, [bool; 3]>,
    pub lfd_enabled_dungeons: std::collections::HashMap<i32, bool>,
    pub lfd_collapsed_headers: HashMap<i32, bool>,
    pub lfd_random_members: HashMap<i32, Vec<i32>>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) active_client_scenes: HashSet<crate::c_api::c_client_scene::SceneType>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) quest_session: crate::c_api::c_quest_session::QuestSession,
    pub photo_sharing_authorized: bool,
    pub photo_sharing_enabled: bool,
    /// Tutorials that the player saw (`IsTutorialFlagged`). Each one is also triggered.
    pub tutorial_flags: HashSet<u32>,
    /// The flagged tutorials in the order in which the player saw them. `ClearTutorials` flags
    /// without an entry here.
    pub seen_tutorial_order: Vec<u32>,
    /// Tutorials that `TriggerTutorial` does not start again.
    pub triggered_tutorials: HashSet<u32>,
    pub wowlabs: WowLabsState,
    pub archaeology: ArchaeologyState,
    pub arrow_callouts: ArrowCalloutState,
    pub gardenweald: GardenwealdState,
    pub viewed_artifact: ViewedArtifactState,
    pub artifact_relic_items: HashSet<i32>,
    pub quest_log: Vec<u32>,
    pub quest_log_entries: Box<QuestLogState>,
    pub super_track: crate::c_api::c_super_track::SuperTrackState,
    /// Whether the supplied navigation frame is currently available to the UI.
    pub navigation_frame_active: bool,
    /// Explicit ordinary-watch metadata; seeded once, not derived on every query.
    pub quest_watch_types: HashMap<i32, crate::c_api::QuestWatchType>,
    /// Explicit eligible IDs, independent of world-quest classification.
    pub quest_war_mode_eligibility: std::collections::HashSet<i32>,
    /// Selected rich offer snapshot; survives gossip closure until accepted/cancelled.
    pub pending_quest_offer: Option<QuestLogEntry>,
    pub quest_choice_id: Option<u32>,
    pub quest_choice_response_id: Option<u32>,
    pub quest_poi_map_id: Option<i32>,
    pub selected_quest_log_id: Option<u32>,
    /// Ready server-supplied quest reward spell candidates, in source order.
    pub quest_reward_spell_cache: std::collections::HashMap<u32, Vec<u32>>,
    pub quest_reward_spell_info: std::collections::HashMap<
        (u32, u32),
        crate::c_api::quest_reward_spells::QuestRewardSpellInfo,
    >,
    /// Current detail quest and its three supplied spell slots.
    pub quest_detail_reward_spells: Option<(u32, [u32; 3])>,
    /// Explicit host quest favor records and nil-query context; empty by default.
    #[cfg(feature = "retail-12-0-5")]
    pub quest_favor: crate::c_api::c_quest_info_system::QuestFavorState,
    /// Host-flagged quests whose expiration warning uses the critical threshold.
    pub quest_short_expiration_warnings: HashSet<u32>,
    pub abandon_quest_id: Option<u32>,
    /// Unique tracked IDs in insertion order, shared by legacy tracking globals.
    pub tracked_achievements: Vec<i32>,
    /// Supplied legacy trainer visibility: available, unavailable, used.
    #[cfg(feature = "client-wrath")]
    pub wrath_trainer_filters: [bool; 3],
    /// INFERRED R88cn: pending target-spell metadata supplied by the simulator host.
    pub(crate) pending_target_spell: Box<crate::c_api::target_spell::PendingTargetSpell>,
    pub(crate) world_map_spell:
        Option<crate::lua_api::globals::real::quest_spell_target::WorldMapSpell>,
    /// Host inputs for Forever 70532; other profiles do not publish these probes.
    pub forever_startup: Box<crate::c_api::forever_startup::StartupInputs>,
    #[cfg(feature = "client-wowforever")]
    pub(crate) tutorial_start_choices: Vec<bool>,
    /// Host-supplied promotion state for the declared `C_ExternalEventURL` namespace.
    pub external_event_url: crate::c_api::external_event_url::ExternalEventUrlState,
    pub bank_frame_open: bool,
    pub guild_bank_frame_open: bool,
    pub bank_purchased_slots: i32,
    /// A classic `PurchaseSlot` request that the server has not answered yet.
    pub(crate) bank_slot_purchase_pending: bool,
    pub guild_bank_money: i64,
    pub guild_bank_withdraw_money_remaining: i64,
    pub guild_bank_can_repair: bool,
    pub guild_bank_tab_cost: i64,
    pub guild_bank_text: HashMap<i32, String>,
    pub current_guild_bank_tab: i32,
    pub guild_bank_items: HashMap<(i32, i32), BagItem>,
    pub guild_bank_tabs: Vec<GuildBankTab>,
    pub merchant_frame_open: bool,
    pub merchant_npc: Option<MerchantNpcIdentity>,
    pub merchant_repair_capable: bool,
    /// Supplied result of the merchant faction and race checks; None gives no discount.
    pub merchant_repair_discount: Option<crate::c_api::merchant_repair::RepairDiscount>,
    /// INFERRED R88dx host input; false is the sell-all-junk feature default.
    pub merchant_sell_all_junk_feature_enabled: bool,
    pub tabard_frame_open: bool,
    pub(crate) tabard_vendor: crate::lua_api::globals::real::tabard_vendor::TabardVendorState,
    pub trainer_frame_open: bool,
    pub socket_frame_open: bool,
    pub loot_frame_open: bool,
    pub legacy_loot_mode: bool,
    pub guild_registrar_open: bool,
    pub pet_stables_open: bool,
    /// Supplied modern observations; None does not invent native initial membership.
    pub stable_active_pets: Option<Vec<crate::c_api::c_stable_info::active_list::PetInfo>>,
    /// Missing key is unknown; None is an explicit empty slot observation.
    pub stable_pet_slots: HashMap<u32, Option<crate::c_api::c_stable_info::active_list::PetInfo>>,
    /// Pet stable slots bought (`GetNumStableSlots`).
    #[cfg(any(feature = "client-wrath", classic_client_api))]
    pub stable_slots: u32,
    #[cfg(any(feature = "client-wrath", classic_client_api))]
    pub selected_stable_pet: Option<u32>,
    /// Supplied specialization catalog; None is not an observed empty list.
    pub stable_pet_spec_infos:
        Option<Vec<crate::c_api::c_stable_info::pet_spec_infos::PetSpecInfo>>,
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    pub allow_recent_allies_see_location: bool,
    #[cfg(modern_retail_api)]
    pub stable_reads: crate::c_api::c_stable_info::forever::StableReadState,
    /// Server dialogs opened by host inputs (item text, petitions, instance locks).
    #[cfg(feature = "interaction-dialogs")]
    pub interaction_dialogs: crate::lua_api::globals::real::interaction_dialogs::DialogState,
    /// Trade request the player has open (`real/player_requests.rs`).
    pub player_requests: crate::lua_api::globals::real::player_requests::PlayerRequests,
    /// `/chatlog` and `/combatlog` toggles (`real/session_logging.rs`).
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub session_logging: crate::lua_api::globals::real::session_logging::SessionLogging,
    pub merchant_items: Vec<u32>,
    /// INFERRED R88dx: selected legacy merchant filter; zero is the all-items default.
    pub merchant_filter: i32,
    /// INFERRED R88dx: optional refundability keyed by the source offer slot.
    pub merchant_item_refundable: HashMap<u32, bool>,
    /// R88k.2 native item identities, counts and default-empty purchase records.
    pub purchase_inputs: crate::c_api::container_purchase::PurchaseInputs,
    /// R88k.1 accepted candidate/link inputs; native filter writers stay unknown.
    pub inventory_candidates:
        crate::lua_api::globals::real::inventory_candidates::InventoryCandidates,
    /// Explicit R88l.2 link/selection seams, keyed by existing merchant slot.
    pub merchant_links: crate::lua_api::globals::real::merchant_item_link::MerchantLinks,
    /// Explicit extended-cost records keyed by zero-based merchant slot; a
    /// missing key is not an observed record (decomp Round 6 §2b).
    pub merchant_offer_costs: HashMap<u32, MerchantCostRecord>,
    /// R88i.5 scenario categories keyed by zero-based offer slot; no key is category0.
    pub merchant_offer_categories: HashMap<u32, i32>,
    /// Explicit category-1 ItemSparse records; absence remains unobserved.
    pub merchant_item_requirements: HashMap<u32, MerchantItemRequirement>,
    /// INFERRED player rating mapping keyed by signed cost-record mode.
    pub merchant_player_ratings: HashMap<i32, i32>,
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
    pub merchant_currencies: Vec<i32>,
    pub merchant_buyback_items: Vec<crate::lua_api::globals::real::merchant_buyback::BuybackItem>,
    pub loot_slots: Vec<LootSlot>,
    pub(crate) loot_claimed_slots: HashSet<usize>,
    pub last_loot_roll_choice: Option<i32>,
    pub auction_browse_items: Vec<u32>,
    pub loot_method: LootMethodState,
    pub loot_history: LootHistoryState,
    #[cfg(classic_client_api)]
    pub(crate) classic_loot_history: crate::c_api::classic_loot_history::ClassicLootHistory,
    pub gossip: Box<GossipState>,
    pub torghast: TorghastState,
    pub titles: Vec<String>,
    pub title_display_formats: HashMap<i32, String>,
    pub current_title: i32,
    pub shapeshift_forms: Vec<ShapeshiftForm>,
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) runes: crate::lua_api::globals::real::runes::Runes,
    pub shapeshift_cooldowns: HashMap<i32, SpellCooldownState>,
    pub pet_actions: Vec<PetActionSlot>,
    pub glyph: GlyphState,
    pub currency_info: HashMap<i32, CurrencyInfo>,
    /// Explicit `CurrencyTypes` flags and local-record presence for Retail tooltips.
    pub currency_tooltip_inputs:
        HashMap<i32, crate::c_api::c_tooltip_info_currency::CurrencyTooltipInputs>,
    /// Explicit Wrath-only legacy categories; modern currency queries do not read this.
    pub wrath_currency: super::super::globals::real::wrath_currency::CurrencyListState,
    #[cfg(any(modern_retail_api, feature = "client-mists"))]
    pub currency_list: crate::c_api::currency_list::CurrencyListState,
    /// Explicit (War Mode applies, limit once per tooltip) flags; no inferred catalog.
    pub currency_war_mode_bonus: HashMap<i32, (Option<bool>, Option<bool>)>,
    /// Explicit immediate reputation grants; no inferred currency/faction catalog.
    pub currency_faction_grants: HashMap<i32, i32>,
    /// Native currency-link destination buffer: empty until one link is built, and
    /// republished verbatim for an id the builder cannot resolve (decomp Round 2 Q1.c).
    pub currency_link_buffer: String,
    /// Explicit transfer activity; query input only, not a transaction lifecycle.
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    pub currency_transfer_in_progress: bool,
    /// Explicit item-to-mount identities; independent of journal records or ownership.
    pub mount_item_relations: HashMap<i32, i32>,
    pub equipment_manager: EquipmentManagerState,
    pub maps: HashMap<i32, MapData>,
    #[cfg(feature = "client-wowforever")]
    pub map_area_names: HashMap<i32, String>,
    pub(crate) map_highlights: HashMap<i32, Vec<crate::c_api::c_map::highlights::Region>>,
    pub(crate) map_highlight_pulses: HashMap<i32, crate::c_api::c_map::highlights::Pulse>,
    pub soulbind_view: crate::c_api::c_soulbind_tree::SoulbindView,
    pub runeforge_availability: crate::c_api::c_legendary_crafting::RuneforgeAvailability,
    #[cfg(modern_retail_api)]
    pub(crate) obliterum: crate::c_api::c_obliterum::ObliterumState,
    /// The sound of the last accepted quest, until the interface plays it.
    #[cfg(modern_retail_api)]
    pub(crate) auto_accept_quest_sound: Option<u32>,
    pub chromie_campaigns: Vec<crate::c_api::c_chromie_time::ChromieCampaign>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub contribution_collectors: crate::c_api::c_contribution_collector::ContributionCollectorState,
    pub vignettes: crate::c_api::vignette_info::VignetteState,
    pub taxi_map: crate::c_api::c_taxi_map::TaxiMapState,
    /// Existing simulator selection, scoped to the current Lua UI lifetime.
    pub(crate) quest_log_selected_map_id: Option<f64>,
    /// INFERRED session-only storage because waypoint ownership/persistence are UNKNOWN.
    pub(crate) user_waypoint: Option<crate::c_api::c_map::UserWaypoint>,
    /// Explicit per-map hideIcons input; absence is not a native unknown-ID claim.
    pub map_display_hide_icons: HashMap<i32, bool>,
    /// Explicit bounty-set membership in supplied order; no inferred/default catalog.
    pub bounty_set_maps: HashMap<i32, Vec<i32>>,
    pub achievements: HashMap<i32, AchievementInfo>,
    /// INFERRED: defaults true. R88dq (native evidence pending).
    pub can_show_achievement_ui: bool,
    pub achievement_eligibility: AchievementEligibilityInputs,
    /// Explicit supplied relations; no native catalog or inferred chain.
    pub achievement_superceding: HashMap<i32, Vec<i32>>,
    pub calendar_now: crate::c_api::c_calendar::CivilDateTime,
    pub(crate) weekly_reset_schedule: crate::c_api::c_date_and_time::WeeklyResetSchedule,
    pub(crate) date_and_time_observation: crate::c_api::c_date_and_time::DateAndTimeObservation,
    /// Supplied game-world daylight observation, independent of civil time.
    #[cfg(modern_retail_api)]
    pub(crate) is_day_time: bool,
    pub calendar_displayed_month: crate::c_api::c_calendar::DisplayedMonth,
    pub calendar_next_club_id: Option<u64>,
    pub calendar_club_events:
        Vec<crate::c_api::c_calendar::day_event_record::CalendarDayEventRecord>,
    pub calendar_event_types:
        Vec<crate::c_api::c_calendar::event_types::CalendarEventTypeDisplayInfo>,
    pub calendar_context_policy: crate::c_api::c_calendar::CalendarContextPolicy,
    pub calendar_opened_selection: Option<crate::c_api::c_calendar::CalendarSelection>,
    pub calendar_context_selection: Option<crate::c_api::c_calendar::CalendarSelection>,
    pub calendar_guild_selections: Vec<crate::c_api::c_calendar::CalendarSelection>,
    pub calendar_pending_invite_event_ids: HashSet<String>,
    pub calendar_texture_lists: [Vec<crate::c_api::c_calendar::CalendarTextureRecord>; 2],
    pub calendar_clipboard:
        Option<crate::c_api::c_calendar::day_event_record::CalendarDayEventRecord>,
    /// Explicit event identity positions; default records are simulator demo data.
    pub calendar_event_indices: HashMap<i32, crate::c_api::c_calendar::CalendarEventIndexInfo>,
    /// Host storage keyed by (offset_months, month_day); Vec order gives dense positions.
    /// Key widths and ordering policy do not establish native argument bounds.
    pub calendar_day_events: HashMap<
        (i32, u32),
        Vec<crate::c_api::c_calendar::day_event_record::CalendarDayEventRecord>,
    >,
    pub achievement_guild_rep: HashMap<i32, AchievementGuildRep>,
    pub achievement_statistics: HashMap<i32, AchievementStatistic>,
    pub achievement_comparison_unit: Option<String>,
    pub achievement_comparison_data: AchievementComparisonData,
    pub guild_achievement_members: HashMap<i32, Vec<String>>,
    pub achievement_search: AchievementSearchState,
    pub focused_achievement: Option<i32>,
    pub area_pois: HashMap<i32, AreaPoiInfo>,
    pub bnet_friends: Vec<BnetFriend>,
    /// INFERRED — R88g2 (native evidence pending): account of the selected Battle.net friend.
    /// The getter gives its current 1-based index.
    pub bnet_selected_friend_id: Option<i32>,
    pub legacy_bnet: Box<crate::lua_api::state_types::LegacyBattleNet>,
    /// INFERRED local identity supplied to legacy `BNGetInfo` consumers.
    #[cfg(modern_retail_api)]
    pub player_bnet_info: crate::lua_api::state_types::PlayerBattleNetInfo,
    /// Whether a local Battle.net account record was supplied for legacy getters.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub player_bnet_account_present: bool,
    /// Supplied connection-mode and connectivity gates for legacy globals.
    #[cfg(any(
        feature = "retail-12-1-5",
        feature = "client-wowforever",
        feature = "client-wrath"
    ))]
    pub bnet_connection: crate::lua_api::state_types::BattleNetConnectionState,
    /// INFERRED account feature state supplied to Retail/Forever social consumers.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub bnet_account_features: crate::lua_api::state_types::BattleNetAccountFeatures,
    pub bnet_friend_invites: Vec<BnetFriendInvite>,
    /// Pending outgoing requests (recipient, optional request text), not incoming invites.
    pub bnet_outgoing_friend_requests: Vec<(String, String)>,
    pub bnet_appear_offline: bool,
    /// INFERRED local broadcast input; no network service or persistence.
    pub bnet_custom_message: String,
    pub social_friends: Vec<SocialFriend>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub friend_list_manager_available: bool,
    /// INFERRED host-supplied ignore rows of the FriendsFrame.
    pub social_ignores: Vec<String>,
    /// Supplied ignored character GUIDs; not derived from the name projection.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub social_ignored_guids: HashSet<String>,
    /// INFERRED host-supplied Battle.net block rows of the FriendsFrame.
    pub bnet_blocked_entries: Vec<BnetBlockedEntry>,
    /// Selected ignore identity; None means no supplied selection.
    pub selected_social_ignore: Option<String>,
    /// Friend name chosen by `C_FriendList.SetSelectedFriend`.
    pub selected_social_friend: Option<String>,
    /// Selected Battle.net block identity; None means no supplied selection.
    pub selected_bnet_block: Option<i32>,
    pub social_restrictions: SocialRestrictionsState,
    pub restricted_actions: [u8; 6],
    pub restricted_actions_natural: [bool; 6],
    pub restriction_chat_client_flag: bool,
    pub restriction_map_matches: bool,
    /// True while ADDON_RESTRICTION_STATE_CHANGED is being dispatched.
    pub restricted_actions_dispatching: bool,
    /// Wrath selection retains identity when the display projection changes.
    #[cfg(feature = "client-wrath")]
    pub selected_friend_guid: Option<String>,
    pub auction_browse_results: Vec<AuctionBrowseResult>,
    pub auction_replicate_items: Vec<AuctionReplicateItem>,
    pub auction_owned: Vec<OwnedAuction>,
    /// Items moved from player inventory for locally posted auctions.
    pub auction_posted_items: HashMap<i32, BagItem>,
    pub auction_bids: Vec<BidAuction>,
    pub auction_item_searches: ::std::collections::HashMap<ItemSearchKey, ItemSearchResults>,
    pub auction_commodity_searches: ::std::collections::HashMap<i32, CommoditySearchResults>,
    pub auction_sell_search_results: ::std::collections::HashMap<ItemSearchKey, ItemSearchResults>,
    pub auction_last_browse_query: Option<BrowseQuery>,
    pub auction_queued_browse_query: Option<BrowseQuery>,
    pub auction_favorites: HashSet<ItemSearchKey>,
    pub auction_sell_quote: Option<AuctionSellQuote>,
    pub auction_sell_item: Option<BagItem>,
    /// Sort, query and tab state of the classic auction frames.
    pub legacy_auction: LegacyAuctionState,
    pub selected_auction_list: i32,
    pub selected_auction_bidder: i32,
    pub selected_auction_owner: i32,
    pub auction_index: HashMap<i64, AuctionRowInfo>,
    pub commodity_purchase_quote: Option<CommodityPurchaseQuote>,
    pub(crate) auction_commodity_reply_queued: bool,
    pub(crate) auction_item_purchase_replies: Vec<(i64, ItemSearchKey)>,
    pub auction_throttle_ready: bool,
    pub auction_should_auto_populate_price: bool,
    pub wow_token: Box<WowTokenState>,
    pub mythic_plus: MythicPlusState,
    pub player_expansion_level: i32,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub character_creation: Box<crate::c_api::c_character_creation_submit::CharacterCreationState>,
    /// None preserves the temporary collector; Some publishes host records (R79).
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub character_customizations:
        Option<Vec<crate::c_api::c_character_creation_customizations::Category>>,
    /// Selected customization choices, keyed by race ID and sex.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub customization_selections:
        HashMap<(i64, i64), crate::c_api::c_character_creation_customizations::Selection>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub customization_memory: Box<crate::c_api::c_character_creation_customizations::ChoiceMemory>,
    /// Byte copied from Forever's Glue feature-status update.
    pub name_reservation_feature_status: u8,
    /// Names that a client data list holds, which the text does not show.
    pub character_create_name_validation:
        HashMap<String, crate::c_api::c_character_creation_naming::NameListMatch>,
    /// Name of the availability request that has no result yet.
    pub character_create_name_check: Option<Vec<u8>>,
    #[cfg(feature = "client-ptr")]
    pub ptr_character_creation:
        crate::c_api::c_character_creation_submit_ptr::PtrCharacterCreationState,
    /// Host inputs for starting-zone choices; defaults do not claim native initialization.
    pub character_create_starting_zone_choices:
        crate::c_api::c_character_creation::StartingZoneChoicesInput,
    /// Current character-create model facing in normalized radians.
    pub character_create_facing_radians: f32,
    /// Supplied beginner-mode decision for Glue character creation.
    pub character_create_beginner_mode: bool,
    /// Supplied character-creation race blocks, keyed by race ID.
    pub character_create_blocked_races: std::collections::BTreeMap<i64, String>,
    /// Supplied achievement requirement text, keyed by (race ID, class ID).
    pub character_create_class_requirements: HashMap<(i64, i64), Vec<String>>,
    /// Host-provided ordered allied race unlock requirements.
    pub character_create_allied_race_requirements: HashMap<i64, Vec<String>>,
    /// Selected race and class in the character creation scene.
    pub character_create_selected_race_id: i64,
    pub character_create_selected_class_id: i64,
    pub character_create_reset: crate::c_api::c_character_creation::CreationResetInput,
    /// Supplied racial traits for character creation, keyed by race ID.
    pub character_create_racial_abilities:
        HashMap<i64, crate::c_api::c_character_creation::CreationRacialAbilities>,
    /// Selected sex in the character creation scene (Enum.UnitSex).
    pub character_create_selected_sex: i64,
    /// Selected character creation type (Enum.CharacterCreateType).
    pub character_create_type: i64,
    /// Selected creation season, distinct from the active account season.
    pub character_create_timerunning_season: Option<i64>,
    /// Supplied eligible race records, keyed by class ID.
    pub character_create_valid_races:
        HashMap<i64, Vec<crate::c_api::c_character_creation::ClassRaceInput>>,
    /// Supplied default background model ID for character creation.
    pub character_create_background_model: u32,
    /// Model alpha stored by C_CharacterCreation.SetModelAlpha (VERIFIED clamp+readback).
    pub character_create_model_alpha: f32,
    /// Ordered host-supplied template names and descriptions.
    pub character_create_templates: Vec<(String, String)>,
    /// Host-supplied current and mandatory template selections in Glue.
    pub character_create_using_template: bool,
    pub character_create_forcing_template: bool,
    /// Independent host-supplied creation restrictions for Glue service eligibility.
    pub character_create_new_player_restricted: bool,
    pub character_create_trial_account_restricted: bool,
    /// Host-supplied race IDs with an altered character-create model.
    pub character_create_altered_form_races: HashSet<i64>,
    /// Stored Glue character-create altered-form choice.
    pub character_create_viewing_altered_form: bool,
    /// Selected character-create camera profile; no visual 3D effect is rendered.
    pub character_create_blur_enabled: bool,
    /// Stored Glue character-create zoom; camera profiles are not rendered.
    pub character_create_camera_zoom: i32,
    /// Whether the player changed the zoom; `ZoomCamera` sets it.
    pub character_create_camera_zoom_is_custom: bool,
    /// Host-supplied facing in degrees, keyed by selected character-create race/sex IDs.
    pub character_create_default_facing_by_race_sex: HashMap<(i64, i64), f64>,
    #[cfg(feature = "client-wowforever")]
    pub(crate) login_subregions: crate::c_api::c_login::subregions::SubRegions,
    /// Host-supplied district IDs offered on the selection screen, in display order.
    #[cfg(feature = "client-wowforever")]
    pub(crate) available_super_district_ids: Vec<i32>,
    /// Host-supplied superdistrict records, keyed by native ID.
    pub super_district_info_by_id: HashMap<i32, crate::c_api::c_district_utils::SuperDistrictInfo>,
    /// Currently selected superdistrict ID; native clear/start/reset value is zero.
    pub selected_super_district_id: i32,
    pub character_services: CharacterServicesState,
    pub auth_challenge: crate::c_api::c_auth_challenge::AuthChallengeState,
    /// INFERRED GetTime-clock inputs for class-trial character consumers (R88en (native evidence pending)).
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) class_trial: crate::c_api::c_class_trial::ClassTrialState,
    pub shared_character_services:
        crate::c_api::c_shared_character_services::SharedCharacterServicesState,
    pub trial_boost_level: crate::c_api::c_character_creation_trial_boost::TrialBoostLevelState,
    pub scenario: ScenarioState,
    /// Host-supplied scenario presentation, independent of stage updates.
    pub scenario_presentation:
        Box<crate::lua_api::state_types::mythic_plus_scenario::ScenarioPresentation>,
    pub death_recaps: Vec<DeathRecapEntry>,
    /// Host-supplied `C_DeathInfo.GetSelfResurrectOptions` records.
    pub self_resurrect_options: Vec<crate::c_api::c_death_info::SelfResurrectOption>,
    pub resurrection_blocked: bool,
    pub chat_bubbles: Vec<ChatBubble>,
    pub summon_request: SummonRequestState,
    #[cfg(not(client_map_tables))]
    pub player_map_position: (f64, f64),
    #[cfg(client_map_tables)]
    pub player_world_position: crate::c_api::c_map::PlayerWorldPosition,
    pub factions: Vec<FactionEntry>,
    pub selected_faction_index: i32,
    pub watched_faction_index: i32,
    /// The reputation slot that the Mists player watches.
    #[cfg(feature = "client-mists")]
    pub watched_reputation_slot: Option<i16>,
    /// Requests of `SetWatchedFactionIndex` that the server did not answer yet, oldest first:
    /// a reputation slot on Mists (-1 clears), a faction ID on the other clients (0 clears).
    #[cfg(not(modern_retail_api))]
    pub(crate) watched_faction_requests: VecDeque<i32>,
    /// Explicit map observations, visible only while is_active_battlefield is true.
    pub battlefield_vehicles: ::std::collections::HashMap<
        i32,
        Vec<crate::c_api::c_pvp::battlefield_vehicles::BattlefieldVehicle>,
    >,
    pub pvp_match_observations: crate::c_api::c_pvp::match_observations::MatchObservations,
    /// Highest slot ID given out; 0 before the first queue. VERIFIED for Mists (answer 250).
    /// INFERRED: the end of a queue does not lower it.
    pub max_battlefield_id: i32,
    pub battlefield_queue: BattlefieldQueue,
    pub battlemaster_offer: BattlemasterOffer,
    pub chat_channels: Vec<ChatChannel>,
    pub pending_chat_channel_invites: HashSet<String>,
    pub(crate) selected_display_channel: Option<String>,
    pub(crate) chat_display_headers:
        Vec<crate::lua_api::globals::real::display_channels::ChatDisplayHeader>,
    pub macros: Vec<MacroInfo>,
    pub macro_icons: MacroIconInputs,
    pub(crate) macro_run: crate::lua_api::globals::spell_macro_verbs::MacroRun,
    pub chat_windows: ::std::collections::HashMap<i32, ChatWindow>,
    /// Supplied count of reserved chat windows (INFERRED). Fixed reservations precede free slots.
    pub chat_reserved_windows: u32,
    /// User color changes only; defaults come from the native tables.
    pub chat_type_colors: ::std::collections::HashMap<String, (f32, f32, f32)>,
    /// Chat types the user set to color names by class.
    pub chat_type_class_colors: ::std::collections::HashSet<String>,
    pub pending_duel: Option<String>,
    pub pending_resurrect: Option<String>,
    pub corpse_available: bool,
    /// Supplied corpse coordinates by UI map; never inferred from player position.
    pub corpse_map_positions: HashMap<i32, (f64, f64)>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub death_release_positions: HashMap<i32, (f64, f64)>,
    pub active_trade: Option<TradeState>,
    pub(crate) current_arena_season: u32,
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) pvp_request_bursts: crate::lua_api::globals::real::pvp_requests::PvpRequestBursts,
    pub(crate) channel_password_replies: ::std::collections::VecDeque<
        crate::lua_api::globals::real::display_channels::ChannelPasswordReply,
    >,
    /// Host-supplied trade-money pickup restriction result.
    pub pickup_trade_money_restricted: bool,
    /// INFERRED secure transfer housing quote, supplied only when a quote exists.
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    pub secure_transfer: Option<crate::c_api::secure_transfer::SecureTransferInputs>,
    pub open_panels: ::std::collections::HashSet<String>,
    pub is_party_lfg: bool,
    /// Host-supplied LFG party slot and its category, independent of current instance.
    pub party_lfg_slot: Option<(i32, i32)>,
    #[cfg(group_finder_api)]
    pub lfg_backfill_dungeon_rows: HashMap<i32, crate::c_api::c_lfg_info::BackfillDungeonRow>,
    #[cfg(group_finder_api)]
    pub party_lfg_observations: crate::c_api::c_lfg_info::LfgPartyObservations,
    pub everyone_assistant: bool,
    /// INFERRED explicit per-member roles; empty by default, names match roster identity.
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wrath"))]
    pub party_assistants: HashSet<String>,
    #[cfg(feature = "retail-12-0-7")]
    pub party_assistant_exclusions: HashSet<String>,
    /// INFERRED explicit restriction input; false, not inferred from combat or rank.
    #[cfg(feature = "retail-12-0-7")]
    pub party_operations_restricted: bool,
    /// Explicit non-home category GUID membership; empty default, no invented GUIDs.
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
    pub party_category_guids: HashMap<i32, HashSet<String>>,
    /// Supplied per-category flags on resolved units, separate from group membership.
    #[cfg(feature = "retail-12-1-5")]
    pub party_category_unit_flags: HashMap<i32, HashSet<String>>,
    /// Explicit solo-entry inputs; incomplete payload never publishes GROUP_FORMED.
    #[cfg(feature = "retail-12-0-7")]
    pub solo_follower_dungeon: bool,
    #[cfg(feature = "retail-12-0-7")]
    pub solo_group_category: Option<i32>,
    #[cfg(feature = "retail-12-0-7")]
    pub solo_group_guid: Option<String>,
    /// INFERRED identity latch reset on observed exit, not a server formation epoch.
    #[cfg(feature = "retail-12-0-7")]
    pub(crate) solo_group_last: Option<(i32, String)>,
    /// Explicit optional display role by existing player/party GUID; unset by default.
    pub(crate) unit_roles:
        HashMap<String, Option<crate::lua_api::globals::real::unit_roles_assignment::UnitRole>>,
    /// INFERRED Forever raid assignments keyed by roster name and assignment token.
    pub(crate) raid_assignments: std::collections::HashSet<(String, String)>,
    pub party_leader_index: Option<usize>,
    pub player_raid_subgroup: Option<u8>,
    pub ready_check: ReadyCheckState,
    pub voice_chat: VoiceChatState,
    pub(crate) voice_active_guids: std::collections::HashSet<String>,
    /// Explicit (unit token, channel mode) legacy presentation inputs.
    #[cfg(feature = "client-wrath")]
    pub legacy_unit_voice:
        HashMap<(String, String), crate::lua_api::globals::real::wrath_voice::LegacyUnitVoice>,
    /// Supplied community voice channels; Forever uses the documented empty default.
    #[cfg(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever",
        classic_client_api
    ))]
    pub voice_channels: Vec<crate::c_api::c_voice_chat_channels::VoiceChannel>,
    #[cfg(feature = "lfg-endgame-edit-policy")]
    pub lfg_endgame_policy: crate::c_api::c_lfg_list_policy::EndgameEditPolicy,
    /// Host-supplied arena opponents by `arenaN` token; empty outside an arena.
    pub arena_opponents: HashMap<String, crate::c_api::c_pvp::ArenaOpponent>,
    #[cfg(not(feature = "client-wrath"))]
    pub arena_crowd_control: HashMap<String, crate::c_api::c_pvp_crowd_control::CrowdControlWindow>,
    /// Arena crowd-control removal spell by unit GUID (`A_Admin.SetArenaCrowdControl`).
    #[cfg(not(feature = "client-wrath"))]
    pub arena_crowd_control_spells:
        HashMap<String, crate::c_api::c_pvp_crowd_control::CrowdControlRemover>,
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    pub hidden_spell_item_enchantments: std::collections::HashSet<u32>,
    pub bnet_presence: crate::c_api::c_battle_net::Presence,
    /// Accepted public SpeakText requests in call order; no audio playback.
    #[cfg(any(
        feature = "retail-12-0-5",
        feature = "client-wowforever",
        classic_client_api
    ))]
    pub voice_chat_speak_requests: Vec<crate::c_api::c_voice_chat_speak::SpeakTextRequest>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) tts_language_proficiency:
        HashMap<i32, crate::c_api::c_tts_settings::LanguageProficiency>,
    /// Accepted CAA speech requests; no synthesized audio is produced.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub combat_audio_speak_requests:
        Vec<crate::c_api::c_voice_chat_speak::CombatAudioAlertSpeakTextRequest>,
    /// Next CAA utterance identity, local to this simulated environment.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub next_combat_audio_utterance_id: u32,
    /// Completion events held until a later `process_timers` tick.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub pending_combat_audio_utterance_ids: std::collections::VecDeque<u32>,
    /// `C_VoiceChat.StopSpeakingText` calls; no playback is modeled to stop.
    pub voice_chat_speak_stop_count: u32,
    /// Whether the account accepted the social contract (default: established account).
    pub social_contract_accepted: bool,
    /// Current `C_Container.SetItemSearch` text; empty means no search.
    pub item_search_text: String,
    /// Bag cleanup preferences set through `C_Container`.
    pub container_preferences: crate::c_api::container_preferences::ContainerPreferences,
    /// Ordered `C_AchievementTelemetry` reports.
    pub achievement_telemetry:
        Vec<crate::c_api::c_achievement_telemetry::AchievementTelemetryEvent>,
    pub wrath_spell_slots: crate::lua_api::globals::real::wrath_spell_slots::SpellSlots,
    pub wrath_spell_selection: (Option<u32>, Option<u32>),
    pub known_spells: ::std::collections::HashSet<u32>,
    /// The spells of the imported action bars. The captured character knew them, so the player
    /// knows them too, but his spell book does not list them. A class change keeps them.
    pub imported_bar_spells: ::std::collections::HashSet<u32>,
    /// Classification from `A_Admin.SetSpellTargeting`; it wins over the spell table.
    pub supplied_spell_targeting:
        ::std::collections::HashMap<u32, crate::c_api::c_spell::SpellTargeting>,
    /// Explicit host booleans; only Retail/PTR publish the query, never inferred.
    pub item_dressability: HashMap<u32, bool>,
    /// Family values supplied for cached item records; absence means cache miss.
    pub item_families: HashMap<u32, u32>,
    /// Supplied ItemChildEquipment rows, indexed by parent item ID.
    pub item_children: HashMap<u32, Vec<crate::c_api::item_spell::item_child::ItemChildEquipment>>,
    /// Derived item-specialization record cache, keyed by item ID and player-level band.
    pub item_spec_records: HashMap<(u32, u8), crate::c_api::item_spell::item_spec::ItemSpecRecord>,
    /// Supplied set-name rows for the Forever catalog.
    pub item_set_names: HashMap<u32, String>,
    /// Supplied native spell-eligibility outcomes for an item and selected use spell.
    pub item_use_eligibility: HashMap<(u32, u32), bool>,
    /// Supplied alternate power bar identifier for item resource checks.
    pub item_use_power_bar_id: Option<u32>,
    /// Owned identity of the item awaiting a use confirmation (WM44-C).
    pub pending_item_use: Option<u64>,
    pub item_confirmations: crate::c_api::item_spell::item_confirmations::ItemConfirmationState,
    pub(crate) limited_currency_items:
        HashMap<u32, crate::c_api::item_spell::limited_currency::LimitedCurrencyItem>,
    pub(crate) item_reward_classifications: HashMap<u32, (bool, bool)>,
    pub scrapping_machine_name: String,
    pub(crate) scrapping_selection: crate::c_api::c_scrapping_machine::ScrappingSelection,
    pub owned_item_context:
        HashMap<u64, crate::c_api::item_overlay::owned_context::OwnedItemContext>,
    pub item_overlay_flags: HashSet<(u32, crate::c_api::item_overlay::ItemOverlayFlag)>,
    pub consumable_items: ::std::collections::HashSet<u32>,
    /// Host-supplied resolved item IDs in the current-item list.
    pub current_item_ids: ::std::collections::HashSet<u32>,
    pub can_replace_guild_master: bool,
    pub(crate) guild_roster_last_request: Option<f64>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub(crate) guild_news_last_request: Option<f64>,
    pub auto_decline_guild_invites: bool,
    pub auto_decline_neighborhood_invites: bool,
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    pub dye_colors: crate::c_api::c_dye_color::DyeColorState,
    pub guild_roster_show_offline: bool,
    pub menu_open: bool,
    pub xp_disabled: bool,
    pub can_teleport: bool,
    pub has_hearthstone: bool,
    pub message_log: Vec<MessageLogEntry>,
    pub keybindings: Box<Keybindings>,
    pub debug_borders: bool,
    pub debug_anchors: bool,
    pub simulator_exit_requested: bool,
    pub logout: crate::lua_api::globals::real::session_exit::LogoutState,
    pub pending_window_mode: Option<crate::lua_api::globals::real::window_mode::WindowMode>,
    pub ui_reload_requested: bool,
    pub(crate) session_lifecycle: super::super::env_lifecycle::SessionLifecycle,
    pub(crate) addon_initialization_failures: HashMap<String, String>,
    /// Opt-in client parity (`WOW_SIM_SAVE_FAILED_ADDONS`): initialization failures stay
    /// diagnostics and the failed owners' SavedVariables are saved, as the client saves them.
    pub save_failed_addons: bool,
    /// Explicit host-supplied cinematic playback state; no playback engine implied.
    pub cinematic_active: bool,
    pub movie_playback: MoviePlaybackState,
    /// World entry is distinct from IsLoggedIn; supplied/transitioned by the owner.
    pub in_world: bool,
    /// Wrath reload's temporary protected-action phase, not the player's combat bit.
    pub reload_allows_protected_actions: bool,
    /// Supplied readiness of the two account CVar chunks; not a network client.
    pub account_cvar_chunks_ready: [bool; 2],
    pub(crate) account_cvar_callback_pending: bool,
    /// Simulator lifecycle marker, not a native event-order assertion.
    pub ui_reloaded: bool,
}

impl SimState {
    /// Fills the modeled queue slot. The highest slot ID follows it.
    pub fn supply_battlefield_queue(&mut self, queue: BattlefieldQueue) {
        self.max_battlefield_id = self.max_battlefield_id.max(queue.index);
        self.battlefield_queue = queue;
    }

    /// Screen pixels that the simulator draws per unit of the screen size.
    pub fn px_per_unit(&self) -> f32 {
        self.physical_screen_height / self.screen_height
    }

    /// The shape of the window, which the size of inline icons depends on.
    pub fn window_shape(&self) -> crate::render::inline_markup::WindowShape {
        let window = (self.physical_screen_width, self.physical_screen_height);
        crate::render::inline_markup::WindowShape::of(window)
    }

    pub(crate) fn loot_slot_at(&self, index: usize) -> Option<&LootSlot> {
        if self.loot_claimed_slots.contains(&index) {
            return None;
        }
        self.loot_slots.get(index)
    }

    pub(crate) fn remaining_loot_count(&self) -> usize {
        self.loot_slots
            .len()
            .saturating_sub(self.loot_claimed_slots.len())
    }

    /// The other slots keep their indices: `LootFrame` hides only the button of the cleared index.
    pub(crate) fn clear_loot_slot(&mut self, index: usize) {
        self.loot_claimed_slots.insert(index);
        self.loot_frame_open = self.remaining_loot_count() > 0;
        if !self.loot_frame_open {
            self.loot_slots.clear();
            self.loot_claimed_slots.clear();
        }
    }

    pub fn player_is_hunter(&self) -> bool {
        const HUNTER_CLASS_ID: i32 = 3;
        self.player.class_index == HUNTER_CLASS_ID
    }

    /// The class of the owner makes a pet a hunter pet.
    pub fn has_hunter_pet(&self) -> bool {
        self.pet.is_present() && self.player_is_hunter()
    }

    /// The stats follow the equipped items. Forever keeps supplied dodge, parry and defense
    /// inputs (ui63).
    pub(crate) fn recompute_player_stats(&mut self) {
        let character = self.player.character();
        let player = &mut self.player;
        #[cfg(feature = "client-wowforever")]
        player.stats.recompute_preserving_defense_inputs(
            &player.equipped_items,
            &self.item_overrides,
            character,
        );
        #[cfg(not(feature = "client-wowforever"))]
        {
            player.stats = crate::lua_api::state_types::CharacterStats::compute(
                &player.equipped_items,
                &self.item_overrides,
                character,
            );
        }
    }

    /// Call after a change of the race, class or level. The other stats stay.
    pub(crate) fn follow_character(&mut self) {
        let character = self.player.character();
        let player = &mut self.player;
        player
            .stats
            .set_attributes(&player.equipped_items, &self.item_overrides, character);
    }

    pub fn select_player_class(&mut self, class_index: i32) -> bool {
        let changed = self.player.class_index != class_index;
        self.player.class_index = class_index;
        #[cfg(modern_retail_api)]
        crate::lua_api::globals::real::essence::seed_class_pool(&mut self.player);
        if changed {
            self.select_primary_power(class_power_type(class_index));
            self.keep_spec_index_in_class();
            self.follow_character();
            self.fill_player_pools();
        }
        #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
        if changed {
            self.runes = Default::default();
        }
        if cfg!(feature = "client-wowforever") {
            self.player.active_spec_index = 1;
            self.talents.seed_camelot_primary_config();
        }
        self.refresh_class_kit();
        changed
    }

    /// Returns the level before.
    pub(crate) fn select_player_level(&mut self, level: i32) -> i32 {
        let previous = std::mem::replace(&mut self.player.level, level);
        if previous != level {
            self.follow_character();
            self.fill_player_pools();
            self.level_idle_party();
        }
        self.refresh_class_kit();
        previous
    }

    /// The player becomes the character of a list row. A race that the simulator does not have
    /// leaves the present one.
    pub(crate) fn become_character(&mut self, account: BnetGameAccount) {
        let race = RACE_DATA
            .iter()
            .position(|(name, file, _)| [*name, *file].contains(&account.race_name.as_str()));
        let level = account.character_level;
        let player = &mut self.player;
        player.name = account.character_name;
        player.surname = (!account.surname.is_empty()).then_some(account.surname);
        player.realm_name = Some(account.realm_name);
        player.race_index = race.unwrap_or(player.race_index);
        player.joined_faction = None;
        player.effective_level = 0; // The effective level follows the level.
        self.player_xp.is_max_level = level >= DEFAULT_MAX_PLAYER_LEVEL;
        self.follow_character();
        self.select_player_class(account.class_id);
        self.select_player_level(level);
    }

    /// A Druid with the fourth specialization can become a class that has three.
    fn keep_spec_index_in_class(&mut self) {
        let count = crate::specializations::specs_for_class(self.player.class_index as u32).count();
        if self.player.active_spec_index as usize > count {
            self.player.active_spec_index = 1;
        }
    }

    // INFERRED: retain previously supplied pools when switching display resources.
    fn select_primary_power(&mut self, power_type: i8) {
        let rest = pool_at_rest(power_type, (self.player.power_max, self.player.power_max));
        if self.player.power_type == rest.power_type {
            return;
        }
        let old = SecondaryPowerState {
            current: self.player.power,
            max: self.player.power_max,
        };
        self.player
            .secondary_powers
            .insert(self.player.power_type, old);
        let pool = self
            .player
            .secondary_powers
            .remove(&rest.power_type)
            .unwrap_or(SecondaryPowerState {
                current: rest.current,
                max: rest.max,
            });
        self.player.power_type = rest.power_type;
        self.player.power = pool.current;
        self.player.power_max = pool.max;
        self.usability_watch.mark_dirty();
    }

    pub(crate) fn select_form_power(&mut self) {
        if self.player.class_index != 11 {
            return;
        }
        let power_type = match self.active_form_spell() {
            Some(5487 | 9634) => RAGE_POWER_TYPE,
            Some(768) => ENERGY_POWER_TYPE,
            _ => class_power_type(self.player.class_index),
        };
        self.select_primary_power(power_type);
    }

    /// Share source lookup with every environment-associated renderer, synchronizing
    /// the publicly mutable root vector before any manager borrow.
    pub fn texture_manager(
        &self,
    ) -> std::rc::Rc<std::cell::RefCell<crate::texture::TextureManager>> {
        self.texture_manager
            .borrow_mut()
            .set_source_roots(&self.addon_base_paths);
        self.texture_manager.clone()
    }

    /// Select TOC and XML file locales before addon discovery in a new session.
    pub fn set_toc_locale(&mut self, locale: crate::toc::TocLocale) {
        self.toc_cache = std::rc::Rc::new(crate::toc::TocCache::new(locale));
    }

    /// The TOC files parsed in this UI session.
    pub fn toc_cache(&self) -> std::rc::Rc<crate::toc::TocCache> {
        std::rc::Rc::clone(&self.toc_cache)
    }
}

impl SimState {
    pub(crate) fn merchant_npc_name(&self) -> String {
        // Both callers project the special NPC unit token, also used by TradeFrame.
        if let Some(trade) = &self.active_trade {
            if !trade.target.eq_ignore_ascii_case("npc") {
                return trade.target.clone();
            }
        }
        self.active_merchant_npc()
            .map(|npc| npc.name.clone())
            .unwrap_or_else(|| "Unknown".into())
    }

    pub(crate) fn active_merchant_npc(&self) -> Option<&MerchantNpcIdentity> {
        if self.merchant_frame_open {
            self.merchant_npc.as_ref()
        } else {
            None
        }
    }
}
