//! The event of a pointer that leaves the last unit frame, per client profile
//! (`docs/specs/mouseover-unit.md`).

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn leaving_the_last_unit_sends_the_event_of_the_client() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        -- Without the vendor UI: a stand-in for SecureButton_GetModifiedUnit.
        function SecureButton_GetModifiedUnit(frame) return frame:GetAttribute('unit') end
        local frame = CreateFrame('Frame', 'MouseoverLeaveProbe', UIParent)
        frame:SetSize(10, 10)
        frame:SetPoint('CENTER')
        frame:SetAttribute('unit', 'player')
        A_Admin.SetFrameProtected('MouseoverLeaveProbe', true)
        events = {}
        local watcher = CreateFrame('Frame')
        watcher:RegisterEvent('UPDATE_MOUSEOVER_UNIT')
        pcall(watcher.RegisterEvent, watcher, 'WORLD_CURSOR_TOOLTIP_UPDATE')
        watcher:SetScript('OnEvent', function(_, event)
            table.insert(events, event .. ' ' .. tostring(UnitExists('mouseover')))
        end)
        A_Admin.SetMouseOverFrame(frame)
        A_Admin.SetMouseOverFrame(nil)
    "#,
    )
    .expect("enter and leave a unit frame");

    let leave = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => {
            "WORLD_CURSOR_TOOLTIP_UPDATE"
        }
        _ => "UPDATE_MOUSEOVER_UNIT",
    };
    let events: String = env.eval("return table.concat(events, ',')").unwrap();
    assert_eq!(events, format!("UPDATE_MOUSEOVER_UNIT true,{leave} false"));
}
