//! Retail documented-API gap lane 90: `GetCurrentGraphicsSetting` and
//! `SetCurrentGraphicsSetting`.
//!
//! Graphics consumer: the `TOGGLEGRAPHICSSETTINGS` binding in
//! Blizzard_FrameXML `Bindings_Standard.xml:1417-1428`, loaded on Retail
//! by `load_profile_game_bindings` (`src/loader/addon.rs`). When the
//! `RAIDsettingsEnabled` CVar is true it reads
//! `GetCurrentGraphicsSetting()`, flips between 0 and 1 via
//! `SetCurrentGraphicsSetting`, and posts a notice to `UIErrorsFrame`.
//!
//! `C_AddOnProfiler.MeasureCall` / `AddMeasuredCallEvent` are NOT
//! implemented here: rejected (see `docs/specs/api-gaps-90.md`).
#![cfg(feature = "client-retail")]

const GRAPHICS_LUA: &str = r#"
    assert(type(GetCurrentGraphicsSetting) == "function",
        "GetCurrentGraphicsSetting must be registered")
    assert(type(SetCurrentGraphicsSetting) == "function",
        "SetCurrentGraphicsSetting must be registered")

    -- Falsification 1: a no-op setter leaves the stored setting untouched.
    local real_set = SetCurrentGraphicsSetting
    SetCurrentGraphicsSetting = function() end
    local before = GetCurrentGraphicsSetting()
    SetCurrentGraphicsSetting(1 - before)
    assert(GetCurrentGraphicsSetting() == before,
        "no-op setter must not move the stored setting")
    SetCurrentGraphicsSetting = real_set

    -- Falsification 2: a constant getter fails. With the getter pinned
    -- the consumer would always take the same branch; the stored value
    -- must instead round-trip both directions.
    SetCurrentGraphicsSetting(1)
    assert(GetCurrentGraphicsSetting() == 1, "setting must read back 1")
    SetCurrentGraphicsSetting(0)
    assert(GetCurrentGraphicsSetting() == 0, "setting must read back 0")

    -- INFERRED 0/1 domain: out-of-domain writes are rejected without mutation.
    assert(not pcall(SetCurrentGraphicsSetting, 2),
        "setting 2 must be rejected")
    assert(not pcall(SetCurrentGraphicsSetting, -1),
        "setting -1 must be rejected")
    assert(GetCurrentGraphicsSetting() == 0,
        "rejected writes must not move the stored setting")
"#;

#[test]
fn graphics_setting_round_trips_and_rejects_out_of_domain() {
    let env = crate::common::panel_fixtures::setup_env();
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(GRAPHICS_LUA).unwrap();
    let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
    assert!(errors.is_empty(), "lua errors: {errors:?}");
}

#[test]
fn toggle_graphics_binding_uses_original_consumer() {
    let env = crate::common::panel_fixtures::setup_env();
    // The binding body reads its notices from generated global strings
    // that the panel fixture does not load; supply sentinels so the
    // posted text proves which branch the original body took.
    env.exec("GRAPHICS_SETTING_RAID_NOTICE = 'raid-notice'; GRAPHICS_SETTING_NORMAL_NOTICE = 'normal-notice'")
        .unwrap();
    crate::common::panel_fixtures::clear_recorded_lua_errors(&env);
    env.exec(
        r#"
        assert(type(GetCurrentGraphicsSetting) == "function"
            and type(SetCurrentGraphicsSetting) == "function",
            "graphics setting pair must be registered")
        assert(UIErrorsFrame, "UIErrorsFrame must load")
        assert(SetBinding("F12", "TOGGLEGRAPHICSSETTINGS"),
            "test key must bind to the original action")
        assert(GetBindingAction("F12") == "TOGGLEGRAPHICSSETTINGS")

        __graphics_notices = {}
        hooksecurefunc(UIErrorsFrame, "AddMessage", function(_, text)
            __graphics_notices[#__graphics_notices + 1] = text
        end)

        SetCVar("RAIDsettingsEnabled", "1")
        SetCurrentGraphicsSetting(0)
        "#,
    )
    .unwrap();
    env.send_key_press("F12", None).unwrap();
    let (setting, notices): (f64, f64) = env
        .eval("return GetCurrentGraphicsSetting(), #__graphics_notices")
        .unwrap();
    assert_eq!((setting, notices), (1.0, 1.0));
    let first: String = env
        .eval("return __graphics_notices[1]")
        .unwrap();
    assert_eq!(first, "raid-notice");
    env.send_key_press("F12", None).unwrap();
    let (setting, second): (f64, String) = env
        .eval("return GetCurrentGraphicsSetting(), __graphics_notices[2]")
        .unwrap();
    assert_eq!((setting, second.as_str()), (0.0, "normal-notice"));
    // Falsification: with the gate CVar off the original binding body
    // must not touch the setting at all.
    env.exec("SetCVar('RAIDsettingsEnabled', '0')").unwrap();
    env.send_key_press("F12", None).unwrap();
    let (setting, notices): (f64, f64) = env
        .eval("return GetCurrentGraphicsSetting(), #__graphics_notices")
        .unwrap();
    assert_eq!((setting, notices), (0.0, 2.0));
    let errors = crate::common::panel_fixtures::recorded_lua_errors(&env);
    assert!(errors.is_empty(), "lua errors: {errors:?}");
}
