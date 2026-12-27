//! The end of a tick sends the text events of edit boxes, also when a script started the tick.

use wow_ui_sim::lua_api::WowLuaEnv;

/// Wrath sends them at the start of the next tick.
#[test]
#[cfg(not(feature = "client-wrath"))]
fn a_tick_inside_a_script_sends_the_text_change_before_it_returns() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        A_Admin.SetManualClock(0)
        local box = CreateFrame("EditBox", nil, UIParent)
        box:SetSize(100, 20)
        box:SetPoint("CENTER")
        local sent
        box:SetScript("OnTextChanged", function(self) sent = self:GetText() end)
        box:SetScript("OnUpdate", function(self) self:SetText("from the tick") end)
        A_Admin.AdvanceTime(0.1)
        assert(sent == "from the tick", tostring(sent))
        "#,
    )
    .unwrap();
}
