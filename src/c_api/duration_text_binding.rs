pub(crate) use sim_combat::c_api::duration_text_binding::register;
pub(crate) use sim_combat::c_api::duration_text_binding::tick;
#[cfg(test)]
mod tests {
    use crate::lua_api::WowLuaEnv;

    #[test]
    fn duration_binding_availability_preserves_client_versions() {
        let env = WowLuaEnv::new().unwrap();
        let (_interface, binding, modern): (i32, bool, bool) = env
            .eval(
                r#"
                local factory = C_DurationUtil and C_DurationUtil.CreateDurationTextBinding
                local binding = type(factory) == 'function' and factory() or nil
                if binding then
                    local label = CreateFrame('Frame'):CreateFontString()
                    local duration = C_DurationUtil.CreateDuration()
                    duration:SetClock(C_DurationUtil.CreateManualClock(0))
                    duration:SetTimeFromStart(0, 12)
                    binding:SetDuration(duration)
                    binding:SetFontString(label)
                    local formatter = C_StringUtil.CreateSecondsFormatter()
                    formatter:SetDefaultAbbreviation(Enum.SecondsFormatterAbbreviation.OneLetter)
                    formatter:SetStripIntervalWhitespace(Enum.SecondsFormatterIntervalWhitespace.Strip)
                    binding:SetFormatter(formatter)
                    binding:UpdateFontString()
                    assert(label:GetText() == '12s')
                    assert(binding:Copy():GetFontString() == label)
                end
                return select(4, GetBuildInfo()), binding ~= nil,
                    binding ~= nil and type(binding.SetTextColorCurve) == 'function'
                "#,
            )
            .unwrap();
        // The binding factory is a modeled capability, not a function of
        // `GetBuildInfo`: docs/specs/duration-text-binding.md:7 exposes it on
        // Forever and Retail-family 12.0.7+, and keeps color-curve methods to
        // Forever and Retail-family 12.1+.
        let (expect_binding, expect_modern) = match crate::client_profile::ACTIVE {
            crate::client_profile::ClientProfile::WowForever => (true, true),
            crate::client_profile::ClientProfile::Retail
            | crate::client_profile::ClientProfile::Ptr => (
                crate::client_profile::ACTIVE_INTERFACE_VERSION >= 120007,
                crate::client_profile::ACTIVE_INTERFACE_VERSION >= 120100,
            ),
            _ => (false, false),
        };
        assert_eq!(binding, expect_binding);
        assert_eq!(modern, expect_modern);
    }
}
