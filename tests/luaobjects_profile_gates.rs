use wow_ui_sim::lua_api::WowLuaEnv;

const HISTORICAL_RETAIL_12_0_0_CHECK: &str = r#"
        assert(C_StringUtil.CreateAbbreviatedNumberFormatter == nil)
        assert(C_StringUtil.CreateNumericRuleFormatter == nil)
        assert(Enum.NumericRuleFormatRounding == nil)
        local duration = C_DurationUtil.CreateDuration()
        assert(duration.FormatTotalDuration == nil)
        assert(duration.FormatElapsedDuration == nil)
        assert(duration.FormatRemainingDuration == nil)
        local prediction = CreateUnitHealPredictionCalculator()
        assert(type(prediction) == 'userdata' and type(prediction.Reset) == 'function')
        assert(prediction.GetMissingHealthPercent == nil)
        assert(prediction.GetCurrentHealthPercent == nil)
        assert(prediction.GetTotalIncomingHeals == nil)
"#;

const CURRENT_FORMATTERS_AND_PREDICTION_CHECK: &str = r#"
        local abbreviated = C_StringUtil.CreateAbbreviatedNumberFormatter()
        local numeric = C_StringUtil.CreateNumericRuleFormatter()
        numeric:SetBreakpoints({ { threshold = 0, format = '%.0f ticks' } })
        assert(abbreviated:FormatNumber(1234) == '1.2k')
        assert(abbreviated:FormatNumber(2500) == '2.5k')
        local duration = C_DurationUtil.CreateDuration()
        duration:SetTimeFromStart(0, 12)
        assert(duration:FormatTotalDuration(numeric) == '12 ticks')
        duration:SetTimeFromStart(0, 19)
        assert(duration:FormatTotalDuration(numeric) == '19 ticks')
        assert(duration:FormatTotalDuration(abbreviated) == '19')
        duration:SetTimeFromStart(0, 2500)
        assert(duration:FormatTotalDuration(abbreviated) == '2.5k')
        local prediction = CreateUnitHealPredictionCalculator()
        prediction:SetPredictedValues({ health = 25, healthMax = 100 })
        assert(prediction:GetMissingHealth() == 75)
        assert(prediction:GetCurrentHealthPercent() == 0.25)
        assert(prediction:GetMissingHealthPercent() == 0.75)
"#;

#[cfg(all(
    feature = "profile-retail",
    feature = "retail-12-0-0",
    not(feature = "retail-12-0-5"),
    not(feature = "client-wowforever"),
    not(feature = "client-retail"),
    not(feature = "client-ptr"),
    not(feature = "client-wrath"),
    not(feature = "client-mists"),
    not(feature = "client-era"),
    not(feature = "client-anniversary")
))]
#[test]
fn historical_retail_1200_omits_later_formatter_duration_and_heal_surfaces() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(HISTORICAL_RETAIL_12_0_0_CHECK)
        .expect("historical Retail 12.0.0 keeps base formatter and heal surfaces");
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
#[test]
fn current_profiles_publish_formatter_duration_and_heal_surfaces() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(CURRENT_FORMATTERS_AND_PREDICTION_CHECK)
        .expect("current Retail/PTR/Forever publish the 12.0.5 and 12.0.1 surfaces");
}
