#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn numeric_rule_formatter_combines_with_duration_formatting() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local formatter = C_StringUtil.CreateNumericRuleFormatter()
        formatter:SetBreakpoints({ { threshold = 0, format = '%.0f ticks' } })
        local duration = C_DurationUtil.CreateDuration()
        duration:SetTimeFromStart(0, 12)
        assert(duration:FormatTotalDuration(formatter) == '12 ticks')
        "#,
    )
    .expect("numeric rule formatter is accepted by duration formatting on this profile");
}
