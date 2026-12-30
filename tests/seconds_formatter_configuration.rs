use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
#[test]
fn seconds_formatter_whitespace_modes_preserve_numeric_configuration() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local modes = Enum.SecondsFormatterIntervalWhitespace
        assert(modes.Preserve == 0 and modes.Strip == 1 and modes.StripIgnoreLocale == 2)
        local metadata = EnumMeta.SecondsFormatterIntervalWhitespace
        assert(metadata.MinValue == 0 and metadata.MaxValue == 2 and metadata.NumValues == 3)
        local first = C_StringUtil.CreateSecondsFormatter()
        local second = C_StringUtil.CreateSecondsFormatter()
        for _, mode in ipairs({modes.Strip, modes.Preserve, modes.StripIgnoreLocale}) do
            assert(select('#', first:SetStripIntervalWhitespace(mode)) == 0)
            assert(first:GetStripIntervalWhitespace() == mode)
            assert(select('#', first:GetStripIntervalWhitespace()) == 1)
        end
        assert(second:GetStripIntervalWhitespace() == modes.Preserve)
        for _, invalid in ipairs({false, true, '1', -1, 3, 0.5, math.huge}) do
            assert(not pcall(first.SetStripIntervalWhitespace, first, invalid))
            assert(first:GetStripIntervalWhitespace() == modes.StripIgnoreLocale)
        end
        assert(not pcall(first.SetStripIntervalWhitespace, first, nil))
        assert(first:GetStripIntervalWhitespace() == modes.StripIgnoreLocale)
        collectgarbage('collect')
        assert(first:GetStripIntervalWhitespace() == modes.StripIgnoreLocale)
        assert(second:GetStripIntervalWhitespace() == modes.Preserve)
        "#,
    )
    .unwrap();
}

#[cfg(not(any(feature = "retail-12-1-0", feature = "client-wowforever")))]
#[test]
fn seconds_formatter_of_the_older_clients_has_no_get_rounding() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        &r#"
        local formatter = C_StringUtil.CreateSecondsFormatter()
        assert((Enum.SecondsFormatterIntervalWhitespace ~= nil) == HAS_WHITESPACE)
        assert((formatter.SetStripIntervalWhitespace ~= nil) == HAS_WHITESPACE)
        assert(formatter.GetRounding == nil)
        assert(formatter:Format(90) == EXPECTED_FORMAT)
        "#
        .replace("HAS_WHITESPACE", &cfg!(classic_client_api).to_string())
        .replace(
            "EXPECTED_FORMAT",
            if cfg!(feature = "native-duration-formatting") {
                "'1 minute'"
            } else {
                "'90'"
            },
        ),
    )
    .unwrap();
}

#[test]
fn seconds_formatter_evaluation_uses_current_configuration() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        &r#"
        local first = C_StringUtil.CreateSecondsFormatter()
        local second = C_StringUtil.CreateSecondsFormatter()
        local interval = Enum.SecondsFormatterInterval
        assert(interval.Seconds == 0 and interval.Minutes == 1)
        assert(interval.Hours == 2 and interval.Days == 3)
        for _, seconds in ipairs({-1, 0, 0.25, 59.999, 60, 3600, 86400}) do
            assert(first:CanApproximate(seconds) == false)
            assert(first:EvaluateMinInterval(seconds) == interval.Seconds)
            assert(first:EvaluateMaxInterval(seconds) == interval.Days)
            assert(first:EvaluateDesiredUnitCount(seconds) == 1)
        end
        first:SetApproximationSeconds(2.5)
        for _, case in ipairs({{-1, false}, {0, false}, {0.25, true},
                               {2.499, true}, {2.5, false}, {2.501, false}}) do
            assert(first:CanApproximate(case[1]) == case[2])
        end
        first:SetMinInterval(interval.Minutes)
        first:SetMaxInterval(interval.Hours)
        first:SetDesiredUnitCount(2)
        first:SetMillisecondsThreshold(0.5)
        for _, seconds in ipairs({0, 0.25, 60, 86400}) do
            assert(first:EvaluateMinInterval(seconds) == interval.Minutes)
            assert(first:EvaluateMaxInterval(seconds) == interval.Hours)
            assert(first:EvaluateDesiredUnitCount(seconds) == 2)
            assert(second:EvaluateMinInterval(seconds) == interval.Seconds)
            assert(second:EvaluateMaxInterval(seconds) == interval.Days)
            assert(second:EvaluateDesiredUnitCount(seconds) == 1)
        end
        first:SetApproximationSeconds(0)
        assert(not first:CanApproximate(0.1))
        first:SetApproximationSeconds(-1)
        assert(not first:CanApproximate(0.1))
        first:SetDesiredUnitCount(3)
        assert(first:EvaluateDesiredUnitCount(0.25) == 3)
        for _, method in ipairs({first.CanApproximate, first.EvaluateMinInterval,
                                  first.EvaluateMaxInterval, first.EvaluateDesiredUnitCount}) do
            assert(select('#', method(first, 0.25)) == 1)
        end
        assert(first:Format(2.5) == EXPECTED_FORMAT)
        "#
        .replace(
            "EXPECTED_FORMAT",
            if cfg!(feature = "native-duration-formatting") {
                "'0 minutes'"
            } else {
                "'2.5'"
            },
        ),
    )
    .unwrap();
}

#[test]
fn seconds_formatter_evaluation_resolves_live_curve_methods_without_fallback() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local formatter = C_StringUtil.CreateSecondsFormatter()
        local other = C_StringUtil.CreateSecondsFormatter()
        local interval = Enum.SecondsFormatterInterval
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(0, interval.Seconds)
        curve:AddPoint(60, interval.Minutes)
        formatter:SetMaxInterval(interval.Days)
        formatter:SetMaxIntervalCurve(curve)
        assert(formatter:EvaluateMaxInterval(0) == interval.Seconds)
        assert(formatter:EvaluateMaxInterval(60) == interval.Minutes)
        assert(formatter:EvaluateMaxInterval(120) == interval.Minutes)
        assert(other:EvaluateMaxInterval(0) == interval.Days)
        -- Fractional curve results cannot silently become the static maximum.
        local ok, err = pcall(formatter.EvaluateMaxInterval, formatter, 30)
        assert(not ok and tostring(err):find('interval', 1, true))
        curve:ClearPoints()
        curve:AddPoint(0, interval.Hours)
        collectgarbage('collect')
        assert(formatter:EvaluateMaxInterval(0.25) == interval.Hours)
        formatter:SetMaxInterval(interval.Minutes)
        assert(formatter:EvaluateMaxInterval(0.25) == interval.Minutes)
        formatter:SetMaxIntervalCurve(curve)
        assert(formatter:EvaluateMaxInterval(0.25) == interval.Hours)
        local observed
        local proxy = setmetatable({}, {__index = {
            Evaluate = function(self, seconds) observed = seconds; return interval.Seconds end,
        }})
        formatter:SetMaxIntervalCurve(proxy)
        assert(formatter:EvaluateMaxInterval(12.5) == interval.Seconds and observed == 12.5)
        for _, invalid in ipairs({false, {}, {Evaluate = false},
                {Evaluate = function() return nil end},
                {Evaluate = function() return 4 end},
                {Evaluate = function() return 0/0 end}}) do
            formatter:SetMaxIntervalCurve(invalid)
            assert(not pcall(formatter.EvaluateMaxInterval, formatter, 12.5))
        end
        formatter:SetMaxIntervalCurve({Evaluate = function() error('curve failure marker') end})
        ok, err = pcall(formatter.EvaluateMaxInterval, formatter, 12.5)
        assert(not ok and tostring(err):find('curve failure marker', 1, true))
        formatter:SetMaxIntervalCurve(nil)
        assert(formatter:EvaluateMaxInterval(12.5) == interval.Minutes)
        "#,
    )
    .unwrap();
}

#[test]
fn seconds_formatter_getters_report_static_or_curve_configuration_and_reset() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local f = C_StringUtil.CreateSecondsFormatter()
        local other = C_StringUtil.CreateSecondsFormatter()
        local interval = Enum.SecondsFormatterInterval
        local function assert_defaults(formatter)
            assert(formatter:GetDefaultAbbreviation() == nil)
            assert(formatter:CanRoundUpLastUnit() == true)
            assert(formatter:CanRoundUpIntervals() == true)
            assert(formatter:GetConvertToLower() == false)
            assert(formatter:GetMinInterval() == interval.Seconds)
            assert(formatter:GetMaxInterval() == interval.Days)
            assert(formatter:GetDesiredUnitCount() == 1)
            assert(formatter:GetMinIntervalCurve() == nil)
            assert(formatter:GetMaxIntervalCurve() == nil)
            assert(formatter:GetDesiredUnitCountCurve() == nil)
            assert(formatter:GetApproximationSeconds() == 0)
        end
        assert_defaults(f)

        local minCurve = C_CurveUtil.CreateCurve()
        minCurve:AddPoint(0, interval.Seconds)
        minCurve:AddPoint(7200, interval.Hours)
        f:SetMinIntervalCurve(minCurve)
        assert(f:GetMinInterval() == nil and f:GetMinIntervalCurve() == minCurve)
        assert(f:EvaluateMinInterval(0) == interval.Seconds)
        assert(f:EvaluateMinInterval(7200) == interval.Hours)

        local countCurve = C_CurveUtil.CreateCurve()
        countCurve:AddPoint(0, 1)
        countCurve:AddPoint(3600, 3)
        f:SetDesiredUnitCountCurve(countCurve)
        assert(f:GetDesiredUnitCount() == nil and f:GetDesiredUnitCountCurve() == countCurve)
        assert(f:EvaluateDesiredUnitCount(0) == 1 and f:EvaluateDesiredUnitCount(3600) == 3)

        local maxCurve = C_CurveUtil.CreateCurve()
        maxCurve:AddPoint(0, interval.Hours)
        f:SetMaxIntervalCurve(maxCurve)
        assert(f:GetMaxInterval() == nil and f:GetMaxIntervalCurve() == maxCurve)

        f:SetMinInterval(interval.Minutes)
        f:SetDesiredUnitCount(2)
        assert(f:GetMinIntervalCurve() == nil and f:GetMinInterval() == interval.Minutes)
        assert(f:GetDesiredUnitCountCurve() == nil and f:GetDesiredUnitCount() == 2)
        assert(f:EvaluateMinInterval(7200) == interval.Minutes)

        f:SetDefaultAbbreviation(2)
        f:SetCanRoundUpLastUnit(false)
        f:SetCanRoundUpIntervals(false)
        f:SetConvertToLower(true)
        f:SetApproximationSeconds(3)
        assert(f:GetDefaultAbbreviation() == 2 and f:CanRoundUpLastUnit() == false)
        assert(f:CanRoundUpIntervals() == false and f:GetConvertToLower() == true)
        for _, invalid in ipairs({1, 'true', nil}) do
            assert(not pcall(f.SetConvertToLower, f, invalid))
            assert(not pcall(f.SetCanRoundUpIntervals, f, invalid))
        end
        assert(f:CanRoundUpIntervals() == false and f:GetConvertToLower() == true)
        assert_defaults(other)

        assert(select('#', f:Reset()) == 0)
        assert_defaults(f)
        assert(f:EvaluateMinInterval(7200) == interval.Seconds)
        assert(not pcall(f.Reset, {}))
        "#,
    )
    .unwrap();
}

#[test]
fn seconds_formatter_evaluation_rejects_invalid_inputs_without_mutation() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local formatter = C_StringUtil.CreateSecondsFormatter()
        formatter:SetApproximationSeconds(5)
        formatter:SetMinInterval(1)
        formatter:SetMaxInterval(2)
        formatter:SetDesiredUnitCount(2)
        for _, method in ipairs({formatter.CanApproximate, formatter.EvaluateMinInterval,
                                  formatter.EvaluateMaxInterval, formatter.EvaluateDesiredUnitCount}) do
            for _, invalid in ipairs({false, {}, '1', math.huge, -math.huge, 0/0}) do
                assert(not pcall(method, formatter, invalid))
            end
            assert(not pcall(method, formatter))
            assert(not pcall(method, {}, 1))
        end
        assert(formatter:GetApproximationSeconds() == 5)
        assert(formatter:EvaluateMinInterval(1) == 1)
        assert(formatter:EvaluateMaxInterval(1) == 2)
        assert(formatter:EvaluateDesiredUnitCount(1) == 2)
        for _, value in ipairs({-1, 0.5, 4, false, '1'}) do
            formatter:SetMinInterval(value)
            assert(not pcall(formatter.EvaluateMinInterval, formatter, 1))
            formatter:SetMaxInterval(value)
            assert(not pcall(formatter.EvaluateMaxInterval, formatter, 1))
        end
        for _, count in ipairs({0, -1, 1.5, false, '2', math.huge}) do
            formatter:SetDesiredUnitCount(count)
            assert(not pcall(formatter.EvaluateDesiredUnitCount, formatter, 1))
        end
        formatter:SetMinInterval(0)
        formatter:SetMaxInterval(3)
        formatter:SetDesiredUnitCount(1)
        assert(formatter:EvaluateMinInterval(1) == 0)
        assert(formatter:EvaluateMaxInterval(1) == 3)
        assert(formatter:EvaluateDesiredUnitCount(1) == 1)
        "#,
    )
    .unwrap();
}

#[test]
fn seconds_formatter_configuration_is_independent_and_has_exact_arity() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local first = C_StringUtil.CreateSecondsFormatter()
        local second = C_StringUtil.CreateSecondsFormatter()
        assert(first ~= second)
        for _, formatter in ipairs({first, second}) do
            assert(formatter:GetApproximationSeconds() == 0)
            assert(formatter:GetMillisecondsThreshold() == 0)
            assert(select('#', formatter:GetApproximationSeconds()) == 1)
            assert(select('#', formatter:GetMillisecondsThreshold()) == 1)
        end
        for _, value in ipairs({2.75, 0, -1.5, 42.125}) do
            assert(select('#', first:SetApproximationSeconds(value)) == 0)
            assert(first:GetApproximationSeconds() == value)
            assert(first:GetMillisecondsThreshold() == 0)
            assert(second:GetApproximationSeconds() == 0)
            assert(select('#', second:SetMillisecondsThreshold(value)) == 0)
            assert(second:GetMillisecondsThreshold() == value)
            assert(second:GetApproximationSeconds() == 0)
        end
        first:SetMillisecondsThreshold(-0.25)
        second:SetApproximationSeconds(9.5)
        assert(first:GetApproximationSeconds() == 42.125)
        assert(first:GetMillisecondsThreshold() == -0.25)
        assert(second:GetApproximationSeconds() == 9.5)
        assert(second:GetMillisecondsThreshold() == 42.125)
        "#,
    )
    .unwrap();
}

#[test]
fn seconds_formatter_configuration_rejects_invalid_values_atomically() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local formatter = C_StringUtil.CreateSecondsFormatter()
        formatter:SetApproximationSeconds(12.5)
        formatter:SetMillisecondsThreshold(-3.25)
        local setters = {formatter.SetApproximationSeconds, formatter.SetMillisecondsThreshold}
        for _, setter in ipairs(setters) do
            for _, invalid in ipairs({false, {}, "3", math.huge, -math.huge, 0/0}) do
                local ok, err = pcall(setter, formatter, invalid)
                assert(not ok and tostring(err):find("finite number", 1, true))
                assert(formatter:GetApproximationSeconds() == 12.5)
                assert(formatter:GetMillisecondsThreshold() == -3.25)
            end
            assert(not pcall(setter, formatter))
            assert(not pcall(setter, formatter, nil))
            assert(formatter:GetApproximationSeconds() == 12.5)
            assert(formatter:GetMillisecondsThreshold() == -3.25)
        end
        "#,
    )
    .unwrap();
}

const RETAINED_SECONDS_FORMATTER_SETUP: &str = r#"
        RetainedSecondsFormatter = C_StringUtil.CreateSecondsFormatter()
        RetainedSecondsFormatter:SetApproximationSeconds(0.125)
        RetainedSecondsFormatter:SetMillisecondsThreshold(-8.5)
"#;

const RETAINED_SECONDS_FORMATTER_ASSERTIONS: &str = r#"
        local formatter = RetainedSecondsFormatter
        assert(formatter:GetApproximationSeconds() == 0.125)
        assert(formatter:GetMillisecondsThreshold() == -8.5)
        local curve = C_CurveUtil.CreateCurve()
        curve:AddPoint(0, 10)
        formatter:SetDefaultAbbreviation(2)
        formatter:SetRounding(1)
        formatter:SetCanRoundUpLastUnit(true)
        formatter:SetMinInterval(3)
        formatter:SetMaxInterval(4)
        formatter:SetMaxIntervalCurve(curve)
        formatter:SetDesiredUnitCount(2)
        assert(formatter.defaultAbbreviation == nil and formatter.rounding == nil)
        formatter.defaultAbbreviation = 0
        formatter.rounding = 0
        ROUNDING_GETTER
        assert(formatter.defaultAbbreviation == 0 and formatter.rounding == 0)
        assert(formatter.canRoundUpLastUnit == true)
        assert(formatter.minInterval == 3 and formatter.maxInterval == 4)
        assert(formatter.maxIntervalCurve == curve and formatter.desiredUnitCount == 2)
        FORMAT_ASSERTION
        assert(formatter:GetApproximationSeconds() == 0.125)
        assert(formatter:GetMillisecondsThreshold() == -8.5)
        assert(C_StringUtil.CreateSecondsFormatter():GetApproximationSeconds() == 0)
"#;

const LOWERCASE_CONFIGURATION_ASSERTIONS: &str = r#"
        local formatter = C_StringUtil.CreateSecondsFormatter()
        assert(formatter.defaultAbbreviation == nil and formatter.rounding == nil)
        formatter:SetDefaultAbbreviation(2)
        formatter:SetRounding(1)
        ROUNDING_GETTER
        local formatted = formatter:Format(90)
        formatter.defaultAbbreviation = 0
        formatter.rounding = 0
        assert(formatter.defaultAbbreviation == 0 and formatter.rounding == 0)
        ROUNDING_GETTER
        assert(formatter:Format(90) == formatted)
        local other = C_StringUtil.CreateSecondsFormatter()
        assert(other.defaultAbbreviation == nil and other.rounding == nil)
        other.defaultAbbreviation = 7
        assert(other.defaultAbbreviation == 7 and formatter.defaultAbbreviation == 0)
        assert(not pcall(function() formatter.GetDefaultAbbreviation = function() return 0 end end))
        assert(formatter:GetDefaultAbbreviation() == 2)
"#;

fn rounding_getter_assertion() -> &'static str {
    if cfg!(any(
        feature = "retail-12-1-0",
        feature = "client-wowforever"
    )) {
        "assert(type(formatter.GetRounding) == 'function' and formatter:GetDefaultAbbreviation() == 2 and formatter:GetRounding() == 1)"
    } else {
        "assert(formatter.GetRounding == nil and formatter:GetDefaultAbbreviation() == 2)"
    }
}

fn retained_seconds_formatter_script() -> String {
    let format_assertion = if cfg!(feature = "native-duration-formatting") {
        "assert(not pcall(formatter.Format, formatter, 2.5)) -- Invalid max interval remains stored."
    } else {
        "assert(formatter:Format(2.5) == '2.5')"
    };
    RETAINED_SECONDS_FORMATTER_ASSERTIONS
        .replace("ROUNDING_GETTER", rounding_getter_assertion())
        .replace("FORMAT_ASSERTION", format_assertion)
}

#[test]
fn seconds_formatter_configuration_survives_gc_and_preserves_existing_methods() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(RETAINED_SECONDS_FORMATTER_SETUP).unwrap();
    env.exec("collectgarbage('collect'); collectgarbage('collect')")
        .unwrap();
    env.exec(&retained_seconds_formatter_script()).unwrap();
}

#[test]
fn lowercase_abbreviation_and_rounding_fields_stay_per_instance_only() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        &LOWERCASE_CONFIGURATION_ASSERTIONS.replace("ROUNDING_GETTER", rounding_getter_assertion()),
    )
    .expect("lowercase abbreviation and rounding fields are ordinary independent fields");
}
