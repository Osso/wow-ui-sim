//! Startup event sequence for headless (dump-tree / screenshot) mode.
//!
//! Fires the WoW login event sequence, processes pending timers,
//! and runs one OnUpdate tick so OnUpdate-dependent state (e.g. buff
//! durations) is populated even without a GUI loop.

use crate::lua_api::WowLuaEnv;
use crate::screen::ScreenKind;
use rilua::{LuaApiMut, Val};

const UNIT_FRAME_SET_UNIT_LUA: &str = r#"
    if not UnitFrame_SetUnit then return end

    local frames = {
        {
            frame = PlayerFrame,
            unit = "player",
            healthbar = PlayerFrame and PlayerFrame_GetHealthBar and PlayerFrame_GetHealthBar(),
            manabar = PlayerFrame and PlayerFrame_GetManaBar and PlayerFrame_GetManaBar(),
        },
        {
            frame = PetFrame,
            unit = "pet",
            healthbar = PetFrameHealthBar,
            manabar = PetFrameManaBar,
        },
        {
            frame = TargetFrame,
            unit = "target",
            healthbar = TargetFrame and TargetFrame.healthbar,
            manabar = TargetFrame and TargetFrame.manabar,
        },
        {
            frame = FocusFrame,
            unit = "focus",
            healthbar = FocusFrame and FocusFrame.healthbar,
            manabar = FocusFrame and FocusFrame.manabar,
        },
    }

    for _, info in ipairs(frames) do
        if info.frame and info.healthbar then
            local ok, err = pcall(UnitFrame_SetUnit,
                info.frame, info.unit, info.healthbar, info.manabar)
            if not ok then
                print("[startup] UnitFrame_SetUnit("
                    .. (info.frame:GetName() or "?") .. ", "
                    .. info.unit .. ") failed: " .. tostring(err))
            end
        end
    end
"#;

const FORCE_SHOW_PARTY_MEMBER_FRAMES_LUA: &str = r#"
    if not PartyFrame or not PartyFrame.PartyMemberFramePool then return end
    local pool = PartyFrame.PartyMemberFramePool
    local i = 0
    for mf in pool:EnumerateActive() do
        i = i + 1
        if not mf.layoutIndex then mf.layoutIndex = i end
        if not mf.unitToken then
            mf.unitToken = "party" .. mf.layoutIndex
        end
        pcall(function() mf:Setup() end)
    end
    for mf in pool:EnumerateActive() do
        if PartyFrame:ShouldShow() and UnitExists(mf.unitToken) then
            mf:Show()
            pcall(function() UnitFrame_Update(mf, true) end)
            pcall(function() mf:UpdatePet() end)
            pcall(function() mf:UpdateAuras() end)
            pcall(function() mf:UpdateOnlineStatus() end)
            pcall(function() mf:UpdateArt() end)
        end
    end
    PartyFrame:Layout()
"#;

const GLUE_HIDE_CHAT: &str = r#"
    if GeneralDockManager then GeneralDockManager:Hide() end
    if ChatFrame1 then ChatFrame1:Hide() end
    if ChatFrame1Tab then ChatFrame1Tab:Hide() end
    if ChatFrame1EditBox then ChatFrame1EditBox:Hide() end
"#;

const GLUE_LOGIN_HIDE_CHAT: &str = r#"
    if AllowChatFramesToShow and ChatFrame1 and not AllowChatFramesToShow(ChatFrame1) then
        if GeneralDockManager then GeneralDockManager:Hide() end
        if ChatFrame1 then ChatFrame1:Hide() end
        if ChatFrame1Tab then ChatFrame1Tab:Hide() end
        if ChatFrame1EditBox then ChatFrame1EditBox:Hide() end
    end
    if CharCustomizeFrame then CharCustomizeFrame:Hide() end
"#;

const UNBLOCK_HIDDEN_SPLASH_ALERTS: &str = r#"
    if AlertFrame and SplashFrame and not SplashFrame:IsShown() then
        AlertFrame:SetAlertsEnabled(true, "splashFrame")
    end
"#;

fn log_with_timestamp(env: &WowLuaEnv, message: &str) {
    let start_time = env.state().borrow().start_time;
    eprintln!("{} {}", crate::logging::elapsed_prefix(start_time), message);
}

/// Process any C_Timer callbacks that became ready during startup.
pub fn process_pending_timers(env: &WowLuaEnv) {
    for _ in 0..10 {
        if process_frame_timers(env) == 0 {
            break;
        }
    }
}

/// The timer part of one frame: a zero-delay timer that a callback starts waits for the next
/// frame. The frame calls it before `OnUpdate` (VERIFIED: clean-room answer 503). Returns the
/// number of callbacks.
pub fn process_frame_timers(env: &WowLuaEnv) -> usize {
    if let Err(e) =
        crate::lua_api::warnings::drain_pending_warnings_state(env.rilua_mut().state_mut())
    {
        log_with_timestamp(env, &format!("[Warnings] error: {e}"));
    }
    env.process_timers().unwrap_or_else(|e| {
        log_with_timestamp(env, &format!("[Timers] error: {e}"));
        0
    })
}

/// Sleep for the given number of milliseconds (if specified).
pub fn apply_delay(delay: Option<u64>) {
    if let Some(ms) = delay {
        crate::logging::eprintln_elapsed(&format!("[delay] sleeping {ms}ms"));
        std::thread::sleep(std::time::Duration::from_millis(ms));
    }
}

/// Dispatch headless timers and updates for the requested real-time delay.
pub fn apply_delay_with_tick(env: &WowLuaEnv, delay: Option<u64>) {
    let Some(ms) = delay else { return };
    let duration = std::time::Duration::from_millis(ms);
    let tick_interval = std::time::Duration::from_millis(16);
    let start = std::time::Instant::now();
    let mut previous = start;
    while previous.duration_since(start) < duration
        && !env.state().borrow().simulator_exit_requested
    {
        let remaining = duration.saturating_sub(previous.duration_since(start));
        std::thread::sleep(frame_sleep(remaining, tick_interval, previous.elapsed()));
        let now = std::time::Instant::now();
        process_frame_timers(env);
        if env.state().borrow().simulator_exit_requested {
            break;
        }
        env.state().borrow_mut().ensure_heartbeat_layout_rects();
        if let Err(error) = env.fire_on_update(now.duration_since(previous).as_secs_f64()) {
            log_with_timestamp(env, &format!("[delay OnUpdate] error: {error}"));
        }
        normalize_headless_frame_positions(env);
        previous = now;
    }
}

fn frame_sleep(
    remaining: std::time::Duration,
    tick: std::time::Duration,
    spent: std::time::Duration,
) -> std::time::Duration {
    remaining.min(tick.saturating_sub(spent))
}

/// Demand-load Blizzard_PlayerSpells during game-screen startup and keep it hidden.
pub fn prewarm_player_spells_spellbook(env: &WowLuaEnv) -> bool {
    if env.state().borrow().screen_kind != ScreenKind::Game {
        return false;
    }

    env.eval::<bool>(
        r#"
        if not C_AddOns or type(C_AddOns.LoadAddOn) ~= "function" or type(C_AddOns.IsAddOnLoaded) ~= "function" then
            return false
        end

        if not C_AddOns.IsAddOnLoaded("Blizzard_PlayerSpells") then
            C_AddOns.LoadAddOn("Blizzard_PlayerSpells")
        end

        if PlayerSpellsFrame and PlayerSpellsFrame:IsShown() then
            PlayerSpellsFrame:Hide()
        end

        return C_AddOns.IsAddOnLoaded("Blizzard_PlayerSpells")
            and PlayerSpellsFrame ~= nil
            and not PlayerSpellsFrame:IsShown()
        "#,
    )
    .unwrap_or(false)
}

/// Fire a single OnUpdate tick so OnUpdate-dependent state (e.g. buff
/// durations) is populated in headless modes where the GUI loop never runs.
pub fn fire_one_on_update_tick(env: &WowLuaEnv) {
    if let Err(e) = env.fire_on_update(0.016) {
        log_with_timestamp(env, &format!("[OnUpdate tick] error: {e}"));
    }
    normalize_headless_frame_positions(env);
}

/// Fire one GUI startup OnUpdate tick without applying headless-only layout normalizers.
pub fn fire_gui_startup_on_update_tick(env: &WowLuaEnv) {
    if let Err(e) = env.fire_on_update(0.016) {
        log_with_timestamp(env, &format!("[GUI OnUpdate tick] error: {e}"));
    }
}

/// Scale UIParent before the canvas size is applied. `set_screen_size` fires
/// DISPLAY_SIZE_CHANGED / UI_SCALE_CHANGED and replays the edit-mode anchor
/// hooks, which is what re-runs `ManageFramePositions` and sizes the managed
/// containers for the scaled UIParent. Scaling from `--exec-lua` instead runs
/// after that pass and leaves the containers laid out for scale 1.
pub fn apply_ui_scale(env: &WowLuaEnv, ui_scale: f32) {
    if ui_scale == 1.0 {
        return;
    }
    if let Err(e) = env.exec(&format!("UIParent:SetScale({ui_scale})")) {
        eprintln!("[ui-scale] error: {e}");
    }
}

/// Fire extra OnUpdate ticks so deferred UI can process in headless commands.
/// Timers run first, as in the live window: an animation that a timer starts
/// gets its first step before the picture.
pub fn run_extra_update_ticks(env: &WowLuaEnv, n: usize) {
    for _ in 0..n {
        process_pending_timers(env);
        env.state().borrow_mut().ensure_heartbeat_layout_rects();
        fire_one_on_update_tick(env);
    }
}

/// Finish startup animation groups that were kicked by login/update events
/// before the first rendered frame is captured.
pub fn settle_startup_animation_groups(env: &WowLuaEnv) {
    if let Err(e) =
        crate::lua_api::frame::methods::button_anchor_hierarchy::advance_animation_groups(env, 2.0)
    {
        log_with_timestamp(env, &format!("[Startup animations] error: {e}"));
    }
}

fn dismiss_headless_glue_overlays(env: &WowLuaEnv) {
    let screen = env.state().borrow().screen_kind;
    if screen == ScreenKind::Game {
        return;
    }

    let _ = env.exec(
        r#"
        if type(PhotosensitivityWarningFrame) == "table"
            and PhotosensitivityWarningFrame:IsShown()
            and type(PhotosensitivityWarningFrame.GetLockedByOtherWarning) == "function"
            and not PhotosensitivityWarningFrame:GetLockedByOtherWarning()
            and type(PhotosensitivityWarningFrame.ShowNextFrame) == "function"
        then
            PhotosensitivityWarningFrame:ShowNextFrame()
        end
        "#,
    );
}

fn unblock_hidden_splash_alerts(env: &WowLuaEnv) {
    let _ = env.exec(UNBLOCK_HIDDEN_SPLASH_ALERTS);
}

/// Fire startup events to simulate WoW login sequence.
pub fn fire_startup_events(env: &WowLuaEnv) {
    env.set_screen_mode(ScreenKind::Game);
    time_startup_step(env, "login sequence", || fire_login_sequence(env, false));
    time_startup_step(env, "world enter sequence", || {
        fire_world_enter_sequence(env)
    });
    time_startup_step(env, "post-login events", || fire_post_login_events(env));
    time_startup_step(env, "close startup special windows", || {
        crate::lua_api::workarounds::close_startup_special_windows_before_first_frame(env)
    });
    time_startup_step(env, "FIRST_FRAME_RENDERED", || {
        fire_simple_event(env, "FIRST_FRAME_RENDERED")
    });
    time_startup_step(env, "unblock hidden splash alerts", || {
        unblock_hidden_splash_alerts(env)
    });
    time_startup_step(env, "post-event workarounds", || {
        env.apply_post_event_workarounds()
    });
}

/// Fire startup events for a selected top-level screen.
pub fn fire_startup_events_for_screen(env: &WowLuaEnv, screen: ScreenKind) {
    match screen {
        ScreenKind::Game => fire_startup_events(env),
        ScreenKind::Login | ScreenKind::CharacterSelect | ScreenKind::CharacterCreate => {
            fire_glue_startup_events(env, screen)
        }
    }
}

/// Run the startup events of the asked screen and close the warning that covers it.
fn show_startup_screen(env: &WowLuaEnv) -> ScreenKind {
    let screen = env.state().borrow().screen_kind;
    fire_startup_events_for_screen(env, screen);
    env.apply_post_event_workarounds();
    settle_startup_animation_groups(env);
    dismiss_headless_glue_overlays(env);
    screen
}

/// Run startup events, workarounds, timers, and a few extra update ticks so
/// headless commands see the same settled UI state.
pub fn settle_headless_startup(env: &WowLuaEnv) {
    let screen = show_startup_screen(env);
    {
        let mut state = env.state().borrow_mut();
        state.widgets.rebuild_anchor_index();
        state.initialize_render_state();
    }
    process_pending_timers(env);
    fire_one_on_update_tick(env);
    let _ = crate::lua_api::globals::global_frames::hide_runtime_hidden_frames(&*env.rilua());
    run_extra_update_ticks(env, 3);
    // On the login screen this compatibility refresh would synthesize a character
    // list before authentication and redirect the UI to create.
    if screen != ScreenKind::Login {
        refresh_character_select_screen(env);
    }
    run_extra_update_ticks(env, 2);
}

/// Show the asked screen for `lua-errors` without doing render/layout
/// settling that only dump and screenshot commands need.
pub fn collect_lua_error_startup(env: &WowLuaEnv) {
    show_startup_screen(env);
    run_lua_error_update_ticks(env);
}

/// Run a small OnUpdate/timer slice for `lua-errors` without full headless
/// layout/render settling. Nothing is drawn, so the timers that the last
/// update started run too: their errors belong in the list.
pub fn run_lua_error_update_ticks(env: &WowLuaEnv) {
    process_pending_timers(env);
    fire_one_on_update_tick(env);
    run_extra_update_ticks(env, 2);
    process_pending_timers(env);
}

/// Fire startup events for headless test mode (skips IsLoggedIn override).
pub fn fire_startup_events_headless(env: &WowLuaEnv) {
    env.set_screen_mode(ScreenKind::Game);
    time_startup_step(env, "login sequence", || fire_login_sequence(env, true));
    time_startup_step(env, "world enter sequence", || {
        fire_world_enter_sequence(env)
    });
    time_startup_step(env, "post-login events", || fire_post_login_events(env));
}

fn time_startup_step(env: &WowLuaEnv, label: &str, step: impl FnOnce()) {
    let start = std::time::Instant::now();
    log_with_timestamp(env, &format!("[Startup] begin {label}"));
    step();
    log_with_timestamp(
        env,
        &format!("[Startup] end {label} in {:.2?}", start.elapsed()),
    );
}

/// The caches are loaded before this point. VERIFIED (items 55a, 62): native world
/// entry then publishes the layouts before PLAYER_ENTERING_WORLD, and a UI reload
/// publishes them before PLAYER_LOGIN. The first load also publishes before
/// PLAYER_LOGIN: VERIFIED on PTR (item 66c), INFERRED on Retail and Forever.
/// INFERRED: Era and Anniversary do the same; Mists: see [`layouts_follow_world_entry`].
/// INFERRED: the player counts as in the world from here, because this event
/// needs the open world gate (item 56a).
fn enter_world_with_edit_mode_layouts(env: &WowLuaEnv) {
    if !crate::client_profile::ACTIVE.publishes_edit_mode_layouts() {
        log_with_timestamp(env, "[Startup] Skipping EDIT_MODE_LAYOUTS_UPDATED");
        return;
    }
    env.state().borrow_mut().in_world = true;
    if !layouts_follow_world_entry(env) {
        publish_edit_mode_layouts(env);
    }
}

/// VERIFIED on Mists (clean room answer 594): the layouts come before `PLAYER_LOGIN` only when
/// both account caches are ready at world entry, else after `PLAYER_ENTERING_WORLD`. INFERRED: the
/// late order is the usual one of a first load, because in the early order the vendor stance bar
/// (`StanceBarOverrides.lua:14`) fails at each login of a character with forms. INFERRED: a UI
/// reload keeps the caches, so it keeps the early order.
fn layouts_follow_world_entry(env: &WowLuaEnv) -> bool {
    use crate::client_profile::{ACTIVE, ClientProfile};
    ACTIVE == ClientProfile::Mists && !env.state().borrow().ui_reloaded
}

fn publish_edit_mode_layouts(env: &WowLuaEnv) {
    log_with_timestamp(env, "[Startup] Firing EDIT_MODE_LAYOUTS_UPDATED");
    if let Err(e) = env.fire_edit_mode_layouts_updated() {
        log_with_timestamp(env, &format!("Error firing EDIT_MODE_LAYOUTS_UPDATED: {e}"));
    }
}

/// Fire ADDON_LOADED, VARIABLES_LOADED, EDIT_MODE_LAYOUTS_UPDATED (not on Mists), PLAYER_LOGIN
/// and optionally set IsLoggedIn.
fn fire_login_sequence(env: &WowLuaEnv, skip_is_logged_in: bool) {
    env.set_logged_in(false);
    let fire = |name| fire_simple_event(env, name);

    fire_loaded_events(env);

    // Retail fires the display/scale pair before PLAYER_LOGIN (live probe:
    // docs/wiki/investigations/display-size-ui-scale-events.md). The first
    // pre-login pair comes from set_screen_size during GUI canvas startup;
    // this is the second, after variables load and the UI scale applies.
    fire("DISPLAY_SIZE_CHANGED");
    fire("UI_SCALE_CHANGED");
    send_login_form(env);
    enter_world_with_edit_mode_layouts(env);

    // In WoW, IsLoggedIn() returns true once the player is logged in.
    // AceAddon-3.0 checks IsLoggedIn() before enabling addons from its queue.
    if !skip_is_logged_in {
        env.set_logged_in(true);
    }

    fire("PLAYER_LOGIN");
}

fn fire_loaded_events(env: &WowLuaEnv) {
    use crate::client_profile::{ACTIVE, ClientProfile};

    // VERIFIED on Retail (clean room 121), INFERRED on the others: the UI loader sends the
    // windows, without colors, before VARIABLES_LOADED and PLAYER_LOGIN.
    fire_simple_event(env, "UPDATE_CHAT_WINDOWS");
    if ACTIVE == ClientProfile::Wrath {
        if let Err(error) = env.register_account_variables_callback() {
            log_with_timestamp(env, &format!("Error firing VARIABLES_LOADED: {error}"));
        }
        return;
    }
    log_with_timestamp(env, "[Startup] Firing ADDON_LOADED");
    if let Err(error) = env.fire_event_with_args("ADDON_LOADED", &[env.lua_string("WoWUISim")]) {
        log_with_timestamp(env, &format!("Error firing ADDON_LOADED: {error}"));
    }
    fire_simple_event(env, "VARIABLES_LOADED");
    // INFERRED order: the working map is ready before world entry.
    if ACTIVE.uses_retail_model() {
        fire_simple_event(env, "BINDINGS_LOADED");
    }
}

fn fire_glue_startup_events(env: &WowLuaEnv, screen: ScreenKind) {
    env.set_screen_mode(screen);
    env.set_logged_in(false);
    fire_simple_event(env, "FRAMES_LOADED");
    if let Some(screen_name) = screen.glue_screen_name()
        && let Err(e) = env.exec(&format!(
            "if GlueParent_SetScreen then GlueParent_SetScreen({screen_name:?}) end"
        ))
    {
        log_with_timestamp(
            env,
            &format!("Error switching glue screen to {screen_name}: {e}"),
        );
    }
    apply_glue_screen_visibility(env, screen);
    if screen == ScreenKind::CharacterSelect {
        prime_character_select_frame(env);
        await_character_list(env);
    }
    env.state().borrow_mut().screen_first_display_state = 2;
    fire_simple_event(env, "SCREEN_FIRST_DISPLAYED");
    fire_simple_event(env, "LOGIN_STATE_CHANGED");
}

/// The list comes without a request of the UI at a direct start and after a logout. The stock
/// screens of the Classic clients request it themselves.
fn await_character_list(env: &WowLuaEnv) {
    if !crate::client_profile::ACTIVE.has_classic_glue() {
        let login = &mut env.state().borrow_mut().glue_login;
        login.await_character_list();
    }
}

fn prime_character_select_frame(env: &WowLuaEnv) {
    let _ = env.exec(
        r#"
        if type(CharacterSelect) == "table"
            and type(CharacterSelect.OnLoad) == "function"
            and CharacterSelectCharacterFrame == nil
        then
            CharacterSelect:OnLoad()
        end
        "#,
    );
}

fn alias_character_select_globals(env: &WowLuaEnv) {
    let _ = env.exec(
        r#"
        if type(CharacterSelectUI) == "table"
            and type(CharacterSelectUI.VisibilityFramesContainer) == "table" then
            if CharacterSelectCharacterFrame == nil
                and type(CharacterSelectUI.VisibilityFramesContainer.CharacterList) == "table" then
                CharacterSelectCharacterFrame = CharacterSelectUI.VisibilityFramesContainer.CharacterList
            end
            if CharSelectCharacterName == nil
                and type(CharacterSelectUI.VisibilityFramesContainer.CharSelectCharacterName) == "table" then
                CharSelectCharacterName = CharacterSelectUI.VisibilityFramesContainer.CharSelectCharacterName
            end
        end
        "#,
    );
}

fn refresh_character_select_roster(env: &WowLuaEnv) {
    let _ = env.exec(
        r#"
        if type(CharacterSelectListUtil) == "table"
            and type(CharacterSelectListUtil.BuildCharIndexToIDMapping) == "function" then
            pcall(function()
                CharacterSelectListUtil.BuildCharIndexToIDMapping()
            end)
        end
        if type(CharacterSelectUI) == "table"
            and type(CharacterSelectUI.RefreshConfig) == "function" then
            pcall(function()
                CharacterSelectUI:RefreshConfig()
            end)
        end
        if type(CharacterSelectListUtil) == "table"
            and type(CharacterSelectListUtil.GetCharacterListUpdate) == "function" then
            pcall(function()
                CharacterSelectListUtil.GetCharacterListUpdate()
            end)
        elseif type(GetCharacterListUpdate) == "function" then
            pcall(function()
                GetCharacterListUpdate()
            end)
        end
        "#,
    );
}

fn show_character_select_frame(env: &WowLuaEnv) {
    let _ = env.exec(
        r#"
        if type(CharacterSelect) == "table"
            and type(CharacterSelect.OnShow) == "function"
            and not rawget(_G, "__wow_character_select_frame_onshow_ran") then
            pcall(function()
                CharacterSelect:OnShow()
            end)
            rawset(_G, "__wow_character_select_frame_onshow_ran", true)
        end
        "#,
    );
}

fn refresh_character_select_screen(env: &WowLuaEnv) {
    alias_character_select_globals(env);
    prime_character_select_frame(env);
    show_character_select_frame(env);
    refresh_character_select_roster(env);
}

fn apply_glue_screen_visibility(env: &WowLuaEnv, screen: ScreenKind) {
    let screen_name = match screen {
        ScreenKind::Game => return,
        ScreenKind::CharacterSelect => "charselect",
        ScreenKind::CharacterCreate => "charcreate",
        ScreenKind::Login => "login",
    };
    let hide_chat = if screen == ScreenKind::Login {
        // Login screen only hides chat when AllowChatFramesToShow returns false
        GLUE_LOGIN_HIDE_CHAT
    } else {
        GLUE_HIDE_CHAT
    };
    let script = format!(
        "if GlueParent_GetCurrentScreen and GlueParent_GetCurrentScreen() == \"{screen_name}\" then\n\
         {hide_chat}\n\
         end"
    );
    if let Err(e) = env.exec(&script) {
        log_with_timestamp(
            env,
            &format!("[Startup] glue visibility normalization failed: {e}"),
        );
    }
}

/// Fire TIME_PLAYED_MSG, PLAYER_ENTERING_WORLD, the late Edit Mode layouts of Mists
/// and LOADING_SCREEN_DISABLED.
fn fire_world_enter_sequence(env: &WowLuaEnv) {
    if has_chat_cache(env) {
        fire_chat_settings(env);
    }
    log_with_timestamp(
        env,
        "[Startup] Firing TIME_PLAYED_MSG via RequestTimePlayed",
    );
    if let Err(e) = env.call_global("RequestTimePlayed", &[]) {
        log_with_timestamp(env, &format!("Error calling RequestTimePlayed: {e}"));
    }

    env.state().borrow_mut().lfd_lock_requests.enter_world();
    log_with_timestamp(env, "[Startup] Firing PLAYER_ENTERING_WORLD");
    let reloaded = env.state().borrow().ui_reloaded;
    let _profile = crate::loader::chunk_cache::GeneratedChunkScope::enter("PLAYER_ENTERING_WORLD");
    let payload = if crate::client_profile::ACTIVE == crate::client_profile::ClientProfile::Wrath {
        Vec::new()
    } else {
        vec![Val::Bool(!reloaded), Val::Bool(reloaded)]
    };
    if let Err(e) = env.fire_event_with_args("PLAYER_ENTERING_WORLD", &payload) {
        log_with_timestamp(env, &format!("Error firing PLAYER_ENTERING_WORLD: {e}"));
    }
    if layouts_follow_world_entry(env) {
        publish_edit_mode_layouts(env);
    }
    finish_wrath_world_entry(env);
    // docs/specs/loading-screen-events.md
    fire_simple_event(env, "LOADING_SCREEN_DISABLED");
}

fn finish_wrath_world_entry(env: &WowLuaEnv) {
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::Wrath {
        return;
    }
    let in_combat = {
        let mut state = env.state().borrow_mut();
        state.in_world = true;
        state.reload_allows_protected_actions = false;
        state.player.in_combat
    };
    // The finer slot within EnterWorld is simulator policy, not 12340 ordering proof.
    if in_combat {
        fire_simple_event(env, "PLAYER_REGEN_DISABLED");
    }
}

/// Fire post-login events: unit frames, auras, bags, UI updates.
fn fire_post_login_events(env: &WowLuaEnv) {
    let fire = |name| fire_simple_event(env, name);

    call_unit_frame_set_unit(env);
    fire_unit_aura(env);

    fire("PET_UI_UPDATE");
    crate::c_api::owned_stock::accept_stock(&mut env.state().borrow_mut());
    fire("BAG_UPDATE_DELAYED");
    fire("QUEST_LOG_UPDATE");
    if !env.state().borrow().ui_reloaded {
        resize_party_state(&mut env.state().borrow_mut(), 4);
    }
    refresh_party_frames(env);
    fire("ACTIONBAR_UPDATE_STATE");
    fire("ACTIONBAR_UPDATE_COOLDOWN");
    if std::mem::take(&mut env.state().borrow_mut().bonus_bar_changed) {
        fire("UPDATE_BONUS_ACTIONBAR");
    }
    send_login_shapeshift_forms(env);
    fire("PLAYER_CAN_GLIDE_CHANGED");
    fire("PLAYER_IS_GLIDING_CHANGED");
    fire("UPDATE_BINDINGS");
    if !has_chat_cache(env) {
        fire_chat_settings(env);
    }
    finish_post_login_events(env);
}

/// The player setup sends this event before PLAYER_LOGIN, only for a character that is already
/// in a form. VERIFIED on Mists and Retail (clean room 107), INFERRED on the other clients. A
/// UI reload has no player setup.
fn send_login_form(env: &WowLuaEnv) {
    let is_in_form = {
        let state = env.state().borrow();
        !state.ui_reloaded && state.shapeshift_forms.iter().any(|form| form.is_active)
    };
    if is_in_form {
        fire_simple_event(env, "UPDATE_SHAPESHIFT_FORM");
    }
}

/// The login fills the form list, so the event follows world entry; a UI reload keeps
/// the list and a character without forms gets none. VERIFIED order on Mists and Retail,
/// INFERRED on the other clients. The client sends `SPELLS_CHANGED` before it; the
/// simulator has no login `SPELLS_CHANGED`.
fn send_login_shapeshift_forms(env: &WowLuaEnv) {
    let changed = {
        let state = env.state().borrow();
        !state.ui_reloaded && !state.shapeshift_forms.is_empty()
    };
    if changed {
        fire_simple_event(env, "UPDATE_SHAPESHIFT_FORMS");
    }
}

/// The simulator has no chat cache file. Only a UI reload keeps the windows and the colors.
fn has_chat_cache(env: &WowLuaEnv) -> bool {
    env.state().borrow().ui_reloaded
}

/// Chat windows, then every chat-type color. The window event registers the model's
/// message groups. VERIFIED on Retail and Mists (clean room 121), INFERRED on the others:
/// the order, and with a chat cache a time before PLAYER_ENTERING_WORLD. Without a cache the
/// native time is UNKNOWN; the time after UPDATE_BINDINGS is INFERRED.
fn fire_chat_settings(env: &WowLuaEnv) {
    use crate::lua_api::globals::chat_window_verbs::chat_colors;
    log_with_timestamp(env, "[Startup] Firing UPDATE_CHAT_WINDOWS and chat colors");
    chat_colors::send_chat_settings(env.state(), |event, name, tail| {
        fire_chat_event(env, event, name, tail)
    });
}

fn fire_chat_event(env: &WowLuaEnv, event: &str, name: Option<&str>, tail: &[Val]) {
    let mut args: Vec<Val> = name.map(|name| env.lua_string(name)).into_iter().collect();
    args.extend_from_slice(tail);
    if let Err(e) = env.fire_event_with_args(event, &args) {
        let name = name.unwrap_or_default();
        log_with_timestamp(env, &format!("Error firing {event} {name}: {e}"));
    }
}

fn finish_post_login_events(env: &WowLuaEnv) {
    publish_login_lfd_locks(env);
    seed_buff_durations(env);
}

/// The reply to the lock request of the world entry. INFERRED: it comes after PLAYER_ENTERING_WORLD.
/// The stock Dungeon Finder fills its lock list and its dungeon list from the two events.
fn publish_login_lfd_locks(env: &WowLuaEnv) {
    let pending = std::mem::take(&mut env.state().borrow_mut().lfd_lock_requests.reply_pending);
    if pending && let Err(e) = env.publish_lfd_locks() {
        log_with_timestamp(env, &format!("Error firing the dungeon lock events: {e}"));
    }
}

pub fn resize_party_state(state: &mut crate::lua_api::SimState, size: usize) {
    let clamped_size = size.min(4);
    let defaults = crate::lua_api::game_data::default_party(state.player.level);
    while state.party_members.len() < clamped_size {
        let next_idx = state.party_members.len();
        let Some(member) = defaults.get(next_idx).cloned() else {
            break;
        };
        state.party_members.push(member);
    }
    crate::lua_api::globals::targeting_verbs::keep_selected_members(state);
    state.party_members.truncate(clamped_size);
    state.party_group_active = !state.party_members.is_empty();
    state.party_leader_index = None;
}

fn normalize_headless_frame_positions(env: &WowLuaEnv) {
    let _ = env.exec(
        r#"
        if PlayerCastingBarFrame then
            PlayerCastingBarFrame:SetAlpha(1)
        end
    "#,
    );
}

/// Fire a simple event with no arguments, logging to stderr.
fn fire_simple_event(env: &WowLuaEnv, name: &str) {
    log_with_timestamp(env, &format!("[Startup] Firing {name}"));
    if let Err(e) = env.fire_event(name) {
        log_with_timestamp(env, &format!("Error firing {name}: {e}"));
    }
}

/// Call `UnitFrame_SetUnit` on the main unit frames after PLAYER_ENTERING_WORLD.
///
/// In real WoW, `PlayerFrame_ToPlayerArt` calls `UnitFrame_SetUnit` during
/// `PLAYER_ENTERING_WORLD`. `UnitFrame_Initialize` (called during `OnLoad`)
/// already sets `self.unit`, but `UnitFrame_SetUnit` also registers unit events
/// on health/mana bars, sets the `"unit"` attribute, and calls `UnitFrame_Update`.
/// If something in the event chain errors before reaching `UnitFrame_SetUnit`,
/// the unit binding is incomplete. This ensures the call happens for each frame.
pub fn call_unit_frame_set_unit(env: &WowLuaEnv) {
    if let Err(e) = env.exec(UNIT_FRAME_SET_UNIT_LUA) {
        log_with_timestamp(
            env,
            &format!("[startup] call_unit_frame_set_unit error: {e}"),
        );
    }
}

/// Fire `UNIT_AURA("player", <UnitAuraUpdateInfo>)` from modelled state to
/// populate buff frames.
fn fire_unit_aura(env: &WowLuaEnv) {
    log_with_timestamp(env, "[Startup] Firing UNIT_AURA");
    if let Err(e) = env.fire_unit_aura_full_update("player") {
        log_with_timestamp(env, &format!("Error firing UNIT_AURA: {e}"));
    }
}

/// Force-show party member frames after GROUP_ROSTER_UPDATE.
///
/// UpdateRaidAndPartyFrames() hides all party frames first, then calls
/// CompactRaidFrameManager_UpdateShown() which errors on missing dividerVerticalPool,
/// preventing PartyFrame:UpdatePartyFrames() from re-showing them.
/// This safety net shows each member frame individually with pcall wrappers.
pub fn refresh_party_frames(env: &WowLuaEnv) {
    fire_simple_event(env, "GROUP_ROSTER_UPDATE");
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        // INFERRED R88g8 (native evidence pending): GROUP_ROSTER_UPDATE can load RaidUI.
        fire_simple_event(env, "RAID_ROSTER_UPDATE");
    }
    force_show_party_member_frames(env);
}

fn force_show_party_member_frames(env: &WowLuaEnv) {
    if let Err(e) = env.exec(FORCE_SHOW_PARTY_MEMBER_FRAMES_LUA) {
        log_with_timestamp(env, &format!("[startup] party frame safety-net error: {e}"));
    }
}

/// Seed buff duration text so it's visible immediately without waiting
/// for the first OnUpdate tick. OnUpdate handlers maintain it afterwards.
///
/// A permanent aura carries `duration == 0` and `expirationTime == 0`, so
/// `expirationTime - GetTime()` is negative and the icon renders a countdown
/// running backwards from zero. Blizzard gates the same computation on
/// `info.duration > 0 and info.expirationTime > 0` (BuffFrame.lua:812, again at
/// :1026); that guard is applied here, so an aura with no duration gets no
/// timer text at all.
const SEED_BUFF_DURATIONS_LUA: &str = r#"
        if not BuffFrame or not BuffFrame.auraFrames then return end
        for _, b in ipairs(BuffFrame.auraFrames) do
            if b:IsVisible() and b.UpdateDuration then
                local timeLeft = b.timeLeft
                local info = b.buttonInfo
                if not timeLeft and info
                        and info.duration and info.duration > 0
                        and info.expirationTime and info.expirationTime > 0 then
                    timeLeft = info.expirationTime - GetTime()
                    if info.timeMod and info.timeMod > 0 then
                        timeLeft = timeLeft / info.timeMod
                    end
                end
                if timeLeft and timeLeft > 0 then
                    pcall(b.UpdateDuration, b, timeLeft)
                end
            end
        end
    "#;

pub fn seed_buff_durations(env: &WowLuaEnv) {
    let _ = env.exec(SEED_BUFF_DURATIONS_LUA);
}

#[cfg(test)]
mod seed_buff_duration_tests {
    use super::*;

    /// A permanent aura reports `duration == 0` and `expirationTime == 0`.
    /// Subtracting `GetTime()` from that yields a negative number, which the
    /// icon rendered as a countdown running backwards ("-2 s"). Blizzard gates
    /// the same computation on both fields being positive.
    #[test]
    fn permanent_auras_get_no_duration_text() {
        let env = WowLuaEnv::new().unwrap();
        let (timed, permanent, no_info, zero_duration, stale_negative): (
            String,
            String,
            String,
            String,
            String,
        ) = env
            .eval(&format!(
                r#"
                local seen = {{}}
                local function frame(name, duration, expirationTime, presetTimeLeft)
                    return {{
                        name = name,
                        timeLeft = presetTimeLeft,
                        buttonInfo = duration and
                            {{ duration = duration, expirationTime = expirationTime }} or nil,
                        IsVisible = function() return true end,
                        UpdateDuration = function(self, timeLeft)
                            seen[self.name] = timeLeft
                        end,
                    }}
                end

                BuffFrame = {{ auraFrames = {{
                    frame("timed", 3600, GetTime() + 1800),
                    frame("permanent", 0, 0),
                    frame("no_info", nil, nil),
                    -- Discriminates the duration guard from the timeLeft>0 guard:
                    -- expiry is in the future, so a positive timeLeft would pass
                    -- the second check, but Blizzard requires BOTH fields positive.
                    frame("zero_duration", 0, GetTime() + 600),
                    -- The frame already carries a stale negative timeLeft, so the
                    -- duration guard never runs for it. Only the timeLeft>0 check
                    -- keeps this one from rendering a backwards countdown.
                    frame("stale_negative", 3600, GetTime() + 1800, -5),
                }} }}

                {snippet}

                local function report(key)
                    local v = seen[key]
                    if v == nil then return "none" end
                    return v > 0 and "positive" or "NONPOSITIVE"
                end
                return report("timed"), report("permanent"), report("no_info"),
                    report("zero_duration"), report("stale_negative")
                "#,
                snippet = SEED_BUFF_DURATIONS_LUA
            ))
            .unwrap();

        assert_eq!(
            timed, "positive",
            "an aura with a real duration keeps its timer"
        );
        assert_eq!(
            permanent, "none",
            "a permanent aura must get no timer text; a negative countdown is the defect"
        );
        assert_eq!(
            no_info, "none",
            "an aura with no buttonInfo must be skipped"
        );
        assert_eq!(
            zero_duration, "none",
            "duration 0 means permanent even when expirationTime is in the future; \
             this is the case the duration guard catches and the timeLeft>0 guard does not"
        );
        assert_eq!(
            stale_negative, "none",
            "a frame carrying a stale negative timeLeft must not render it; \
             this is the case only the timeLeft>0 guard catches"
        );
    }

    /// `--delay` has to reach a timer that came due while sleeping and to
    /// report the elapsed time to OnUpdate; a bare sleep did neither
    /// (QuickRoute's `C_Timer.After(2)` init and its 0.1 s OnUpdate throttle).
    #[test]
    fn apply_delay_with_tick_fires_due_timers_and_reports_the_delay_as_elapsed() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            DELAY_PROBE = { fired = false, elapsed = 0 }
            C_Timer.After(0.05, function() DELAY_PROBE.fired = true end)
            local f = CreateFrame("Frame")
            f:SetScript("OnUpdate", function(_, elapsed) DELAY_PROBE.elapsed = DELAY_PROBE.elapsed + elapsed end)
            "#,
        )
        .unwrap();

        apply_delay_with_tick(&env, Some(80));

        let (fired, elapsed): (bool, f64) = env
            .eval("return DELAY_PROBE.fired, DELAY_PROBE.elapsed")
            .unwrap();
        assert!(fired, "a timer due after the sleep must have fired");
        assert!(
            elapsed >= 0.08,
            "OnUpdate must see the slept time, got {elapsed}"
        );
    }

    /// Each zero-delay timer of the chain gets a frame of its own, before `OnUpdate`. The steps
    /// are those of the wowless test 'OnUpdate invocation order'; the order is that of clean-room
    /// answer 513.
    #[test]
    fn delay_frames_run_one_timer_pass_and_then_on_update() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            ORDER_LOG = {}
            local frames = {}
            local function log(i) return function() table.insert(ORDER_LOG, i) end end
            local steps = {
                function()
                    for i = 1, 4 do
                        frames[i] = CreateFrame("Frame")
                        frames[i]:SetScript("OnUpdate", log(i))
                    end
                end,
                function()
                    frames[2]:SetScript("OnUpdate", nil)
                    frames[2]:SetScript("OnUpdate", log(2))
                end,
                function() frames[2]:SetScript("OnUpdate", nil) end,
                function() frames[2]:SetScript("OnUpdate", log(2)) end,
                function() for i = 1, 4 do frames[i]:Hide() end end,
            }
            local function run(index)
                steps[index]()
                if steps[index + 1] then C_Timer.After(0, function() run(index + 1) end) end
            end
            C_Timer.After(0, function() run(1) end)
            "#,
        )
        .unwrap();

        apply_delay_with_tick(&env, Some(240));

        let order: String = env.eval("return table.concat(ORDER_LOG, ',')").unwrap();
        let expected = if crate::client_profile::ACTIVE.shares_retail_12_api() {
            "1,2,3,4,1,2,3,4,1,3,4,1,3,4,2"
        } else {
            "4,3,2,1,4,3,2,1,4,3,1,2,4,3,1"
        };
        assert_eq!(order, expected);
    }

    #[test]
    fn apply_delay_with_tick_ends_when_the_session_quits() {
        let env = WowLuaEnv::new().unwrap();
        env.exec("C_Timer.After(0, function() ForceQuit() end)")
            .unwrap();

        let started = std::time::Instant::now();
        apply_delay_with_tick(&env, Some(20_000));

        assert!(env.state().borrow().simulator_exit_requested);
        assert!(started.elapsed() < std::time::Duration::from_secs(1));
    }

    #[test]
    fn apply_delay_with_tick_runs_updates_without_full_idle_ticks() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"DELAY_COUNT = 0; local f = CreateFrame('Frame'); f:SetScript('OnUpdate', function()
                local deadline = GetTime() + 0.02
                while GetTime() < deadline do end
                DELAY_COUNT = DELAY_COUNT + 1
            end)"#,
        )
        .unwrap();

        apply_delay_with_tick(&env, Some(240));
        let count: i64 = env.eval("return DELAY_COUNT").unwrap();
        assert!(
            count >= 10,
            "expected paced updates during delay, got {count}"
        );
    }

    /// The start picture of an action button alert: without a step after the
    /// timer, the texture shows its whole sheet.
    #[test]
    fn a_flipbook_that_a_timer_starts_has_its_first_cell_after_one_tick() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            local frame = CreateFrame("Frame", nil, UIParent)
            SHEET = frame:CreateTexture()
            SHEET:SetTexture("Interface\\Icons\\INV_Misc_QuestionMark")
            local group = SHEET:CreateAnimationGroup()
            local alpha = group:CreateAnimation("Alpha")
            alpha:SetOrder(1) alpha:SetDuration(0.001)
            alpha:SetFromAlpha(1) alpha:SetToAlpha(1)
            local book = group:CreateAnimation("FlipBook")
            book:SetOrder(2) book:SetDuration(0.7)
            book:SetFlipBookRows(6) book:SetFlipBookColumns(5) book:SetFlipBookFrames(30)
            C_Timer.After(0, function() group:Play() end)
            "#,
        )
        .unwrap();
        let right_and_bottom = || {
            env.eval::<(f64, f64)>("return select(7, SHEET:GetTexCoord())")
                .unwrap()
        };
        assert_eq!(right_and_bottom(), (1.0, 1.0));

        run_extra_update_ticks(&env, 1);

        let (right, bottom) = right_and_bottom();
        assert!((right - 0.2).abs() < 0.001, "right edge {right}");
        assert!((bottom - 1.0 / 6.0).abs() < 0.001, "bottom edge {bottom}");
    }

    #[test]
    fn the_lua_error_ticks_run_a_timer_of_the_last_update() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            STARTED, FIRED = 0, 0
            CreateFrame("Frame"):SetScript("OnUpdate", function()
                STARTED = STARTED + 1
                C_Timer.After(0, function() FIRED = FIRED + 1 end)
            end)
            "#,
        )
        .unwrap();

        run_lua_error_update_ticks(&env);

        let counts: (i64, i64) = env.eval("return STARTED, FIRED").unwrap();
        assert_eq!(counts, (3, 3));
    }
}
