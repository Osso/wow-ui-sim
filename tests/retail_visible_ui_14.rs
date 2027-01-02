#![cfg(feature = "client-retail")]

use wow_ui_sim::lua_api::WowLuaEnv;

/// Picks a loadout in the open talent window; the stock window asks `questions` times.
const PICK_LOADOUT: &str = r#"
    local function pickLoadout(frame, loadout, questions)
        local dropdown, name = frame.LoadSystem:GetDropdown(), C_Traits.GetConfigInfo(loadout).name
        dropdown:OpenMenu(); A_Admin.AdvanceTime(.3)
        local button, row = EnumerateFrames(), nil
        while button do
            if button ~= dropdown and button:IsVisible() and button:IsObjectType('Button') then
                for _, region in ipairs({button:GetRegions()}) do
                    if region:IsObjectType('FontString') and region:GetText() == name then row = button end
                end
            end
            button = EnumerateFrames(button)
        end
        assert(row, 'no row for ' .. name):Click('LeftButton'); A_Admin.AdvanceTime(.3)
        for question = 1, questions do
            local _, popup = StaticPopup_Visible('GENERIC_CONFIRMATION')
            assert(popup, 'no question ' .. question)
            popup:GetButton1():Click(); A_Admin.AdvanceTime(.3)
        end
        assert(not StaticPopup_Visible('GENERIC_CONFIRMATION'), 'more than ' .. questions .. ' questions')
    end
"#;

fn replay(env: &WowLuaEnv, script: &str) {
    env.set_screen_size(1600.0, 1200.0);
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env.exec(script).unwrap();
}

prefork_full_ui_case! {
fn original_open_all_mail_claims_two_letters(env: &WowLuaEnv) {
    replay(env, r#"
        A_Admin.ClearBags(); A_Admin.SetMoney(100000); A_Admin.ClearInbox();
        A_Admin.AddMail('Audit Sender','Audit supplies','Audit body',12345,{{item_id=1728,count=1},{item_id=2840,count=8}},12);
        A_Admin.AddMail('Second Sender','More supplies','Audit body',400,{{item_id=2840,count=3}},12);
        A_Admin.OpenMailbox(); A_Admin.AdvanceTime(.6);
        assert(OpenAllMail:IsVisible() and OpenAllMail:IsEnabled());
        OpenAllMail:Click();
        assert(not OpenAllMail:IsEnabled());
        for i=1,8 do A_Admin.AdvanceTime(1) end;
        assert(GetMoney()==112745 and C_Item.GetItemCount(1728)==1 and C_Item.GetItemCount(2840)==11);
        assert(OpenAllMail:IsEnabled() and OpenAllMail:GetText()==OPEN_ALL_MAIL_BUTTON);
    "#);
}
}

prefork_full_ui_case! {
fn original_bag_shift_left_splits_two_distinct_stacks(env: &WowLuaEnv) {
    replay(env,r#"
        A_Admin.ClearBags(); A_Admin.AddBagItem(0,5,2840,8); A_Admin.AddBagItem(0,6,2840,5);
        OpenBackpack(); A_Admin.AdvanceTime(.6);
        local function bagButton(slot)
            local b=EnumerateFrames();
            while b do
                if b:IsVisible() and b.GetItemLocation and b.GetBagID and b:GetBagID()==0 and b:GetID()==slot then return b end
                b=EnumerateFrames(b);
            end
        end
        for _,v in ipairs({{5,8,7},{6,5,8}}) do
            A_Admin.SetShiftKeyDown(true); assert(bagButton(v[1])):Click('LeftButton'); A_Admin.SetShiftKeyDown(false);
            assert(StackSplitFrame:IsVisible() and StackSplitFrame.maxStack==v[2]);
            StackSplitFrame.RightButton:Click(); StackSplitFrame.RightButton:Click(); StackSplitFrame.OkayButton:Click();
            A_Admin.AdvanceTime(.2); assert(bagButton(v[3])):Click('LeftButton'); A_Admin.AdvanceTime(.3);
            assert(C_Container.GetContainerItemInfo(0,v[1]).stackCount==v[2]-3);
            assert(C_Container.GetContainerItemInfo(0,v[3]).stackCount==3);
        end
    "#);
}
}

prefork_full_ui_case! {
fn original_party_menu_projects_linked_guid(env: &WowLuaEnv) {
    replay(env,r#"
        A_Admin.SetPartySize(2); A_Admin.SetPartyMember(1,'Audit One',2,80); A_Admin.SetPartyMember(2,'Audit Two',8,80);
        A_Admin.SetPartyLeader(0); A_Admin.AdvanceTime(.6);
        A_Admin.SetRAFLinkedGUID(UnitGUID('party1'),true);
        A_Admin.SetPetBattleDuelEligibility(UnitGUID('player'),UnitGUID('party1'),true);
        for _,unit in ipairs({'party1','party2'}) do
            A_Admin.SetPlayerFullControl(unit=='party1');
            UnitPopup_OpenMenu('PARTY',{unit=unit}); A_Admin.AdvanceTime(.3);
            local menu=assert(Menu.GetManager():GetOpenMenu());
            local found, duel, trade=false,false,nil;
            for _,row in ipairs({menu:GetChildren()}) do
                if row:IsVisible() and row.fontString then
                    local text=row.fontString:GetText();
                    if text==RAF_SUMMON then found=true end; if text==PET_BATTLE_PVP_DUEL then duel=true end; if text==TRADE then trade=row end;
                end
            end
            assert(found==(unit=='party1'), 'RAF menu row differs from supplied relationship');
            assert(duel==(unit=='party1'), 'pet duel row differs from supplied eligibility');
            assert(trade and trade:IsEnabled()==(unit=='party1'), 'trade row must reflect player control');
            Menu.GetManager():CloseMenus();
        end
    "#);
}
}

prefork_full_ui_case! {
fn original_self_menu_projects_specialization_for_two_classes(env: &WowLuaEnv) {
    replay(env,r#"
        A_Admin.SetPartySize(2); A_Admin.SetPartyLeader(0);
        for _,cls in ipairs({2,8}) do
            A_Admin.SetPlayerClass(cls); A_Admin.SetGarrisonVisitObservation(cls==2,false); A_Admin.AdvanceTime(.6);
            UnitPopup_OpenMenu('SELF',{fromPlayerFrame=true,ownerFrame=PlayerFrame,unit='player'}); A_Admin.AdvanceTime(.3);
            local menu=assert(Menu.GetManager():GetOpenMenu());
            local found,visit=false,false;
            for _,row in ipairs({menu:GetChildren()}) do
                if row:IsVisible() and row.fontString then
                    local text=row.fontString:GetText(); if text==SELECT_LOOT_SPECIALIZATION then found=true end; if text==GARRISON_VISIT_LEADER then visit=true end;
                end
            end
            assert(found,'missing loot specialization row for class '..cls);
            assert(visit==(cls==2));
            Menu.GetManager():CloseMenus();
        end
    "#);
}
}

prefork_full_ui_case! {
fn original_trade_cancel_unaccepts_two_offers(env: &WowLuaEnv) {
    replay(env,r#"
        A_Admin.ClearBags(); A_Admin.SetTarget('Audit Partner',20,8,false);
        for _,item in ipairs({1728,2840}) do
            A_Admin.RequestTrade('Audit Partner'); assert(StaticPopup_FindVisible('TRADE')):GetButton1():Click();
            A_Admin.AddBagItem(0,5,item,1); C_Container.PickupContainerItem(0,5); TradePlayerItem1ItemButton:Click();
            A_Admin.AdvanceTime(.3); local name=GetTradePlayerItemInfo(1); assert(name);
            TradeFrameTradeButton:Click(); A_Admin.FireEvent('TRADE_ACCEPT_UPDATE',1,0);
            assert(TradeFrame.acceptState==1 and TradeHighlightPlayer:IsVisible());
            TradeFrameCancelButton:Click(); A_Admin.AdvanceTime(.3);
            assert(TradeFrame:IsVisible() and TradeFrame.acceptState==0 and not TradeHighlightPlayer:IsVisible());
            assert(GetTradePlayerItemInfo(1)==name and TradeFrameTradeButton:IsEnabled());
            TradeFrameCancelButton:Click(); A_Admin.FireEvent('TRADE_CLOSED'); A_Admin.AdvanceTime(.3);
        end
    "#);
}
}

prefork_full_ui_case! {
fn original_inspect_preview_uses_two_guid_appearance_lists(env: &WowLuaEnv) {
    replay(env,r#"
        A_Admin.SetPartySize(2); A_Admin.SetPartyMember(1,'Audit One',2,80); A_Admin.SetPartyMember(2,'Audit Two',8,80);
        for i,unit in ipairs({'party1','party2'}) do
            local guid=UnitGUID(unit);
            A_Admin.SetInspectTransmog(guid,{{appearanceID=i*100,secondaryAppearanceID=0,illusionID=0}});
            InspectUnit(unit); A_Admin.FireEvent('INSPECT_READY',guid); A_Admin.AdvanceTime(.3);
            assert(InspectFrame:IsVisible() and InspectFrame.unit==unit);
            assert(InspectPaperDollFrame.ViewButton:IsEnabled()); InspectPaperDollFrame.ViewButton:Click(); A_Admin.AdvanceTime(.3);
            assert(DressUpFrame:IsVisible());
            assert(C_TransmogCollection.GetInspectItemTransmogInfoList()[1].appearanceID==i*100);
            HideUIPanel(DressUpFrame); HideUIPanel(InspectFrame);
        end
    "#);
}
}

prefork_full_ui_case! {
fn class_talents_stay_at_zoom_1(env: &WowLuaEnv) {
    replay(env, r#"
        for _, class in ipairs({2, 4}) do
            A_Admin.SetPlayerClass(class)
            PlayerSpellsUtil.OpenToClassTalentsTab()
            local frame = PlayerSpellsFrame.TalentsFrame
            assert(frame:IsVisible() and frame:GetZoomLevel() == 1, 'class ' .. class)
            for _, delta in ipairs({1, -1, -1}) do
                frame.ButtonsParent:GetScript('OnMouseWheel')(frame.ButtonsParent, delta)
                assert(frame:GetZoomLevel() == 1, 'the wheel changes the zoom of class ' .. class)
            end
        end
    "#);
}
}

/// Open the talents, then define `checkNewSpec`: the window shows the specialization `specID`.
/// At level 70 the hero trees are a locked preview without buttons (`IsDisplayingPreviewSpecs`).
const OPEN_TALENTS: &str = r#"
    PlayerSpellsUtil.OpenToClassTalentsTab()
    local frame = PlayerSpellsFrame.TalentsFrame
    local oldConfig = C_ClassTalents.GetActiveConfigID()
    assert(frame:IsVisible() and frame:GetConfigID() == oldConfig)
    function checkNewSpec(specID)
        A_Admin.AdvanceTime(.3)
        local config = C_ClassTalents.GetActiveConfigID()
        assert(config ~= oldConfig, 'the active config is still ' .. config)
        assert(PlayerUtil.GetCurrentSpecID() == specID and frame:GetSpecID() == specID)
        assert(frame:GetConfigID() == config, frame:GetConfigID() .. ' instead of ' .. config)
        local heroTalents = frame.HeroTalentsContainer
        local isLocked = UnitLevel('player') == 70
        assert(heroTalents.LockedLabel2:IsVisible() == isLocked, 'locked hero talents')
        assert(heroTalents.ExpandedContainer:IsVisible() ~= isLocked, 'open hero talents')
        local newNodes = 0
        for _, nodeID in ipairs(C_Traits.GetTreeNodes(frame:GetTalentTreeID())) do
            local info = C_Traits.GetNodeInfo(config, nodeID)
            local isNew = info.isVisible
            local wasOld = C_Traits.GetNodeInfo(oldConfig, nodeID).isVisible
            if isNew ~= wasOld then
                -- ClassTalentsFrame uses the hero container instead of a button for this type.
                if info.type == Enum.TraitNodeType.SubTreeSelection then
                    local hero = heroTalents.activeSubTreeSelectionNodeInfo
                    assert((hero and hero.ID == nodeID or false) == isNew, 'hero node ' .. nodeID)
                else
                    local button = frame:GetTalentButtonByNodeID(nodeID)
                    local hasButton = isNew and not (isLocked and info.subTreeID)
                    assert((button and button:IsVisible() or false) == hasButton, 'node ' .. nodeID)
                end
                newNodes = newNodes + (isNew and 1 or 0)
            end
        end
        assert(newNodes > 10, newNodes .. ' new nodes')
    end
"#;

prefork_full_ui_case! {
fn an_open_talent_window_follows_a_host_specialization_change(env: &WowLuaEnv) {
    // (class, index of the first specialization, index and ID of the second)
    replay(env, "");
    for level in [70, 80] {
        for (class, from, to, spec) in [(3, 1, 3, 255), (2, 2, 3, 70)] {
            env.exec(&format!(
                "A_Admin.SetPlayerLevel({level}); A_Admin.SetPlayerClass({class}); \
                 A_Admin.SetSpec({from}); {OPEN_TALENTS}"
            ))
            .unwrap();
            env.exec(&format!("A_Admin.SetSpec({to}); checkNewSpec({spec}); HideUIPanel(PlayerSpellsFrame)"))
                .unwrap();
        }
    }
}
}

prefork_full_ui_case! {
fn the_active_loadout_picked_again_drops_staged_talents(env: &WowLuaEnv) {
    env.exec("A_Admin.ResetTalents()").unwrap();
    crate::common::save_loadout(env, "Own build");
    replay(env, &format!("{PICK_LOADOUT}{}", r#"
        PlayerSpellsUtil.OpenToClassTalentsTab()
        A_Admin.AdvanceTime(.3)
        local frame = PlayerSpellsFrame.TalentsFrame
        local config = frame:GetConfigID()
        local loadout = C_ClassTalents.GetConfigIDsBySpecID(PlayerUtil.GetCurrentSpecID())[1]
        -- A character without a loadout loses its talents.
        pickLoadout(frame, loadout, 1)
        local messages = 0
        local function count() messages = messages + 1 end
        hooksecurefunc(UIErrorsFrame, 'AddExternalErrorMessage', count)
        hooksecurefunc('StaticPopup_ShowNotification', count)
        local node, old
        for button in frame:EnumerateAllTalentButtons() do
            if button:IsVisible() and button:GetNodeInfo().type ~= Enum.TraitNodeType.Selection
                and button:CanPurchaseRank() then
                node, old = button:GetNodeID(), button:GetNodeInfo().ranksPurchased
                button:Click('LeftButton')
                break
            end
        end
        A_Admin.AdvanceTime(.3)
        local function shownRanks() return frame:GetTalentButtonByNodeID(node):GetNodeInfo().ranksPurchased end
        assert(C_Traits.ConfigHasStagedChanges(config) and shownRanks() == old + 1)

        -- The staged talent is lost.
        pickLoadout(frame, loadout, 1)
        assert(not C_Traits.ConfigHasStagedChanges(config), 'staged changes stay')
        assert(shownRanks() == old, 'the window shows ' .. shownRanks() .. ' ranks')
        assert(frame.LoadSystem:GetSelectionID() == loadout, 'the selection is lost')
        assert(messages == 0, messages .. ' messages')
    "#));
}
}

prefork_full_ui_case! {
fn an_open_talent_window_follows_a_class_change(env: &WowLuaEnv) {
    replay(env, r#"
        A_Admin.SetPlayerClass(2)
        PlayerSpellsUtil.OpenToClassTalentsTab()
        A_Admin.AdvanceTime(.3)
        local frame = PlayerSpellsFrame.TalentsFrame
        local function shownNodes(tree)
            local count = 0
            for _, nodeID in ipairs(C_Traits.GetTreeNodes(tree)) do
                local button = frame:GetTalentButtonByNodeID(nodeID)
                count = count + (button and button:IsVisible() and 1 or 0)
            end
            return count
        end
        assert(frame:GetTalentTreeID() == 790 and shownNodes(790) > 40, shownNodes(790) .. ' Paladin nodes')
        local configs = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('ACTIVE_COMBAT_CONFIG_CHANGED')
        listener:SetScript('OnEvent', function(_, _, config) configs[#configs + 1] = config end)
        A_Admin.SetPlayerClass(8)
        A_Admin.SetPlayerClass(8)
        A_Admin.AdvanceTime(.3)
        local active = C_ClassTalents.GetActiveConfigID()
        assert(#configs == 1 and configs[1] == active, #configs .. ' events')
        assert(frame:GetConfigID() == active and frame:GetTalentTreeID() == 658)
        assert(shownNodes(658) > 40, shownNodes(658) .. ' Mage nodes')
        assert(shownNodes(790) == 0, shownNodes(790) .. ' Paladin nodes stay')
    "#);
}
}

prefork_full_ui_case! {
fn an_open_talent_window_follows_the_specialization_cast(env: &WowLuaEnv) {
    replay(env, "");
    for (class, from, to, spec) in [(3, 1, 3, 255), (2, 2, 3, 70)] {
        env.exec(&format!("A_Admin.SetPlayerClass({class}); A_Admin.SetSpec({from}); {OPEN_TALENTS}"))
            .unwrap();
        env.exec(&format!(
            "assert(C_SpecializationInfo.SetSpecialization({to})); A_Admin.AdvanceTime(30)
             assert(C_SpecializationInfo.GetSpecialization() == {from})"
        ))
        .unwrap();
        wow_ui_sim::lua_api::cast_completion::tick_casting(env);
        env.exec(&format!("checkNewSpec({spec}); HideUIPanel(PlayerSpellsFrame)"))
            .unwrap();
    }
}
}

prefork_full_ui_case! {
fn original_talent_import_dialog_creates_two_named_loadouts(env: &WowLuaEnv) {
    replay(env,r#"
        PlayerSpellsUtil.ToggleClassTalentFrame(); A_Admin.AdvanceTime(.3);
        local f=PlayerSpellsFrame.TalentsFrame;
        local function row(text)
            local b=EnumerateFrames(); while b do
                if b:IsVisible() and b:IsObjectType('Button') then
                    if b:GetText()==text then return b end
                    for _,r in ipairs({b:GetRegions()}) do
                        if r:IsObjectType('FontString') and r:GetText()==text then return b end
                    end
                end
                b=EnumerateFrames(b);
            end
            error('missing row '..text);
        end
        for _,name in ipairs({'Audit Import A','Audit Import B'}) do
            local spec=PlayerUtil.GetCurrentSpecID(); local count=#C_ClassTalents.GetConfigIDsBySpecID(spec);
            local export=f:GetLoadoutExportString(); assert(type(export)=='string' and #export>0);
            f.LoadSystem:GetDropdown():OpenMenu(); A_Admin.AdvanceTime(.3); row(TALENT_FRAME_DROP_DOWN_IMPORT):Click();
            local d=ClassTalentLoadoutImportDialog; assert(d:IsVisible());
            d.NameControl:GetEditBox():SetText(name); d.ImportControl:GetEditBox():SetText(export);
            assert(d.AcceptButton:IsEnabled()); d.AcceptButton:Click(); A_Admin.AdvanceTime(.3);
            assert(not d:IsVisible()); local ids=C_ClassTalents.GetConfigIDsBySpecID(spec); assert(#ids==count+1);
            assert(C_Traits.GetConfigInfo(ids[#ids]).name==name);
        end
    "#);
}
}

prefork_full_ui_case! {
fn a_loadout_of_the_dropdown_is_applied_and_stays_selected(env: &WowLuaEnv) {
    env.exec("A_Admin.ResetTalents()").unwrap();
    crate::common::save_loadout(env, "Own build");
    replay(env, &format!("{PICK_LOADOUT}{}", r#"
        PlayerSpellsUtil.ToggleClassTalentFrame(); A_Admin.AdvanceTime(.3)
        local frame = PlayerSpellsFrame.TalentsFrame
        local active, spec = C_ClassTalents.GetActiveConfigID(), PlayerUtil.GetCurrentSpecID()
        assert(frame:GetConfigID() == active and frame.LoadSystem:GetSelectionID() == nil)
        local node
        for _, id in ipairs(C_Traits.GetTreeNodes(C_Traits.GetConfigInfo(active).treeIDs[1])) do
            local info = C_Traits.GetNodeInfo(active, id)
            if info.isVisible and info.type == Enum.TraitNodeType.Single and info.canPurchaseRank then
                node = id
                break
            end
        end
        assert(C_Traits.PurchaseRank(active, node))
        assert(C_Traits.CommitConfig(active))
        A_Admin.AdvanceTime(.3)

        local loadout = C_ClassTalents.GetConfigIDsBySpecID(spec)[1]
        pickLoadout(frame, loadout, 1)
        assert(not frame:IsCommitInProgress() and not frame:HasAnyConfigChanges())
        assert(C_Traits.GetNodeInfo(active, node).ranksPurchased == 0)
        assert(C_ClassTalents.GetActiveConfigID() == active and frame:GetConfigID() == active)
        assert(frame.LoadSystem:GetSelectionID() == loadout)
        assert(C_ClassTalents.GetLastSelectedSavedConfigID(spec) == loadout)
    "#));
}
}
