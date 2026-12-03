#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn route(env: &WowLuaEnv, source: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec(&format!("{SETUP}\n{source}")).unwrap();
}

const SETUP: &str = r#"
    local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
    if pop then pop:GetButton2():Click() end
    A_Admin.SetManualClock(100)
"#;

prefork_full_ui_case! {
fn backpack_cleanup_compacts_distinct_bag_layouts(env: &WowLuaEnv) {
    route(env, CLEANUP_BAGS);
}
}
const CLEANUP_BAGS: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_UIPanels_Game'))
    for i, fixture in ipairs({{5,9,8}, {6,12,3}}) do
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0,fixture[1],2840,fixture[3])
        A_Admin.AddBagItem(0,fixture[2],1728,1)
        A_Admin.FireEvent('BAG_UPDATE',0)
        A_Admin.FireEvent('BAG_UPDATE_DELAYED')
        if i==1 then OpenBackpack() end
        A_Admin.AdvanceTime(.2)
        assert(BagItemAutoSortButton:IsVisible() and BagItemAutoSortButton:IsEnabled())
        BagItemAutoSortButton:Click()
        A_Admin.AdvanceTime(.5)
        assert(C_Container.GetContainerItemID(0,1)==1728)
        local bars=assert(C_Container.GetContainerItemInfo(0,2))
        assert(bars.itemID==2840 and bars.stackCount==fixture[3])
        assert(C_Container.GetContainerItemID(0,fixture[1])==nil)
        assert(C_Container.GetContainerItemID(0,fixture[2])==nil)
    end
"#;

prefork_full_ui_case! {
fn add_friend_dialog_submits_distinct_outgoing_tags(env: &WowLuaEnv) {
    route(env, ADD_FRIEND);
    let state = env.state();
    let sim = state.borrow();
    assert_eq!(sim.bnet_outgoing_friend_requests, [
        ("AuditFriend#1234".into(), String::new()),
        ("AnotherFriend#5678".into(), String::new()),
    ]);
}
}
const ADD_FRIEND: &str = r#"
    A_Admin.SetPlayerBattleNetInfo('AuditPlayer#1234',42,nil,nil,nil,nil,nil,true,true)
    SetCVar('addFriendInfoShown',1)
    assert(BNFeaturesEnabledAndConnected())
    ToggleFriendsFrame()
    local incoming=BNGetNumFriendInvites()
    local friends=BNGetNumFriends()
    for _, tag in ipairs({'AuditFriend#1234','AnotherFriend#5678'}) do
        FriendsFrameAddFriendButton:Click()
        assert(AddFriendFrame:IsVisible())
        AddFriendNameEditBox:SetText(tag)
        AddFriendNameEditBox:GetScript('OnTextChanged')(AddFriendNameEditBox,true)
        assert(AddFriendEntryFrameAcceptButton:IsVisible() and AddFriendEntryFrameAcceptButton:IsEnabled())
        AddFriendEntryFrameAcceptButton:Click()
        assert(not AddFriendFrame:IsVisible())
        assert(BNGetNumFriendInvites()==incoming and BNGetNumFriends()==friends)
    end
"#;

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

prefork_full_ui_case! {
fn edit_mode_share_and_import_distinct_layouts(env: &WowLuaEnv) {
    route(env, "ShowUIPanel(EditModeManagerFrame); A_Admin.AdvanceTime(.2)");
    let mut previous = String::new();
    for name in ["Audit Raid Layout", "Audit Dungeon Layout"] {
        env.exec(&format!("local name={name:?}\n{MENU_ROW}\n{EDIT_COPY}")).unwrap();
        let text = env.state().borrow().clipboard.last_text.clone().expect("copy text");
        assert!(!text.is_empty() && text.len() <= 3000 && text != previous);
        env.exec(&format!("local text={text:?}\n{MENU_ROW}\n{EDIT_IMPORT}")).unwrap();
        previous = text;
    }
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
    menuRow(HUD_EDIT_MODE_SHARE_LAYOUT):GetElementDescription():ForceOpenSubmenu(); A_Admin.AdvanceTime(.2)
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

prefork_full_ui_case! {
fn who_refresh_and_column_sort_update_original_rows(env: &WowLuaEnv) {
    route(env, WHO_SEARCH);
}
}
const WHO_SEARCH: &str = r#"
    assert(C_AddOns.IsAddOnLoaded('Blizzard_FriendsFrame'))
    ShowWhoPanel(); A_Admin.AdvanceTime(.2)
    local function refresh(query)
        WhoFrameEditBox:SetText(query); WhoFrameEditBox:SetFocus()
        assert(WhoFrameWhoButton:IsVisible() and WhoFrameWhoButton:IsEnabled())
        WhoFrameWhoButton:Click(); A_Admin.AdvanceTime(.3)
        assert(not WhoFrameEditBox:HasFocus())
        return WhoFrame.ScrollBox:GetDataProvider()
    end
    for _, fixture in ipairs({{'n-Alyth','Alyth'},{'z-Duskwood','Brennor'}}) do
        local rows=refresh(fixture[1])
        assert(rows:GetSize()==1 and rows:Find(1).info.fullName==fixture[2])
    end
    local rows=refresh('')
    assert(rows:GetSize()==2)
    for _, expected in ipairs({'Alyth','Brennor'}) do
        assert(WhoFrameColumnHeader1:IsVisible() and WhoFrameColumnHeader1:IsEnabled())
        WhoFrameColumnHeader1:Click(); A_Admin.AdvanceTime(.2)
        rows=WhoFrame.ScrollBox:GetDataProvider()
        assert(rows:GetSize()==2 and rows:Find(1).info.fullName==expected,'column did not refresh row order')
    end
"#;
