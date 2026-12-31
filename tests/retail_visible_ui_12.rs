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
fn lfg_listing_editor_opens_two_categories(env: &WowLuaEnv) {
    use wow_ui_sim::lua_api::state::OwnedKeystone;
    crate::common::example_activities::name_example_activities(env);
    let raid = crate::common::example_activities::example_activity(env, "raid");
    let state = env.state();
    let mut sim = state.borrow_mut();
    sim.lfg_activities.iter_mut().find(|row| row.activity_id == raid).unwrap().is_current_area = true;
    // Ruby Life Pools.
    sim.mythic_plus.owned_keystone = Some(OwnedKeystone { level: 7, challenge_map_id: 399 });
    drop(sim);
    route(env, LFG_LISTING_EDITOR_OPENS_TWO_CATEGORIES);
}
}
const LFG_LISTING_EDITOR_OPENS_TWO_CATEGORIES: &str = r#"
    PVEFrame_ShowFrame('GroupFinderFrame','LFGListPVEStub')
    local s,e = LFGListFrame.CategorySelection,LFGListFrame.EntryCreation
    for _, category in ipairs({2,3}) do
        LFGListFrame_SetActivePanel(LFGListFrame,s)
        for _, button in ipairs(s.CategoryButtons) do
            if button:IsVisible() and button.categoryID==category then button:Click(); break end
        end
        A_Admin.AdvanceTime(.3)
        assert(s.StartGroupButton:IsVisible() and s.StartGroupButton:IsEnabled())
        s.StartGroupButton:Click(); A_Admin.AdvanceTime(.4)
        assert(e:IsVisible() and not s:IsVisible(), 'listing editor did not open')
        assert(e.selectedCategory==category and e.selectedActivity)
        assert(C_LFGList.GetActivityInfoTable(e.selectedActivity).categoryID==category)
        assert(e.Label:GetText()==C_LFGList.GetLfgCategoryInfo(category).name)
        assert(e.selectedActivity==(category==2 and ExampleActivity.dungeon or ExampleActivity.raid))
    end
"#;

prefork_full_ui_case! {
fn upgrade_confirmation_uses_selected_preview(env: &WowLuaEnv) {
    route(env, UPGRADE_CONFIRMATION_USES_SELECTED_PREVIEW);
}
}
const UPGRADE_CONFIRMATION_USES_SELECTED_PREVIEW: &str = r#"
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.ItemUpgrade)
    for _, data in ipairs({{211993,200,4,false},{221125,210,6,true}}) do
        local id,level,increment,bound=unpack(data)
        A_Admin.AddBagItem(0,2,id,1)
        local preview = ([[{"currentItemLevel":%d,"isPvpItemLevel":false,"isBound":%s,"info":{"iconID":135349,"name":"Supplied upgrade item","itemUpgradeable":true,"displayQuality":4,"highWatermarkSlot":0,"currUpgrade":1,"maxUpgrade":2,"minItemLevel":%d,"maxItemLevel":%d,"upgradeCostTypesForSeason":[],"upgradeLevelInfos":[{"upgradeLevel":1,"displayQuality":4,"itemLevelIncrement":0,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]},{"upgradeLevel":2,"displayQuality":4,"itemLevelIncrement":%d,"levelStats":[],"currencyCostsToUpgrade":[],"itemCostsToUpgrade":[]}]}}]]):format(level,tostring(bound),level,level+increment,increment)
        A_Admin.SetItemUpgradePreview(id,preview)
        C_ItemUpgrade.SetItemUpgradeFromLocation(ItemLocation:CreateFromBagAndSlot(0,2))
        A_Admin.AdvanceTime(.4)
        local f=ItemUpgradeFrame
        assert(f:IsVisible() and f.UpgradeButton:IsEnabled())
        f.UpgradeButton:Click(); A_Admin.AdvanceTime(.3)
        local p=assert(StaticPopup_FindVisible('CONFIRM_UPGRADE_ITEM'),'upgrade confirmation absent')
        local link=assert(C_Container.GetContainerItemLink(0,2))
        assert(p:GetButton1():IsEnabled() and p.data.link==link)
        assert(p.data.isItemBound==bound)
        p:GetButton1():Click(); A_Admin.AdvanceTime(2)
        assert(C_ItemUpgrade.GetItemUpgradeCurrentLevel()==level+increment)
        assert(not f.UpgradeButton:IsEnabled())
        C_ItemUpgrade.ClearItemUpgrade()
        A_Admin.AdvanceTime(.5)
    end
"#;

prefork_full_ui_case! {
fn community_create_opens_both_types(env: &WowLuaEnv) {
    route(env, COMMUNITY_CREATE_OPENS_BOTH_TYPES);
}
}
const COMMUNITY_CREATE_OPENS_BOTH_TYPES: &str = r#"
    A_Admin.SetPlayerBattleNetInfo('Uther#1234', 42, nil, nil, nil, nil, nil, true, true)
    assert(BNConnected())
    ToggleGuildFrame(); A_Admin.AdvanceTime(.4)
    local v=EnumerateFrames(); local row
    while v do
        if v:IsVisible() and v:IsObjectType('Button') and v.Name and v.Name.GetText and v.Name:GetText()=='Join or Create Community' then row=v; break end
        v=EnumerateFrames(v)
    end
    assert(row and row:IsEnabled())
    A_Admin.SetClubAvatar(Enum.ClubType.Character, 71, 134400)
    A_Admin.SetClubAvatar(Enum.ClubType.BattleNet, 82, 135349)
    for _, value in ipairs({{'CreateWoWCommunityButton',Enum.ClubType.Character,COMMUNITIES_CREATE_DIALOG_WOW_LABEL,71,134400},{'CreateBattleNetGroupButton',Enum.ClubType.BattleNet,COMMUNITIES_CREATE_DIALOG_BATTLE_NET_LABEL,82,135349}}) do
        row:Click(); A_Admin.AdvanceTime(.4)
        local b=CommunitiesAddDialog[value[1]]
        assert(b:IsVisible() and b:IsEnabled()); b:GetScript('OnClick')(b, 'LeftButton', false); A_Admin.AdvanceTime(.3)
        local f=CommunitiesCreateDialog
        assert(f:IsVisible() and not CommunitiesAddDialog:IsVisible(), 'creation form did not open')
        assert(f:GetClubType()==value[2] and f.DialogLabel:GetText()==value[3])
        assert(f:GetAvatarId()==value[4] and f.IconPreview:GetTexture()==value[5])
        f:SetAttribute('setshown',false); A_Admin.AdvanceTime(.2)
    end
"#;

prefork_full_ui_case! {
fn backpack_expand_opens_selected_socket_types(env: &WowLuaEnv) {
    route(env, BACKPACK_EXPAND_OPENS_SELECTED_SOCKET_TYPES);
}
}
const BACKPACK_EXPAND_OPENS_SELECTED_SOCKET_TYPES: &str = r#"
    A_Admin.AddBagItem(0,2,211993,1); A_Admin.AddBagItem(0,3,221125,1)
    A_Admin.SetItemTooltipSocketProjection(0,2,{{socketType='Red'}})
    A_Admin.SetItemTooltipSocketProjection(0,3,{{socketType='Blue'},{socketType='Yellow'}})
    -- Spellfire Belt without supplied rows: the two sockets of its record.
    A_Admin.AddBagItem(0,4,21846,1)
    local expected = {[2]={'Red'}, [3]={'Blue','Yellow'}, [4]={'Prismatic','Prismatic'}}
    OpenBackpack(); A_Admin.AdvanceTime(.3)
    for slot=2,4 do
        local button
        for _,v in ipairs({ContainerFrame1:GetChildren()}) do
            if v:IsVisible() and v.GetBagID and v:GetBagID()==0 and v:GetID()==slot then button=v; break end
        end
        assert(button and button:IsEnabled())
        A_Admin.SetShiftKeyDown(true); assert(IsModifiedClick('EXPANDITEM'))
        button:Click('RightButton'); A_Admin.SetShiftKeyDown(false); A_Admin.AdvanceTime(.4)
        assert(ItemSocketingFrame and ItemSocketingFrame:IsVisible(),'socket panel did not open')
        assert(C_ItemSocketInfo.GetNumSockets()==#expected[slot])
        local shown=0
        for _, socket in ipairs(ItemSocketingFrame.SocketingContainer.SocketFrames) do
            if socket:IsVisible() then shown=shown+1 end
        end
        assert(shown==#expected[slot])
        for index, kind in ipairs(expected[slot]) do
            assert(C_ItemSocketInfo.GetSocketTypes(index)==kind)
        end
        HideUIPanel(ItemSocketingFrame); A_Admin.AdvanceTime(.3)
    end
"#;

prefork_full_ui_case! {
fn original_toy_cooldown_shows_supplied_times(env: &WowLuaEnv) {
    route(env, ORIGINAL_TOY_COOLDOWN_SHOWS_SUPPLIED_TIMES);
}
}
const ORIGINAL_TOY_COOLDOWN_SHOWS_SUPPLIED_TIMES: &str = r#"
    ToggleCollectionsJournal(3); A_Admin.AdvanceTime(.3)
    local b; local v=EnumerateFrames()
    while v do
        if v:IsVisible() and v.itemID==166779 and v:IsObjectType('Button') then b=v; break end
        v=EnumerateFrames(v)
    end
    assert(b and b:IsEnabled() and PlayerHasToy(b.itemID) and C_ToyBox.IsToyUsable(b.itemID))
    assert(not b.cooldown:IsVisible())
    for _, duration in ipairs({31,47}) do
        A_Admin.SetItemCooldown(b.itemID,duration)
        A_Admin.FireEvent('SPELL_UPDATE_COOLDOWN'); A_Admin.AdvanceTime(.3)
        assert(b.cooldown:IsVisible(),'active toy cooldown hidden')
        local start,ms=b.cooldown:GetCooldownTimes()
        assert(start>0 and ms==duration*1000)
        A_Admin.SetItemCooldown(b.itemID,0)
        A_Admin.FireEvent('SPELL_UPDATE_COOLDOWN'); A_Admin.AdvanceTime(.3)
        assert(not b.cooldown:IsVisible())
    end
"#;
