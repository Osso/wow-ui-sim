//! A frame that becomes hidden leaves the pointer focus with `OnLeave(false)` before its
//! `OnHide` (`docs/specs/mouseover-unit.md`). No GUI: no hit test follows.

use wow_ui_sim::lua_api::WowLuaEnv;

const SETUP: &str = r#"
function SecureButton_GetModifiedUnit(frame) return frame:GetAttribute('unit') end
log = {}
local function note(what, frame)
    local unit = UnitExists('mouseover') and 'unit' or 'none'
    table.insert(log, what .. ' ' .. frame:GetName() .. ' ' .. unit)
end
local function watch(frame)
    frame:SetSize(10, 10)
    frame:SetPoint('CENTER')
    frame:SetScript('OnLeave', function(self, motion) note('leave ' .. tostring(motion), self) end)
    frame:SetScript('OnHide', function(self) note('hide', self) end)
    return frame
end
Parent = watch(CreateFrame('Frame', 'FocusParent', UIParent))
Child = watch(CreateFrame('Button', 'FocusChild', Parent))
Child:SetAttribute('unit', 'player')
A_Admin.SetFrameProtected('FocusChild', true)
A_Admin.SetMouseOverFrame(Child)
"#;

fn environment() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(SETUP).expect("hovered child");
    env
}

fn log_after(env: &WowLuaEnv, script: &str) -> String {
    env.exec(script).expect(script);
    env.eval("return table.concat(log, ',')").unwrap()
}

#[test]
fn hiding_the_focused_frame_sends_on_leave_before_on_hide() {
    let env = environment();
    let log = log_after(&env, "Child:Hide()");

    assert_eq!(log, "leave false FocusChild unit,hide FocusChild unit");
    env.exec("assert(#GetMouseFoci() == 0 and not Child:IsMouseMotionFocus())")
        .expect("the frame left the focus list");
    env.fire_on_update(0.02).expect("tick");
    env.exec("assert(not UnitExists('mouseover') and #GetMouseFoci() == 0)")
        .expect("no hit test follows");
}

#[test]
fn hiding_the_parent_sends_on_leave_before_both_on_hide() {
    let env = environment();
    let log = log_after(&env, "Parent:SetShown(false)");

    assert_eq!(
        log,
        "leave false FocusChild unit,hide FocusChild unit,hide FocusParent unit"
    );
}

#[test]
fn a_new_hidden_parent_sends_on_leave_before_on_hide() {
    let env = environment();
    let log = log_after(
        &env,
        "local hidden = CreateFrame('Frame'); hidden:Hide(); Child:SetParent(hidden)",
    );

    assert_eq!(log, "leave false FocusChild unit,hide FocusChild unit");
}

#[test]
fn a_disabled_frame_leaves_the_focus_without_on_leave() {
    let env = environment();
    let log = log_after(&env, "Child:Disable(); Child:Hide()");

    assert_eq!(log, "hide FocusChild unit");
    env.exec("assert(#GetMouseFoci() == 0)")
        .expect("the frame left the focus list");
}

#[test]
fn hiding_another_frame_keeps_the_focus() {
    let env = environment();
    let log = log_after(&env, "CreateFrame('Frame'):Hide()");

    assert_eq!(log, "");
    env.exec("assert(GetMouseFoci()[1] == Child)")
        .expect("focus kept");
}
