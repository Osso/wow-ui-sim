//! The events of a changed unit under the pointer, per client profile
//! (`docs/specs/mouseover-unit.md`). Without the vendor UI, a stand-in for
//! `SecureButton_GetModifiedUnit` reads the unit and counts its calls.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const SETUP: &str = r#"
A_Admin.SetPartySize(1)
A_Admin.SetPartyMember(1, 'Thrynn', 1, 20)
calls = 0
function SecureButton_GetModifiedUnit(frame)
    calls = calls + 1
    return override or frame:GetAttribute('unit')
end
events = {}
local function unit()
    if not UnitExists('mouseover') then return 'none' end
    return UnitIsUnit('mouseover', 'player') and 'player' or 'party1'
end
local watcher = CreateFrame('Frame')
watcher:RegisterEvent('UPDATE_MOUSEOVER_UNIT')
pcall(watcher.RegisterEvent, watcher, 'WORLD_CURSOR_TOOLTIP_UPDATE')
watcher:SetScript('OnEvent', function(_, event, ...)
    if event == 'UPDATE_MOUSEOVER_UNIT' then
        table.insert(events, 'update ' .. unit())
    else
        local anchor = ...
        assert(select('#', ...) == 1 and type(anchor) == 'number')
        table.insert(events, 'clear ' .. anchor .. ' ' .. unit())
    end
end)
local function probe(name, x, token)
    local frame = CreateFrame('Frame', name, UIParent)
    frame:SetSize(10, 10)
    frame:SetPoint('CENTER', x, 0)
    frame:SetAttribute('unit', token)
    A_Admin.SetFrameProtected(name, true)
    return frame
end
First = probe('MouseoverFirstProbe', 0, 'player')
Same = probe('MouseoverSameProbe', 20, 'player')
Second = probe('MouseoverSecondProbe', 40, 'party1')
Plain = CreateFrame('Frame', 'MouseoverPlainFocusProbe', UIParent)
Plain:SetSize(10, 10)
Plain:SetPoint('CENTER', 60, 0)
"#;

fn environment() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(SETUP).expect("unit probes");
    env
}

fn events(env: &WowLuaEnv) -> String {
    env.eval("return table.concat(events, ',')").unwrap()
}

fn is_retail_like() -> bool {
    matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    )
}

#[test]
fn a_direct_change_of_the_unit_sends_the_events_of_the_client() {
    let env = environment();
    env.exec(
        r#"
        A_Admin.SetMouseOverFrame(First)
        A_Admin.SetMouseOverFrame(Same) -- the same GUID: no event
        A_Admin.SetMouseOverFrame(Second)
    "#,
    )
    .expect("move over unit frames");

    let change = if is_retail_like() {
        "clear 0 player,update party1"
    } else {
        "update none,update party1"
    };
    assert_eq!(events(&env), format!("update player,{change}"));
}

#[test]
fn leaving_the_last_unit_sends_only_the_first_event() {
    let env = environment();
    env.exec("A_Admin.SetMouseOverFrame(First); A_Admin.SetMouseOverFrame(nil)")
        .expect("enter and leave a unit frame");

    let leave = if is_retail_like() {
        "clear 0 player"
    } else {
        "update none"
    };
    assert_eq!(events(&env), format!("update player,{leave}"));
}

#[test]
fn each_tick_reads_the_unit_once_while_a_protected_frame_is_under_the_pointer() {
    let env = environment();
    env.exec("A_Admin.SetMouseOverFrame(Plain); calls = 0")
        .expect("unprotected focus");
    env.fire_on_update(0.02).expect("tick");
    env.exec("assert(calls == 0, calls); A_Admin.SetMouseOverFrame(First); calls = 0")
        .expect("no call for an unprotected frame");
    env.fire_on_update(0.02).expect("tick");
    env.fire_on_update(0.02).expect("tick");
    // No attribute, visibility, parent or pointer change: the tick still sees the new answer.
    env.exec("assert(calls == 2, calls); override = 'party1'")
        .expect("one call per tick");
    env.fire_on_update(0.02).expect("tick");
    env.exec(
        "assert(UnitIsUnit('mouseover', 'party1')); A_Admin.SetMouseOverFrame(nil); calls = 0",
    )
    .expect("changed answer");
    env.fire_on_update(0.02).expect("tick");
    env.exec("assert(calls == 0, calls)")
        .expect("no call without a focus");

    let (change, leave) = if is_retail_like() {
        ("clear 0 player,update party1", "clear 0 party1")
    } else {
        ("update none,update party1", "update none")
    };
    assert_eq!(events(&env), format!("update player,{change},{leave}"));
}
