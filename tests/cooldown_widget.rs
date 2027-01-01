use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::widget::{Color, CooldownSource};

#[test]
fn cooldown_consumes_real_duration_proxy_and_updates() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local d = C_DurationUtil.CreateDuration()
        local cd = CreateFrame('Cooldown', 'DurationProxyCooldown')
        d:SetTimeFromStart(10, 20, 2)
        cd:SetCooldownFromDurationObject(d)
        local start, total = cd:GetCooldownTimes()
        assert(start == 10000 and total == 20000)
        CooldownDurationProbe = d
    "#,
    )
    .unwrap();
    {
        let state = env.state().borrow();
        let id = state
            .widgets
            .get_id_by_name("DurationProxyCooldown")
            .unwrap();
        assert_eq!(state.widgets.get(id).unwrap().cooldown_mod_rate, 2.0);
    }
    env.exec(
        r#"
        local d = CooldownDurationProbe
        local cd = DurationProxyCooldown
        d:SetTimeFromStart(30, 12, 3)
        cd:SetCooldownFromDurationObject(d)
        start, total = cd:GetCooldownTimes()
        assert(start == 30000 and total == 12000)
    "#,
    )
    .unwrap();
    let state = env.state().borrow();
    let id = state
        .widgets
        .get_id_by_name("DurationProxyCooldown")
        .unwrap();
    assert_eq!(state.widgets.get(id).unwrap().cooldown_mod_rate, 3.0);
    drop(state);
    env.exec(
        r#"
        local d = C_DurationUtil.CreateDuration()
        DurationProxyCooldown:SetCooldownFromDurationObject(d)
        local start, total = DurationProxyCooldown:GetCooldownTimes()
        assert(start == 0 and total == 0)
        d:SetTimeFromStart(10, 20, 2)
        DurationProxyCooldown:SetCooldownFromDurationObject(d)
        d:Reset()
        DurationProxyCooldown:SetCooldownFromDurationObject(d)
        start, total = DurationProxyCooldown:GetCooldownTimes()
        assert(start == 0 and total == 0)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn tainted_cooldown_transfer_keeps_secret_timing_out_of_lua() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        CooldownTransferProbe = CreateFrame('Cooldown', 'CooldownTransferProbe')
        local cd = CooldownTransferProbe
        local nonzero = C_DurationUtil.CreateDuration()
        nonzero:SetTimeFromStart(secretwrap(13, 42, 3))
        local zero = C_DurationUtil.CreateDuration()
        zero:SetTimeFromStart(secretwrap(3, 0, 1))
        local function transfer()
            cd:SetCooldown(7, 9)
            cd:SetCooldownFromDurationObject(zero, false)
            assert(issecretvalue((cd:GetCooldownTimes())))
            cd:SetCooldownFromDurationObject(nonzero, false)
            for _, method in ipairs({'GetCooldownTimes', 'GetCooldownDuration', 'GetCooldownDisplayDuration'}) do
                assert(issecretvalue((cd[method](cd))), method)
            end
            assert(issecretvalue(nonzero:GetTotalDuration()))
            assert(debug.getstacktaint() == 'CooldownTransferProbe')
        end
        debug.setobjecttaint(transfer, 'CooldownTransferProbe')
        transfer()
    "#).unwrap();
    assert_eq!(
        cooldown_timing(&env, "CooldownTransferProbe"),
        (13.0, 14.0, 42000.0, 3.0)
    );
}

fn cooldown_timing(env: &WowLuaEnv, name: &str) -> (f64, f64, f64, f64) {
    let state = env.state().borrow();
    let id = state.widgets.get_id_by_name(name).unwrap();
    let frame = state.widgets.get(id).unwrap();
    (
        frame.cooldown_start,
        frame.cooldown_duration,
        frame.cooldown_display_duration_ms,
        frame.cooldown_mod_rate,
    )
}

#[test]
fn cooldown_clear_resets_timing_and_rate() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        DirectClear = CreateFrame("Cooldown", "DirectClear")
        DirectClear:SetCooldown(12.5, 6.25, 2.5)
        "#,
    )
    .unwrap();
    assert_eq!(
        cooldown_timing(&env, "DirectClear"),
        (12.5, 2.5, 6250.0, 2.5)
    );
    env.exec(
        r#"
        DirectClear:Clear()
        local start, duration = DirectClear:GetCooldownTimes()
        assert(start == 0 and duration == 0)
        assert(DirectClear:GetCooldownDuration() == 0)
        assert(DirectClear:GetCooldownDisplayDuration() == 0)
        "#,
    )
    .unwrap();
    assert_eq!(cooldown_timing(&env, "DirectClear"), (0.0, 0.0, 0.0, 1.0));
}

#[test]
fn cooldown_set_cooldown_stores_timing_and_defaults_rate() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        DirectSet = CreateFrame("Cooldown", "DirectSet")
        DirectSet:SetCooldown(12.5, 6.25, 2.5)
        local start, duration = DirectSet:GetCooldownTimes()
        assert(start == 12500 and duration == 6250)
        -- RuneButtonMixin:ShowAsOnCooldown compares this sum with seconds input.
        local oldEnd = (start + duration) / 1000
        assert(oldEnd == 12.5 + 6.25)
        assert(DirectSet:GetCooldownDuration() == 6250)
        assert(DirectSet:GetCooldownDisplayDuration() == 6250)
        "#,
    )
    .unwrap();
    assert_eq!(cooldown_timing(&env, "DirectSet"), (12.5, 2.5, 6250.0, 2.5));
    env.exec("DirectSet:SetCooldown(20.25, 3.5); assert(DirectSet:GetCooldownDuration() == 3500)")
        .unwrap();
    assert_eq!(
        cooldown_timing(&env, "DirectSet"),
        (20.25, 3.5, 3500.0, 1.0)
    );
}

#[test]
fn cooldown_getters_round_two_times_and_do_not_scale_by_the_rate() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local cd = CreateFrame("Cooldown")
        for rate, expected in pairs({ [0.5] = 10000, [2] = 10000, [3] = 9999 }) do
            cd:SetCooldown(20, 10, rate)
            local start, duration = cd:GetCooldownTimes()
            assert(start == 20000 and duration == expected, rate .. ": " .. duration)
            assert(cd:GetCooldownDuration() == expected)
        end
        "#,
    )
    .unwrap();
}

/// 0, a negative rate and a rate below 2^-22 count as 1, without an error.
#[test]
fn cooldown_rates_without_a_meaning_become_one() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("InvalidRate = CreateFrame('Cooldown', 'InvalidRate')")
        .unwrap();
    for (rate, stored) in [
        ("nil", 1.0),
        ("0", 1.0),
        ("-2", 1.0),
        ("2 ^ -23", 1.0),
        ("0.5", 0.5),
    ] {
        env.exec(&format!("InvalidRate:SetCooldown(20, 10, {rate})"))
            .unwrap();
        assert_eq!(
            cooldown_timing(&env, "InvalidRate"),
            (20.0, 10.0 / stored, 10000.0, stored),
            "rate {rate}"
        );
    }
}

#[test]
fn cooldown_set_duration_starts_now_and_defaults_rate() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        DirectDuration = CreateFrame("Cooldown", "DirectDuration")
        DirectDuration:SetCooldown(12.5, 6.25, 2.5)
        DirectDuration:SetCooldownDuration(4.75, 1.5)
        local start, duration = DirectDuration:GetCooldownTimes()
        assert(start == 100000 and duration == 4751, "native rounds two times")
        assert(DirectDuration:GetCooldownDuration() == 4751)
        assert(DirectDuration:GetCooldownDisplayDuration() == 4750)
        "#,
    )
    .unwrap();
    assert_eq!(
        cooldown_timing(&env, "DirectDuration"),
        (100.0, 3.167, 4750.0, 1.5)
    );
    env.exec("DirectDuration:SetCooldownDuration(2.25); DirectDuration:SetCooldownDuration(0)")
        .unwrap();
    assert_eq!(
        cooldown_timing(&env, "DirectDuration"),
        (100.0, 2.25, 2250.0, 1.0)
    );
}

#[test]
fn cooldown_set_unix_stores_whole_unix_seconds() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        DirectUnix = CreateFrame("Cooldown", "DirectUnix")
        DirectUnix:SetCooldownUNIX(1700000000.25, 8.5, 2)
        local start, duration = DirectUnix:GetCooldownTimes()
        assert(start == 1700000000 and duration == 8)
        assert(DirectUnix:GetCooldownDisplayDuration() == 4000)
        "#,
    )
    .unwrap();
    assert_eq!(
        cooldown_timing(&env, "DirectUnix"),
        (1700000000.0, 4.0, 4000.0, 2.0)
    );
    env.exec("DirectUnix:SetCooldownUNIX(1700000100.5, 3.25)")
        .unwrap();
    assert_eq!(
        cooldown_timing(&env, "DirectUnix"),
        (1700000100.0, 3.0, 3000.0, 1.0)
    );
}

#[test]
fn cooldown_zero_duration_respects_clear_if_zero() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        ZeroDuration = C_DurationUtil.CreateDuration()
        PreserveCooldown = CreateFrame("Cooldown", "PreserveCooldown")
        ClearCooldown = CreateFrame("Cooldown", "ClearCooldown")
        PreserveCooldown:SetCooldown(7, 9, 2)
        ClearCooldown:SetCooldown(11, 15, 3)
        PreserveCooldown:SetCooldownFromDurationObject(ZeroDuration, false)
        "#,
    )
    .unwrap();
    assert_eq!(
        cooldown_timing(&env, "PreserveCooldown"),
        (7.0, 4.5, 9000.0, 2.0)
    );
    assert_eq!(
        cooldown_timing(&env, "ClearCooldown"),
        (11.0, 5.0, 15000.0, 3.0)
    );
    for arguments in ["ZeroDuration", "ZeroDuration, true"] {
        env.exec(&format!(
            "ClearCooldown:SetCooldown(11, 15, 3); ClearCooldown:SetCooldownFromDurationObject({arguments})"
        ))
        .unwrap();
        assert_eq!(cooldown_timing(&env, "ClearCooldown"), (0.0, 0.0, 0.0, 1.0));
        assert_eq!(
            cooldown_timing(&env, "PreserveCooldown"),
            (7.0, 4.5, 9000.0, 2.0)
        );
    }
}

#[test]
fn cooldown_nonzero_duration_updates_regardless_of_clear_flag() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        NonzeroDuration = C_DurationUtil.CreateDuration()
        NonzeroDuration:SetTimeFromStart(30, 12, 3)
        UpdatedCooldown = CreateFrame("Cooldown", "UpdatedCooldown")
        OtherCooldown = CreateFrame("Cooldown", "OtherCooldown")
        OtherCooldown:SetCooldown(7, 9, 2)
        "#,
    )
    .unwrap();
    for arguments in [
        "NonzeroDuration",
        "NonzeroDuration, true",
        "NonzeroDuration, false",
    ] {
        env.exec(&format!(
            "UpdatedCooldown:SetCooldown(11, 15, 2); UpdatedCooldown:SetCooldownFromDurationObject({arguments})"
        ))
        .unwrap();
        assert_eq!(
            cooldown_timing(&env, "UpdatedCooldown"),
            (30.0, 4.0, 12000.0, 3.0)
        );
        assert_eq!(
            cooldown_timing(&env, "OtherCooldown"),
            (7.0, 4.5, 9000.0, 2.0)
        );
    }
}

#[test]
fn cooldown_duration_method_errors_propagate() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local cd = CreateFrame('Cooldown')
        for _, name in ipairs({'IsZero', 'GetStartTime', 'GetTotalDuration', 'GetModRate'}) do
            for _, lookupError in ipairs({false, true}) do
                cd:SetCooldown(7, 9, 2)
                local methods = {
                    IsZero = function() return false end,
                    GetStartTime = function() return 10 end,
                    GetTotalDuration = function() return 20 end,
                    GetModRate = function() return 2 end,
                }
                local proxy = setmetatable({}, {__index = function(_, key)
                    if key == name then
                        if lookupError then error('lookup:' .. name) end
                        return function() error('call:' .. name) end
                    end
                    return methods[key]
                end})
                local ok, message = pcall(cd.SetCooldownFromDurationObject, cd, proxy)
                assert(not ok and string.find(message, name, 1, true))
                local start, total = cd:GetCooldownTimes()
                assert(start == 7000 and total == 9000)
            end
        end
    "#,
    )
    .unwrap();
}

#[test]
fn cooldown_set_tex_coord_range_persists_vector_bounds() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local cd = CreateFrame("Cooldown", "CooldownTexCoordProbe", UIParent)
        local low = { x = 0.125, y = 0.25 }
        local high = { x = 0.75, y = 0.875, GetXY = function() error("GetXY ran") end }
        cd:SetSwipeTexture("Interface\\Cooldown\\swipe")
        cd:SetTexCoordRange(low, high)
        "#,
    )
    .unwrap();

    let state = env.state().borrow();
    let cooldown_id = state
        .widgets
        .get_id_by_name("CooldownTexCoordProbe")
        .unwrap();
    let cooldown = state.widgets.get(cooldown_id).unwrap();

    assert_eq!(
        cooldown.cooldown_tex_coord_range,
        Some((0.125, 0.25, 0.75, 0.875)),
        "SetTexCoordRange should parse WoW-style Vector2D tables and persist swipe UV bounds"
    );
}

#[test]
fn cooldown_set_tex_coord_range_gives_a_field_error_to_the_caller() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local cd = CreateFrame("Cooldown")
        local low = { x = 0, y = 0 }
        local high = setmetatable({}, { __index = function() error("field failed") end })
        local ok, message = pcall(cd.SetTexCoordRange, cd, low, high)
        assert(not ok and string.find(message, "field failed", 1, true), tostring(message))
        assert(not pcall(cd.SetTexCoordRange, cd, low, 1))
        "#,
    )
    .unwrap();
}

#[test]
fn cooldown_threshold_storage_preserves_fractional_units_and_independence() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local cd = CreateFrame('Cooldown')
        assert(cd:GetMinimumCountdownDuration() == 2000)
        assert(cd:GetCountdownAbbrevThreshold() == 120)
        cd:SetCountdownMillisecondsThreshold(3.25)
        cd:SetMinimumCountdownDuration(91000.5)
        cd:SetCountdownAbbrevThreshold(91.25)
        assert(cd:GetMinimumCountdownDuration() == 91000.5)
        assert(cd:GetCountdownAbbrevThreshold() == 91.25)
        assert(cd:GetCountdownMillisecondsThreshold() == 3.25)
        cd:SetMinimumCountdownDuration(90999.5)
        assert(cd:GetMinimumCountdownDuration() == 90999.5)
        assert(cd:GetCountdownAbbrevThreshold() == 91.25)
        cd:SetCountdownAbbrevThreshold(3601)
        assert(cd:GetCountdownAbbrevThreshold() == 3601)
        assert(cd:GetMinimumCountdownDuration() == 90999.5)
        cd:SetCountdownAbbrevThreshold(59)
        assert(cd:GetCountdownAbbrevThreshold() == 59)
        cd:SetMinimumCountdownDuration(0)
        cd:SetCountdownAbbrevThreshold(0)
        assert(cd:GetMinimumCountdownDuration() == 0)
        assert(cd:GetCountdownAbbrevThreshold() == 0)
        assert(cd:GetCountdownMillisecondsThreshold() == 3.25)
        "#,
    )
    .unwrap();
}

#[test]
fn cooldown_widget_methods_persist_runtime_state() {
    let env = WowLuaEnv::new().unwrap();

    let result: String = env
        .eval(
            r#"
            local cd = CreateFrame("Cooldown", "TestCooldown", UIParent)
            TestCooldownFont = {
                __font = "Fonts\\FRIZQT__.TTF",
                __height = 14,
                __outline = "OUTLINE",
            }

            if cd:GetCooldownDisplayDuration() ~= 0 then
                return "display_duration_should_default_zero"
            end
            if cd:GetDrawBling() ~= true then
                return "draw_bling_should_default_true"
            end
            if cd:GetDrawSwipe() ~= true then
                return "draw_swipe_should_default_true"
            end
            if math.abs(cd:GetEdgeScale() - math.sqrt(2)) > 0.000001 then
                return "edge_scale_should_default_to_a_plain_edge"
            end
            if cd:GetMinimumCountdownDuration() ~= 2000 then
                return "minimum_countdown_should_default_to_2000_ms"
            end
            if cd:GetUseAuraDisplayTime() ~= false then
                return "use_aura_display_time_should_default_false"
            end

            cd:SetDrawBling(false)
            cd:SetDrawEdge(true)
            cd:SetDrawSwipe(false)
            cd:SetUseCircularEdge(true)
            if cd:GetEdgeScale() ~= 1 then
                return "a_circular_edge_should_have_scale_one"
            end
            cd:SetEdgeScale(1.5)
            cd:SetEdgeColor(0.1, 0.2, 0.3, 0.4)
            cd:SetEdgeTexture("Interface\\Cooldown\\edge", 0.7, 0.6, 0.5, 0.4)
            cd:SetSwipeTexture("Interface\\Cooldown\\swipe")
            cd:SetBlingTexture("Interface\\Cooldown\\bling")
            cd:SetCountdownAbbrevThreshold(5)
            cd:SetUseAuraDisplayTime(true)
            cd:SetMinimumCountdownDuration(2500)
            cd:SetCountdownFont("TestCooldownFont")
            cd:SetCooldownFromExpirationTime(20, 8, 1.25)

            local startTime, duration = cd:GetCooldownTimes()
            if startTime ~= 12000 or duration ~= 8000 then
                return "expiration_time_should_convert_to_start_and_duration"
            end
            if cd:GetCooldownDisplayDuration() ~= 8000 then
                return "display_duration_should_be_milliseconds"
            end
            if cd:GetDrawBling() ~= false then
                return "draw_bling_should_round_trip"
            end
            if cd:GetDrawEdge() ~= true then
                return "draw_edge_should_round_trip"
            end
            if cd:GetDrawSwipe() ~= false then
                return "draw_swipe_should_round_trip"
            end
            if cd:GetEdgeScale() ~= 1.5 then
                return "edge_scale_should_round_trip"
            end
            if cd:GetMinimumCountdownDuration() ~= 2500 then
                return "minimum_countdown_should_round_trip"
            end
            if cd:GetUseAuraDisplayTime() ~= true then
                return "use_aura_display_time_should_round_trip"
            end

            local countdown = cd:GetCountdownFontString()
            if countdown == nil then
                return "countdown_font_string_should_exist"
            end
            if countdown:GetObjectType() ~= "FontString" then
                return "countdown_font_string_should_be_fontstring"
            end

            local durationObject = {
                GetStartTime = function() return 30 end,
                GetTotalDuration = function() return 4 end,
                GetModRate = function() return 2 end,
                IsZero = function() return false end,
            }
            cd:SetCooldownFromDurationObject(durationObject, true)
            startTime, duration = cd:GetCooldownTimes()
            if startTime ~= 30000 or duration ~= 4000 then
                return "duration_object_should_update_cooldown"
            end
            if cd:GetCooldownDisplayDuration() ~= 4000 then
                return "duration_object_display_duration_should_use_milliseconds"
            end

            local zeroDurationObject = {
                GetStartTime = function() return 99 end,
                GetTotalDuration = function() return 0 end,
                GetModRate = function() return 1 end,
                IsZero = function() return true end,
            }
            cd:SetCooldownFromDurationObject(zeroDurationObject, true)
            startTime, duration = cd:GetCooldownTimes()
            if startTime ~= 0 or duration ~= 0 then
                return "zero_duration_object_should_clear_cooldown"
            end

            return "ok"
            "#,
        )
        .unwrap();

    assert_eq!(result, "ok");

    let state = env.state().borrow();
    let cooldown_id = state.widgets.get_id_by_name("TestCooldown").unwrap();
    let cooldown = state.widgets.get(cooldown_id).unwrap();

    assert_eq!(cooldown.cooldown_edge_scale, 1.5);
    assert_eq!(cooldown.cooldown_min_countdown_duration_ms, 2500.0);
    assert_eq!(
        cooldown.cooldown_edge.source,
        Some(CooldownSource::File(
            "Interface\\Cooldown\\edge".to_string()
        ))
    );
    assert_eq!(
        cooldown.cooldown_swipe.source,
        Some(CooldownSource::File(
            "Interface\\Cooldown\\swipe".to_string()
        ))
    );
    assert_eq!(
        cooldown.cooldown_bling.source,
        Some(CooldownSource::File(
            "Interface\\Cooldown\\bling".to_string()
        ))
    );
    assert_eq!(cooldown.cooldown_countdown_abbrev_threshold_seconds, 5.0);
    assert!(cooldown.cooldown_use_aura_display_time);
    assert_eq!(
        cooldown.cooldown_edge.color,
        Color::new(0.7, 0.6, 0.5, 0.4),
        "SetEdgeTexture color arguments should persist the cooldown edge tint"
    );
    let countdown_id = cooldown.cooldown_countdown_font_string_id.expect(
        "SetCountdownFont/GetCountdownFontString should create and retain a countdown fontstring",
    );
    let countdown = state.widgets.get(countdown_id).unwrap();
    assert_eq!(countdown.font.as_deref(), Some("Fonts\\FRIZQT__.TTF"));
    assert_eq!(countdown.font_size, 14.0);
}

#[test]
fn cooldown_widgets_accept_on_cooldown_done_scripts() {
    let env = WowLuaEnv::new().unwrap();

    let result: bool = env
        .eval(
            r#"
            local cd = CreateFrame("Cooldown", "CooldownScriptProbe", UIParent)
            return pcall(function()
                cd:SetScript("OnCooldownDone", function() end)
            end)
            "#,
        )
        .unwrap();

    assert!(
        result,
        "Cooldown widgets should accept the Blizzard OnCooldownDone script handler"
    );
}

// Answer 222 A2/A3: start = now, 20 s, rate 2. The Cooldown ends at now + 20.
#[test]
fn cooldown_from_rated_duration_object_ends_at_start_plus_duration() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local d = C_DurationUtil.CreateDuration()
        d:SetTimeFromStart(100, 20, 2)
        local cd = CreateFrame('Cooldown', 'RatedDurationCooldown')
        cd:SetCooldownFromDurationObject(d)
        local start, total = cd:GetCooldownTimes()
        assert(start == 100000 and total == 20000)
        assert(cd:GetCooldownDisplayDuration() == 20000)
    "#,
    )
    .unwrap();
    let (start, stored, _, rate) = cooldown_timing(&env, "RatedDurationCooldown");
    assert_eq!((start, stored, rate), (100.0, 10.0, 2.0));
    // The widget stores duration / modRate and runs it at modRate.
    assert_eq!(start + stored * rate, 120.0);
}

// Answer 222 A3: the Cooldown keeps the end of the object. Retail, PTR and Forever give an
// end-set and a start-set object a start of 1 ms. Mists passes start and total; the other Classic
// clients following Mists is inferred.
#[test]
fn cooldown_from_duration_object_keeps_the_end_when_the_start_is_limited() {
    let env = WowLuaEnv::new().unwrap();
    let limits = cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    env.exec(
        r#"
        local ended = C_DurationUtil.CreateDuration()
        ended:SetTimeFromEnd(10, 30, 1)
        CreateFrame('Cooldown', 'EndSetCooldown'):SetCooldownFromDurationObject(ended)
        local started = C_DurationUtil.CreateDuration()
        started:SetTimeFromStart(0, 20)
        CreateFrame('Cooldown', 'StartZeroCooldown'):SetCooldownFromDurationObject(started)
    "#,
    )
    .unwrap();
    // A start of 0 with a duration does nothing on the widget (answer 221).
    let (ended, started) = if limits {
        ((0.001, 9.999), (0.001, 19.999))
    } else {
        ((-20.0, 30.0), (0.0, 0.0))
    };
    let (start, stored, ..) = cooldown_timing(&env, "EndSetCooldown");
    assert_eq!((start, stored), ended);
    let (start, stored, ..) = cooldown_timing(&env, "StartZeroCooldown");
    assert_eq!((start, stored), started);
    env.exec("EndSetCooldown:SetCooldownFromDurationObject(C_DurationUtil.CreateDuration())")
        .unwrap();
    let (start, stored, ..) = cooldown_timing(&env, "EndSetCooldown");
    assert_eq!((start, stored), (0.0, 0.0), "an unset object clears");
}

/// Clean room answer 221: the client cuts the start to whole milliseconds, and 0 is no start.
#[test]
fn a_start_below_one_millisecond_does_nothing() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("CreateFrame('Cooldown', 'EarlyCooldown'):SetCooldown(0.0005, 5)")
        .unwrap();
    let (start, stored, ..) = cooldown_timing(&env, "EarlyCooldown");
    assert_eq!((start, stored), (0.0, 0.0));
    env.exec("EarlyCooldown:SetCooldown(0.001, 5)").unwrap();
    let (start, stored, ..) = cooldown_timing(&env, "EarlyCooldown");
    assert_eq!((start, stored), (0.001, 5.0));
}

/// Clean room answer 350, part 3. INFERRED on Era, Anniversary and Wrath.
#[test]
fn a_bad_cooldown_number_has_the_text_of_its_argument() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local cd = CreateFrame("Cooldown", nil, UIParent)
        local function fails(text, call)
            local ok, message = pcall(call)
            assert(not ok and message:sub(-#text) == text, message)
        end
        local usage = "Usage: self:SetCooldown(start, duration [, modRate]))"
        for _, value in ipairs({ {}, "abc", true, 0/0, math.huge }) do
            fails("bad argument #1 to 'SetCooldown' (" .. usage, function() cd:SetCooldown(value, 1) end)
            fails("bad argument #3 to 'SetCooldown' (" .. usage, function() cd.SetCooldown(cd, 1, value) end)
        end
        fails("bad argument #2 to 'SetCooldown' (" .. usage, function() cd:SetCooldown(1) end)
        local float = "outside of expected range -3.402823e+38 to 3.402823e+38 - "
        fails("bad argument #3 to 'SetCooldown' (" .. float .. usage, function() cd:SetCooldown(1, 1, {}) end)
        fails("bad argument #3 to 'SetCooldown' (must be a finite number - " .. usage,
            function() cd:SetCooldown(1, 1, 0/0) end)
        local unix = "Usage: self:SetCooldownUNIX(start, duration [, modRate]))"
        local uint32 = "outside of expected range 0 to 4294967295 - "
        for _, value in ipairs({ {}, "abc", 0/0, -1, 4294967296 }) do
            fails("bad argument #1 to 'SetCooldownUNIX' (" .. uint32 .. unix,
                function() cd:SetCooldownUNIX(value, 1) end)
        end
        fails("bad argument #2 to 'SetCooldownUNIX' (" .. unix, function() cd:SetCooldownUNIX(1) end)
        "#,
    )
    .unwrap();
}

#[test]
fn a_cooldown_keeps_the_low_32_bits_of_its_milliseconds() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local cd = CreateFrame("Cooldown", nil, UIParent)
        cd:SetCooldown("12.5", 4304960)
        local start, duration = cd:GetCooldownTimes()
        assert(start == 12500 and duration == 9992704, duration)
        "#,
    )
    .unwrap();
}
