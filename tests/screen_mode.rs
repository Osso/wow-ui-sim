#[cfg(not(any(feature = "client-ptr", feature = "client-wrath")))]
use crate::common::blizzard_addon_harness::{
    blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn login_state(env: &WowLuaEnv) -> (i32, bool, i32, bool) {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

    let return_count: i32 = env.eval("return select('#', C_Login.GetState())").unwrap();
    if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        assert_eq!(return_count, 1, "login state should be one table");
        env.eval(
            r#"
            local state = C_Login.GetState()
            assert(type(state) == "table")
            return state.auroraState, state.connectedToWoW,
                   state.wowConnectionState, state.hasRealmList
            "#,
        )
        .unwrap()
    } else {
        assert_eq!(
            return_count, 5,
            "legacy login state should have five values"
        );
        let (aurora, connected, connection, realm_list, waiting): (i32, bool, i32, bool, bool) =
            env.eval("return C_Login.GetState()").unwrap();
        assert!(!waiting);
        (aurora, connected, connection, realm_list)
    }
}

// R40/R44 (lt-a667 ANSWERS 30/51): NONE is 1 on these evidenced profiles.
// Retain historical expectations for profiles not covered by that answer.
fn expected_connection_none() -> i32 {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        1
    } else {
        0
    }
}

#[test]
fn login_screen_updates_glue_login_state() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::Login);

    assert!(env.eval::<bool>("return InGlue()").unwrap());
    assert!(env.eval::<bool>("return C_Glue.IsOnGlueScreen()").unwrap());
    assert!(!env.eval::<bool>("return IsLoggedIn()").unwrap());

    let (aurora_state, connected_to_wow, wow_connection_state, has_realm_list) = login_state(&env);
    let expected_aurora_state: i32 = env.eval("return LE_AURORA_STATE_NONE").unwrap();
    assert_eq!(aurora_state, expected_aurora_state);
    assert!(!connected_to_wow);
    assert_eq!(wow_connection_state, expected_connection_none());
    assert!(!has_realm_list);
}

#[test]
fn character_select_screen_updates_glue_login_state() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterSelect);

    assert!(env.eval::<bool>("return InGlue()").unwrap());
    assert!(env.eval::<bool>("return C_Glue.IsOnGlueScreen()").unwrap());
    assert!(!env.eval::<bool>("return IsLoggedIn()").unwrap());

    let (aurora_state, connected_to_wow, wow_connection_state, has_realm_list) = login_state(&env);
    let expected_aurora_state: i32 = env.eval("return LE_AURORA_STATE_NONE").unwrap();
    assert_eq!(aurora_state, expected_aurora_state);
    assert!(connected_to_wow);
    assert_eq!(wow_connection_state, expected_connection_none());
    assert!(!has_realm_list);
}

#[test]
fn character_create_screen_updates_glue_login_state() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);

    assert!(env.eval::<bool>("return InGlue()").unwrap());
    assert!(env.eval::<bool>("return C_Glue.IsOnGlueScreen()").unwrap());
    assert!(!env.eval::<bool>("return IsLoggedIn()").unwrap());

    let (aurora_state, connected_to_wow, wow_connection_state, has_realm_list) = login_state(&env);
    let expected_aurora_state: i32 = env.eval("return LE_AURORA_STATE_NONE").unwrap();
    assert_eq!(aurora_state, expected_aurora_state);
    assert!(connected_to_wow);
    assert_eq!(wow_connection_state, expected_connection_none());
    assert!(!has_realm_list);
}

#[test]
fn glue_login_permanent_defaults_remain_registered() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::Login);

    let defaults: (bool, bool, Option<String>, bool, bool, bool, bool) = env
        .eval(
            r#"
            local clearResult = C_Login.ClearLastError()
            return C_Login.IsLauncherLogin(),
                   C_Login.IsReconnectLoginPossible(),
                   C_Login.GetLastError(),
                   clearResult == nil,
                   C_Login.AttemptedLauncherLogin(),
                   C_Login.IsNewPlayer(),
                   C_Glue.IsFirstLoadThisSession()
        "#,
        )
        .expect("glue login defaults should be queryable");

    assert_eq!(defaults, (false, false, None, true, false, false, false));
}

#[test]
fn native_screen_dimensions_report_each_live_viewport() {
    let env = WowLuaEnv::new().unwrap();
    for (width, height, scale) in [(800.0, 600.0, 1.0), (1080.0, 720.0, 0.5)] {
        env.set_screen_size(width, height);
        let script = format!(
            r#"
            UIParent:SetScale({scale})
            assert(GetScreenWidth() == {width} / {scale}, 'live canvas width')
            assert(GetScreenHeight() == {height} / {scale}, 'live canvas height')
            local w, h = GetPhysicalScreenSize()
            assert(w == {width} and h == {height}, 'live physical size')
            assert(select('#', GetPhysicalScreenSize()) == 2, 'physical size arity')
            for _, query in ipairs({{GetScreenWidth, GetScreenHeight, GetPhysicalScreenSize}}) do
                assert(debug.getinfo(query, 'S').what == 'C', 'native screen query required')
            end
            "#
        );
        env.exec(&script).unwrap();
    }
}

#[test]
fn default_screen_size_matches_screen_globals_and_ui_parent() {
    let env = WowLuaEnv::new().unwrap();

    let screen_metrics: (f64, f64, f64, f64, i32, i32) = env
        .eval(
            r#"
        return GetScreenWidth(), GetScreenHeight(), UIParent:GetWidth(), UIParent:GetHeight(), GetPhysicalScreenSize()
    "#,
        )
        .unwrap();
    let (
        screen_width,
        screen_height,
        ui_parent_width,
        ui_parent_height,
        physical_width,
        physical_height,
    ) = screen_metrics;

    assert_eq!(screen_width, 1024.0);
    assert_eq!(screen_height, 768.0);
    assert_eq!(physical_width, 1024);
    assert_eq!(physical_height, 768);
    assert_eq!(ui_parent_width, 1024.0);
    assert_eq!(ui_parent_height, 768.0);
}

#[test]
fn screen_size_globals_follow_canvas_dimensions() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(813.0, 822.0);

    let (width, height, physical_width, physical_height): (f64, f64, i32, i32) = env
        .eval(
            r#"
        return GetScreenWidth(), GetScreenHeight(), GetPhysicalScreenSize()
    "#,
        )
        .unwrap();
    assert_eq!(width, 813.0);
    assert_eq!(height, 822.0);
    assert_eq!(physical_width, 813);
    assert_eq!(physical_height, 822);

    env.set_screen_size(1646.0, 822.0);
    let (width, height, physical_width, physical_height): (f64, f64, i32, i32) = env
        .eval(
            r#"
        return GetScreenWidth(), GetScreenHeight(), GetPhysicalScreenSize()
    "#,
        )
        .unwrap();
    assert_eq!(width, 1646.0);
    assert_eq!(height, 822.0);
    assert_eq!(physical_width, 1646);
    assert_eq!(physical_height, 822);
}

#[test]
fn screen_size_globals_report_ui_units_after_ui_parent_scale() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_size(1024.0, 768.0);

    let (width, height, physical_width, physical_height): (f64, f64, i32, i32) = env
        .eval(
            r#"
        UIParent:SetScale(0.64)
        return GetScreenWidth(), GetScreenHeight(), GetPhysicalScreenSize()
    "#,
        )
        .unwrap();

    assert!((width - 1600.0).abs() < 0.001);
    assert!((height - 1200.0).abs() < 0.001);
    assert_eq!(physical_width, 1024);
    assert_eq!(physical_height, 768);
}

#[test]
fn physical_display_input_matches_captured_wow_ui_dimensions() {
    let env = WowLuaEnv::new().expect("create environment");
    env.set_display_size(3440.0, 1440.0)
        .expect("set captured physical display");
    env.exec(
        r#"
        assert(SetCVar("uiScale", "0.79999995231628"))
        assert(SetCVar("useUiScale", "1"))
        local pw, ph = GetPhysicalScreenSize()
        assert(pw == 3440 and ph == 1440)
        assert(math.abs(GetScreenWidth() - 2293.333251953125) < 0.001,
               "physical pixels must not be used as base UI canvas units")
        assert(math.abs(GetScreenHeight() - 960.0001220703125) < 0.001)
        local left, bottom, width, height = UIParent:GetRect()
        assert(left == 0 and bottom == 0)
        assert(math.abs(width - 2293.333251953125) < 0.001)
        assert(math.abs(height - 960.0001220703125) < 0.001)
        assert(math.abs(UIParent:GetEffectiveScale() - 0.7999999523162842) < 0.00001)
        assert(math.abs(ConvertPixelsToUI(1440, 0.8) - 960) < 0.001)
        "#,
    )
    .expect("physical display and UI units must match the live capture");

    env.set_display_size(1920.0, 1080.0)
        .expect("resize physical display");
    env.exec(
        r#"
        local width, height = GetPhysicalScreenSize()
        assert(width == 1920 and height == 1080)
        assert(math.abs(GetScreenWidth() - 1706.6667) < 0.001)
        assert(math.abs(GetScreenHeight() - 960) < 0.001)
        "#,
    )
    .expect("display resize must retain scale and update aspect ratio");
}

#[cfg(not(any(feature = "client-ptr", feature = "client-wrath")))]
const GRAPHICS_ADAPTER_SCRIPT: &str = r#"
    local options = __video_adapter_options()
    local function hasAdapter(name)
        for _, option in ipairs(options) do
            if option.value == name then return true end
        end
        return false
    end
    assert(hasAdapter("Integrated Test Adapter"), "integrated adapter missing from graphics options")
    assert(hasAdapter("External Test Adapter"), "external adapter missing from graphics options")
    SetCVar("gxAdapter", "External Test Adapter")
    assert(Settings.GetValue("PROXY_GX_ADAPTER") == "External Test Adapter",
           "graphics setting should show the selected adapter")
"#;

#[cfg(not(any(feature = "client-ptr", feature = "client-wrath")))]
const FIRST_DISPLAY_SCRIPT: &str = r#"
    local function hasResolution(options, value)
        for _, option in ipairs(options) do
            if option.value == value then return true end
        end
        return false
    end
    assert(hasResolution(__video_resolution_options(), "1280x720"), "initial options")
    assert(Settings.GetValue("PROXY_RESOLUTION") == "1280x720", "initial setting value")
    Settings.SetValue("PROXY_RESOLUTION", "1600x900", true)
    local size = C_VideoOptions.GetCurrentGameWindowSize()
    local physicalWidth, physicalHeight = GetPhysicalScreenSize()
    assert(size.x == 1600 and size.y == 900, "C_VideoOptions did not read updated model")
    assert(physicalWidth == 1600 and physicalHeight == 900, "physical display did not update")
    assert(Settings.GetValue("PROXY_RESOLUTION") == "1600x900", "consumer value did not update")
"#;

#[cfg(not(any(feature = "client-ptr", feature = "client-wrath")))]
const SECOND_DISPLAY_SCRIPT: &str = r#"
    local hasResolution = false
    for _, option in ipairs(__video_resolution_options()) do
        if option.value == "2560x1440" then hasResolution = true end
    end
    assert(hasResolution, "second display missing from consumer options")
    assert(Settings.GetValue("PROXY_RESOLUTION") == "2560x1440", "second consumer value")
"#;

#[cfg(not(any(feature = "client-ptr", feature = "client-wrath")))]
#[test]
fn original_graphics_adapter_setting_uses_host_model() {
    let env = load_graphics_consumer(1920.0, 1080.0);
    env.set_gx_adapter_info(&[
        ("Integrated Test Adapter", true, false),
        ("External Test Adapter", false, true),
    ]);
    env.exec(GRAPHICS_ADAPTER_SCRIPT)
        .expect("original Graphics adapter setting should show supplied host adapters");
}

#[cfg(not(any(feature = "client-ptr", feature = "client-wrath")))]
#[test]
fn original_graphics_setting_applies_two_window_sizes() {
    let env = load_graphics_consumer(1024.0, 768.0);
    env.exec(
        r#"
        assert(Settings.GetValue("PROXY_RESOLUTION") == "1024x768")
        Settings.SetValue("PROXY_RESOLUTION", "1280x720", true)
        assert(C_VideoOptions.GetCurrentGameWindowSize().x == 1280)
        assert(Settings.GetValue("PROXY_RESOLUTION") == "1280x720")
        Settings.SetValue("PROXY_RESOLUTION", "1600x900", true)
        assert(C_VideoOptions.GetCurrentGameWindowSize().x == 1600)
        assert(Settings.GetValue("PROXY_RESOLUTION") == "1600x900")
        "#,
    )
    .expect("original Graphics settings should apply both selected resolutions");
}

#[cfg(not(any(feature = "client-ptr", feature = "client-wrath")))]
#[test]
fn original_graphics_resolution_setting_tracks_display_model() {
    load_graphics_consumer(1280.0, 720.0)
        .exec(FIRST_DISPLAY_SCRIPT)
        .expect("original Graphics resolution setting should update display state");
    load_graphics_consumer(2560.0, 1440.0)
        .exec(SECOND_DISPLAY_SCRIPT)
        .expect("original Graphics setting should read a second configured display size");
}

#[cfg(not(any(feature = "client-ptr", feature = "client-wrath")))]
fn load_graphics_consumer(width: f32, height: f32) -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    env.set_display_size(width, height)
        .expect("set physical display size");
    load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_Settings_Shared"], &[]);
    env.exec(include_str!("screen_mode_video_options_capture.lua"))
        .expect("instrument dropdown creation for behavior test");
    let loaded = load_blizzard_addon_closure_into_env(
        &env,
        &ui,
        &["Blizzard_SettingsDefinitions_Shared"],
        &[],
    );
    assert!(
        loaded
            .iter()
            .any(|name| name == "Blizzard_SettingsDefinitions_Shared")
    );
    env.fire_event("VARIABLES_LOADED")
        .expect("allow Settings registrants to run");
    env.fire_event("PLAYER_ENTERING_WORLD")
        .expect("run original game Graphics settings registrant");
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

#[test]
fn invalid_physical_display_dimensions_leave_screen_state_unchanged() {
    let env = WowLuaEnv::new().expect("create environment");
    for dimensions in [
        (0.0, 1440.0),
        (3440.0, 0.0),
        (f32::NAN, 1440.0),
        (3440.0, f32::INFINITY),
    ] {
        assert!(env.set_display_size(dimensions.0, dimensions.1).is_err());
    }
    let metrics: (f64, f64, f64, f64) = env
        .eval("return GetScreenWidth(), GetScreenHeight(), GetPhysicalScreenSize()")
        .expect("read unchanged screen metrics");
    assert_eq!(metrics, (1024.0, 768.0, 1024.0, 768.0));
}
