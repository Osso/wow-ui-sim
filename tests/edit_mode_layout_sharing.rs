#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const MENU_ROW: &str = r#"
    local function menuRow(text)
        local f=EnumerateFrames()
        while f do
            if f:IsVisible() and f:IsObjectType('Button') then
                if f:GetText()==text then return f end
                for _, r in ipairs({f:GetRegions()}) do
                    if r:IsObjectType('FontString') and r:GetText()==text then return f end
                end
            end
            f=EnumerateFrames(f)
        end
        error('missing menu row: '..text)
    end
"#;

#[cfg(feature = "client-wowforever")]
#[path = "common/visible_ui_17.rs"]
mod shared;

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_share_and_import_distinct_layouts() {
    assert_layout_exchange(&shared::startup());
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn edit_mode_share_and_import_distinct_layouts(env: &WowLuaEnv) {
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    assert_layout_exchange(env);
}
}

fn assert_layout_exchange(env: &WowLuaEnv) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(OPEN_EDIT_MODE).unwrap();
    let mut previous = String::new();
    for name in ["Audit Raid Layout", "Audit Dungeon Layout"] {
        env.exec(&format!("local name={name:?}\n{MENU_ROW}\n{EDIT_COPY}"))
            .unwrap();
        let text = env
            .state()
            .borrow()
            .clipboard
            .last_text
            .clone()
            .expect("copy text");
        assert!(!text.is_empty() && text.len() <= 3000 && text != previous);
        env.exec(&format!("local text={text:?}\n{MENU_ROW}\n{EDIT_IMPORT}"))
            .unwrap();
        previous = text;
    }
}
const EDIT_COPY: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_EditMode'))
    local frame,dialog=EditModeManagerFrame,EditModeLayoutDialog
    frame.LayoutDropdown:OpenMenu(); A_Admin.AdvanceTime(.2)
    menuRow(EditModeLayoutManagerUtil.GetNewLayoutText(false)):Click()
    dialog.LayoutNameEditBox:SetText(name); A_Admin.AdvanceTime(.2)
    assert(dialog.AcceptButton:IsEnabled()); dialog.AcceptButton:Click(); A_Admin.AdvanceTime(.3)
    assert(frame:GetActiveLayoutInfo().layoutName==name)
    frame.LayoutDropdown:OpenMenu(); A_Admin.AdvanceTime(.2)
    local share=menuRow(HUD_EDIT_MODE_SHARE_LAYOUT); share:GetScript("OnMouseDown")(share,"LeftButton"); A_Admin.AdvanceTime(.2)
    local copy=menuRow(HUD_EDIT_MODE_COPY_TO_CLIPBOARD)
    assert(copy:IsEnabled()); copy:Click(); A_Admin.AdvanceTime(.2)
"#;
const EDIT_IMPORT: &str = r#"
    local frame,dialog=EditModeManagerFrame,EditModeImportLayoutDialog
    frame.LayoutDropdown:OpenMenu(); A_Admin.AdvanceTime(.2)
    menuRow(HUD_EDIT_MODE_IMPORT_LAYOUT):Click(); A_Admin.AdvanceTime(.2)
    assert(dialog:IsVisible())
    local box=dialog.ImportBox.EditBox
    box:SetText('not a layout'); box:GetScript('OnTextChanged')(box,true)
    assert(dialog:GetLayoutInfo()==nil and not dialog.LayoutNameEditBox:IsEnabled(),'invalid text enabled name')
    box:SetText(text); box:GetScript('OnTextChanged')(box,true)
    local function equal(a,b)
        if type(a)~='table' or type(b)~='table' then return a==b end
        for k,v in pairs(a) do if not equal(v,b[k]) then return false end end
        for k in pairs(b) do if a[k]==nil then return false end end
        return true
    end
    local imported=assert(dialog:GetLayoutInfo(),'no layout returned from paste')
    assert(equal(imported,frame:GetActiveLayoutInfo()),'import failed to restore complete layout')
    assert(dialog.LayoutNameEditBox:IsEnabled())
    dialog.CancelButton:Click(); A_Admin.AdvanceTime(.2)
"#;

#[cfg(feature = "client-wowforever")]
fn exit_action_bar_preview(saved_size: u32, size: u32, save: bool) {
    let env = shared::startup();
    env.exec(&format!(
        "local savedSize, size, save = {saved_size}, {size}, {save}\n{MENU_ROW}\n{OPEN_EDIT_MODE}\n{}",
        include_str!("fixtures/forever_fix_52/edit_exit.lua")
    ))
    .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_discards_smaller_icons_on_exit() {
    exit_action_bar_preview(100, 80, false);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_discards_larger_icons_on_exit() {
    exit_action_bar_preview(110, 120, false);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_save_and_exit_keeps_larger_icons() {
    exit_action_bar_preview(100, 120, true);
}

const OPEN_EDIT_MODE: &str = r#"
ShowUIPanel(EditModeManagerFrame)
A_Admin.AdvanceTime(.2)
assert(EditModeManagerFrame:IsVisible())
"#;
