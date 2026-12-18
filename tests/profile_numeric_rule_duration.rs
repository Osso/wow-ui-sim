#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn numeric_rule_and_abbreviated_formatters_combine_with_duration_formatting() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local formatter = C_StringUtil.CreateNumericRuleFormatter()
        formatter:SetBreakpoints({ { threshold = 0, format = '%.0f ticks' } })
        local abbreviated = C_StringUtil.CreateAbbreviatedNumberFormatter()
        assert(abbreviated:FormatNumber(1234) == '1.2k')
        assert(abbreviated:FormatNumber(2500) == '2.5k')
        local duration = C_DurationUtil.CreateDuration()
        duration:SetTimeFromStart(0, 12)
        assert(duration:FormatTotalDuration(formatter) == '12 ticks')
        duration:SetTimeFromStart(0, 19)
        assert(duration:FormatTotalDuration(formatter) == '19 ticks')
        duration:SetTimeFromStart(0, 2500)
        assert(duration:FormatTotalDuration(abbreviated) == '2.5k')
        "#,
    )
    .expect(
        "classic profiles accept numeric-rule and abbreviated formatters in duration formatting",
    );
}
