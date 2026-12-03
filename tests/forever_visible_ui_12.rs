#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(script: &str) {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec(script).unwrap();
}

#[test]
fn original_legacy_reset_refunds_two_purchased_nodes() {
    replay_legacy(LEGACY_ROOT);
    replay_legacy(LEGACY_OTHER);
}

fn replay_legacy(script: &str) {
    crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape(
        &["Blizzard_LegacySystem"],
        &[],
        |env, _| env.exec(script).unwrap(),
    );
}

const LEGACY_ROOT: &str = r#"
A_Admin.SetManualClock(100);
A_Admin.SetTalentRank(110289,1);
LegacySystemFrame:SelectPage(3);
ShowUIPanel(LegacySystemFrame);
A_Admin.AdvanceTime(.5);
local p=LegacySystemFrame.TreePage.LegacyTreeTraitPanel;
EventRegistry:TriggerEvent('Legacy.SelectTree',1);
A_Admin.AdvanceTime(.5);
local id=p:GetConfigID();
local nodeID=110289;
local node=p:GetTalentButtonByNodeID(nodeID);
assert(node and node:IsVisible());
p:UpdateTreeCurrencyInfo();
p:UpdateConfigButtonsState();
A_Admin.AdvanceTime(.5);
local b=p.ResetButton;
print('AUDIT_LEGACY_TREE',id,p:GetTalentTreeID(),nodeID,C_Traits.GetNodeInfo(id,nodeID).ranksPurchased,p.SpentPointsFrame.Text:GetText(),b:IsVisible(),b:IsEnabled());
print("AUDIT_LEGACY_NODE",node:GetNodeInfo().ranksPurchased,p:HasAnyPurchasedRanks(),type(C_Traits.ResetTree));
assert(b:IsVisible() and b:IsEnabled());
b:Click();
A_Admin.AdvanceTime(.5);
print('AUDIT_RESET_AFTER',C_Traits.GetNodeInfo(id,nodeID).ranksPurchased,p.SpentPointsFrame.Text:GetText(),p:HasAnyConfigChanges(),p.ApplyButton:IsEnabled());
assert(C_Traits.GetNodeInfo(id,nodeID).ranksPurchased==0 and tonumber(p.SpentPointsFrame.Text:GetText())==0 and p:HasAnyConfigChanges() and p.ApplyButton:IsEnabled());
p.UndoButton:Click();
A_Admin.AdvanceTime(.5);
assert(C_Traits.GetNodeInfo(id,nodeID).ranksPurchased==1)
"#;

const LEGACY_OTHER: &str = r#"
A_Admin.SetManualClock(100);
A_Admin.SetTalentRank(110284,1);
LegacySystemFrame:SelectPage(3);
ShowUIPanel(LegacySystemFrame);
A_Admin.AdvanceTime(.5);
local p=LegacySystemFrame.TreePage.LegacyTreeTraitPanel;
EventRegistry:TriggerEvent('Legacy.SelectTree',1);
A_Admin.AdvanceTime(.5);
local id=p:GetConfigID();
local nodeID=110284;
local node=p:GetTalentButtonByNodeID(nodeID);
assert(node and node:IsVisible());
p:UpdateTreeCurrencyInfo();
p:UpdateConfigButtonsState();
A_Admin.AdvanceTime(.5);
local b=p.ResetButton;
print('AUDIT_LEGACY_TREE',id,p:GetTalentTreeID(),nodeID,C_Traits.GetNodeInfo(id,nodeID).ranksPurchased,p.SpentPointsFrame.Text:GetText(),b:IsVisible(),b:IsEnabled());
print("AUDIT_LEGACY_NODE",node:GetNodeInfo().ranksPurchased,p:HasAnyPurchasedRanks(),type(C_Traits.ResetTree));
assert(b:IsVisible() and b:IsEnabled());
b:Click();
A_Admin.AdvanceTime(.5);
print('AUDIT_RESET_AFTER',C_Traits.GetNodeInfo(id,nodeID).ranksPurchased,p.SpentPointsFrame.Text:GetText(),p:HasAnyConfigChanges(),p.ApplyButton:IsEnabled());
assert(C_Traits.GetNodeInfo(id,nodeID).ranksPurchased==0 and tonumber(p.SpentPointsFrame.Text:GetText())==0 and p:HasAnyConfigChanges() and p.ApplyButton:IsEnabled())
"#;

#[test]
fn original_turn_strafe_presets_change_both_bindings() {
    replay(CLASSIC);
    replay(ENHANCED);
}

const CLASSIC: &str = r#"
A_Admin.SetManualClock(100);
SetBinding('A','STRAFELEFT');
SetBinding('D','STRAFERIGHT');
SettingsPanel:Open();
local function find(list) for _,c in ipairs(list) do if c:GetName()==PRESET_LABEL then return c end;
if c.subcategories then local s=find(c.subcategories);
if s then return s end end end end;
local cat=assert(find(SettingsPanel:GetAllCategories()),'no preset');
SettingsPanel:SelectCategory(cat,true);
A_Admin.AdvanceTime(.5);
print('AUDIT_PRESET',PRESET_LABEL,CLASSIC_TURN_STRAFE_KEYBINDINGS_BUTTON_TEXT,ENHANCED_TURN_STRAFE_KEYBINDINGS_BUTTON_TEXT,GetBindingKey('TURNLEFT'),GetBindingKey('STRAFELEFT'));
local b;
local f=EnumerateFrames();
while f do if f:IsVisible() and f:IsObjectType('Button') and f.GetText then local t=f:GetText();
if t==CLASSIC_TURN_STRAFE_KEYBINDINGS_BUTTON_TEXT then b=f end;
if t and t~='' then print('AUDIT_BUTTON',f:GetDebugName(),t) end end;
f=EnumerateFrames(f) end;
assert(b,'no visible preset turn/strafe button');
print('AUDIT_BUTTON_SRC',b:GetDebugName(),b:IsEnabled(),debug.getinfo(b:GetScript('OnClick'),'S').source);
b:Click();
A_Admin.AdvanceTime(.5);
print('AUDIT_AFTER',GetBindingAction('A'),GetBindingAction('D'));
assert(GetBindingAction('A')=='TURNLEFT' and GetBindingAction('D')=='TURNRIGHT')
"#;

const ENHANCED: &str = r#"
A_Admin.SetManualClock(100);
SetBinding('A','TURNLEFT');
SetBinding('D','TURNRIGHT');
SettingsPanel:Open();
local function find(list) for _,c in ipairs(list) do if c:GetName()==PRESET_LABEL then return c end;
if c.subcategories then local s=find(c.subcategories);
if s then return s end end end end;
local cat=assert(find(SettingsPanel:GetAllCategories()),'no preset');
SettingsPanel:SelectCategory(cat,true);
A_Admin.AdvanceTime(.5);
print('AUDIT_PRESET',PRESET_LABEL,CLASSIC_TURN_STRAFE_KEYBINDINGS_BUTTON_TEXT,ENHANCED_TURN_STRAFE_KEYBINDINGS_BUTTON_TEXT,GetBindingKey('TURNLEFT'),GetBindingKey('STRAFELEFT'));
local b;
local f=EnumerateFrames();
while f do if f:IsVisible() and f:IsObjectType('Button') and f.GetText then local t=f:GetText();
if t==ENHANCED_TURN_STRAFE_KEYBINDINGS_BUTTON_TEXT then b=f end;
if t and t~='' then print('AUDIT_BUTTON',f:GetDebugName(),t) end end;
f=EnumerateFrames(f) end;
assert(b,'no visible preset turn/strafe button');
print('AUDIT_BUTTON_SRC',b:GetDebugName(),b:IsEnabled(),debug.getinfo(b:GetScript('OnClick'),'S').source);
b:Click();
A_Admin.AdvanceTime(.5);
print('AUDIT_AFTER',GetBindingAction('A'),GetBindingAction('D'));
assert(GetBindingAction('A')=='STRAFELEFT' and GetBindingAction('D')=='STRAFERIGHT')
"#;

#[test]
fn original_auction_hover_shows_two_items() {
    replay(SWORD);
    replay(PANTS);
}

const SWORD: &str = r#"
A_Admin.SetManualClock(100);
A_Admin.ClearAuctionBrowseResults();
A_Admin.ClearAuctionItemSearchResults();
A_Admin.SetMoney(500000);
A_Admin.AddAuctionBrowseResult(1728,29,2500,1,false,7001);
A_Admin.AddAuctionItemSearchResult(1728,29,101,1,1000,1100,2500,1,1800,'SellerOne');
A_Admin.AddAuctionItemSearchResult(1728,29,102,1,1200,1300,2700,2,3600,'SellerTwo');
ShowAuctionHouseFrame();
AuctionHouseFrame.SearchBar.SearchButton:Click();
local f=AuctionHouseFrame.BrowseResultsFrame;
local row=C_AuctionHouse.GetBrowseResults()[1];
print('BROWSE',row and row.itemKey.itemID);
f:OnBrowseResultSelected(row);
print('DETAILS',AuctionHouseFrame.ItemBuyFrame:IsVisible(),C_AuctionHouse.GetNumItemSearchResults(row.itemKey));
local buy=AuctionHouseFrame.ItemBuyFrame;
local item=C_AuctionHouse.GetItemSearchResultInfo(row.itemKey,1);
buy:OnAuctionSelected(item);
local b=buy.ItemDisplay.ItemButton;
local k=buy.ItemDisplay:GetItemKey();
print('AUDIT_ITEM_HOVER',b:IsVisible(),k and k.itemID,k and k.itemLevel,debug.getinfo(b:GetScript('OnEnter'),'S').source,GetItemInfo(1728));
assert(b:IsVisible() and k and k.itemID==1728);
b:GetScript('OnEnter')(b);
A_Admin.AdvanceTime(.5);
print('AUDIT_TOOLTIP',GameTooltip:IsVisible(),GameTooltipTextLeft1:GetText());
assert(GameTooltip:IsVisible() and GameTooltipTextLeft1:GetText()==GetItemInfo(1728))
"#;

const PANTS: &str = r#"
A_Admin.SetManualClock(100);
A_Admin.ClearAuctionBrowseResults();
A_Admin.ClearAuctionItemSearchResults();
A_Admin.SetMoney(500000);
A_Admin.AddAuctionBrowseResult(2852,5,2500,1,false,7001);
A_Admin.AddAuctionItemSearchResult(2852,5,101,1,1000,1100,2500,1,1800,'SellerOne');
A_Admin.AddAuctionItemSearchResult(2852,5,102,1,1200,1300,2700,2,3600,'SellerTwo');
ShowAuctionHouseFrame();
AuctionHouseFrame.SearchBar.SearchButton:Click();
local f=AuctionHouseFrame.BrowseResultsFrame;
local row=C_AuctionHouse.GetBrowseResults()[1];
print('BROWSE',row and row.itemKey.itemID);
f:OnBrowseResultSelected(row);
print('DETAILS',AuctionHouseFrame.ItemBuyFrame:IsVisible(),C_AuctionHouse.GetNumItemSearchResults(row.itemKey));
local buy=AuctionHouseFrame.ItemBuyFrame;
local item=C_AuctionHouse.GetItemSearchResultInfo(row.itemKey,1);
buy:OnAuctionSelected(item);
local b=buy.ItemDisplay.ItemButton;
local k=buy.ItemDisplay:GetItemKey();
print('AUDIT_ITEM_HOVER',b:IsVisible(),k and k.itemID,k and k.itemLevel,debug.getinfo(b:GetScript('OnEnter'),'S').source,GetItemInfo(2852));
assert(b:IsVisible() and k and k.itemID==2852);
b:GetScript('OnEnter')(b);
A_Admin.AdvanceTime(.5);
print('AUDIT_TOOLTIP',GameTooltip:IsVisible(),GameTooltipTextLeft1:GetText());
assert(GameTooltip:IsVisible() and GameTooltipTextLeft1:GetText()==GetItemInfo(2852))
"#;

#[test]
fn original_chat_defaults_resets_custom_window() {
    replay(RESET);
}

const RESET: &str = r#"
A_Admin.SetManualClock(100);
JoinChannelByName('Audit Expedition');
JoinChannelByName('Audit Outriders');
JoinChannelByName('General');
AddChatWindowChannel(2,'General');
SetChatWindowName(1,'Audit General');
SetChatWindowSize(1,14);
SetChatWindowName(2,'Audit Combat');
SetChatWindowSize(2,20);
ShowUIPanel(ChatConfigFrame);
ChatConfigFrame.ChatTabManager:UpdateSelection(1);
A_Admin.AdvanceTime(.5);
ChatConfigCategoryFrameButton3:Click();
A_Admin.AdvanceTime(.5);
print('AUDIT_CHANNELS',ChatConfigChannelSettings:IsVisible(),GetChannelList());
print('AUDIT_MOVE_SRC',debug.getinfo(ChatConfigChannelSettings_MoveChannelDown,'S').source);
assert(ChatConfigChannelSettings:IsVisible());
assert(GetChannelName('Audit Expedition')==1 and GetChannelName('Audit Outriders')==2);
local b=ChatConfigFrame.DefaultButton;
assert(b:IsVisible() and b:IsEnabled());
b:Click();
A_Admin.AdvanceTime(.5);
local p=assert(StaticPopup_FindVisible('RESET_CHAT'));
print('AUDIT_RESET_POP',p:IsVisible(),debug.getinfo(StaticPopupDialogs.RESET_CHAT.OnAccept,'S').source);
p:GetButton1():Click();
A_Admin.AdvanceTime(.5);
print('AUDIT_RESET_AFTER',p:IsVisible(),GetChannelList());
assert(not p:IsVisible());
local n1,s1=GetChatWindowInfo(1);
local n2,s2=GetChatWindowInfo(2);
assert(n1==GENERAL and n2==COMBAT_LOG and s1==CHAT_FRAME_DEFAULT_FONT_SIZE and s2==CHAT_FRAME_DEFAULT_FONT_SIZE);
assert(GetChatWindowChannels(1)=='General' and select('#',GetChatWindowChannels(2))==0);
assert(GetChannelName('Audit Expedition')==1 and GetChannelName('Audit Outriders')==2)
"#;

#[test]
fn original_chat_channel_moves_in_both_directions() {
    replay(MOVE);
}

const MOVE: &str = r#"
A_Admin.SetManualClock(100);
JoinChannelByName('Audit Expedition');
JoinChannelByName('Audit Outriders');
ShowUIPanel(ChatConfigFrame);
ChatConfigFrame.ChatTabManager:UpdateSelection(1);
A_Admin.AdvanceTime(.5);
ChatConfigCategoryFrameButton3:Click();
A_Admin.AdvanceTime(.5);
print('AUDIT_CHANNELS',ChatConfigChannelSettings:IsVisible(),GetChannelList());
print('AUDIT_MOVE_SRC',debug.getinfo(ChatConfigChannelSettings_MoveChannelDown,'S').source);
assert(ChatConfigChannelSettings:IsVisible());
assert(GetChannelName('Audit Expedition')==1 and GetChannelName('Audit Outriders')==2);
SetSelectedDisplayChannel(1);
ChangeChatColor('CHANNEL1',1,0,0);
ChangeChatColor('CHANNEL2',0,1,0);
ChatConfigChannelSettings_MoveChannelDown(1);
A_Admin.AdvanceTime(.5);
assert(GetChannelName('Audit Expedition')==2 and GetChannelName('Audit Outriders')==1);
assert(GetSelectedDisplayChannel()==2);
assert(CHAT_CONFIG_CHANNEL_LIST[1].channelName=='Audit Outriders');
assert(CHAT_CONFIG_CHANNEL_LIST[2].channelName=='Audit Expedition');
assert(C_ChatInfo.GetColorForChatType('CHANNEL1').g==1 and C_ChatInfo.GetColorForChatType('CHANNEL2').r==1);
ChatConfigChannelSettings_MoveChannelUp(2);
A_Admin.AdvanceTime(.5);
assert(GetChannelName('Audit Expedition')==1 and GetChannelName('Audit Outriders')==2);
assert(GetSelectedDisplayChannel()==1);
assert(CHAT_CONFIG_CHANNEL_LIST[1].channelName=='Audit Expedition');
assert(CHAT_CONFIG_CHANNEL_LIST[2].channelName=='Audit Outriders');
assert(C_ChatInfo.GetColorForChatType('CHANNEL1').r==1 and C_ChatInfo.GetColorForChatType('CHANNEL2').g==1);
A_Admin.SetChatChannelGroup('Audit Outriders',Enum.ChatChannelType.PublicParty);
assert(GetNumGroupChannels()==1 and GetNumDisplayChannels()==2);
assert(GetChannelName('Audit Expedition')==1 and GetSelectedDisplayChannel()==2);
assert(select(4,GetChannelDisplayInfo(1))==2 and select(4,GetChannelDisplayInfo(2))==1);
ChatConfigChannelSettings_MoveChannelDown(1);
A_Admin.AdvanceTime(.5);
assert(GetChannelName('Audit Expedition')==2 and GetSelectedDisplayChannel()==2);
assert(GetNumGroupChannels()==1 and select(4,GetChannelDisplayInfo(1))==1 and select(4,GetChannelDisplayInfo(2))==2)
"#;

#[test]
fn original_loot_roll_transition_restores_distinct_cards() {
    replay(LOOT_TRANSITION);
}

const LOOT_TRANSITION: &str = r#"
A_Admin.SetManualClock(100);
A_Admin.SetPartySize(4);
A_Admin.StartLootRoll(77,60000,'Thunderfury','Interface\\Icons\\INV_Sword_39',4,200,'|Hitem:19019|h[Thunderfury]|h');
A_Admin.StartLootRoll(78,35000,'Copper Bar','Interface\\Icons\\INV_Ingot_02',1,1,'|Hitem:2840|h[Copper Bar]|h');
A_Admin.AdvanceTime(.6);
assert(GroupLootFrame1:IsVisible() and GroupLootFrame2:IsVisible());
A_Admin.FireEvent('INPUT_DEVICE_INTERFACE_TRANSITION',Enum.InputDeviceInterfaceType.Mkb,Enum.InputDeviceInterfaceType.Gamepad);
A_Admin.AdvanceTime(.6);
assert(GroupLootFrame1:IsVisible() and GroupLootFrame2:IsVisible());
local seen={};
for _,frame in ipairs({GroupLootFrame1,GroupLootFrame2}) do
    local low,high=frame.Timer:GetMinMaxValues();
    assert(low==0 and frame.rollTime==high);
    seen[frame.rollID]=high;
end
assert(seen[77]==60000 and seen[78]==35000);
"#;

#[test]
fn original_self_popup_displays_distinct_party_loot_choices() {
    replay(PARTY_POPUP);
}

const PARTY_POPUP: &str = r#"
A_Admin.SetManualClock(100);
A_Admin.SetPartySize(2);
A_Admin.SetPartyMember(1,'Audit One',2,20);
A_Admin.SetPartyMember(2,'Audit Two',8,20);
A_Admin.SetPartyLeader(0);
A_Admin.AdvanceTime(.6);
local function menuRow(label)
    for _,row in ipairs({Menu.GetManager():GetOpenMenu():GetChildren()}) do
        if row:IsVisible() and row.fontString and row.fontString:GetText()==label then return row end
    end
end
local function check(method, threshold, label, quality)
    assert(C_PartyInfo.SetLootMethod(method));
    SetLootThreshold(threshold);
    UnitPopup_OpenMenu('SELF',{fromPlayerFrame=true,ownerFrame=PlayerFrame,unit='player'});
    A_Admin.AdvanceTime(.6);
    assert(menuRow(label) and menuRow(quality), 'expected visible loot menu rows');
    Menu.GetManager():CloseMenus();
end
check(Enum.LootMethod.Group,2,LOOT_GROUP_LOOT,ITEM_QUALITY2_DESC);
check(Enum.LootMethod.Freeforall,4,LOOT_FREE_FOR_ALL,ITEM_QUALITY4_DESC);
"#;

#[test]
fn original_open_all_mail_claims_money_and_distinct_stacks() {
    replay(MAIL_OPEN_ALL);
}

const MAIL_OPEN_ALL: &str = r#"
A_Admin.SetManualClock(100);
A_Admin.ClearBags(); A_Admin.SetMoney(100000); A_Admin.ClearInbox();
A_Admin.AddMail('Audit Sender','Audit supplies','Audit body',12345,{{item_id=1728,count=1},{item_id=2840,count=8}},12);
A_Admin.AddMail('Second Sender','More supplies','Audit body',400,{{item_id=2840,count=3}},12);
A_Admin.OpenMailbox(); A_Admin.AdvanceTime(.6);
assert(OpenAllMail:IsVisible() and OpenAllMail:IsEnabled());
OpenAllMail:Click();
assert(not OpenAllMail:IsEnabled() and OpenAllMail:GetText()==OPEN_ALL_MAIL_BUTTON_OPENING);
for i=1,8 do A_Admin.AdvanceTime(1) end;
assert(GetMoney()==112745 and C_Item.GetItemCount(1728)==1 and C_Item.GetItemCount(2840)==11);
assert(OpenAllMail:IsEnabled() and OpenAllMail:GetText()==OPEN_ALL_MAIL_BUTTON);
assert(not C_Mail.IsCommandPending());
"#;

#[test]
fn original_bag_modified_click_splits_or_links_stack() {
    replay(BAG_MODIFIED_CLICK);
}

const BAG_MODIFIED_CLICK: &str = r#"
A_Admin.SetManualClock(100);
A_Admin.ClearBags(); A_Admin.AddBagItem(0,5,2840,8); A_Admin.AddBagItem(0,6,2840,5);
OpenBackpack(); A_Admin.AdvanceTime(.6);
local function bagButton(slot)
    local b=EnumerateFrames();
    while b do
        if b:IsVisible() and b.GetItemLocation and b.GetBagID and b:GetBagID()==0 and b:GetID()==slot then return b end
        b=EnumerateFrames(b);
    end
end
local first,second=assert(bagButton(5)),assert(bagButton(6));
A_Admin.SetShiftKeyDown(true);
first:Click('LeftButton');
assert(StackSplitFrame:IsVisible() and StackSplitFrame.maxStack==8);
StackSplitFrame:Hide();
second:Click('RightButton');
assert(StackSplitFrame:IsVisible() and StackSplitFrame.maxStack==5);
StackSplitFrame:Hide();
ChatFrameUtil.ActivateChat(ChatFrame1EditBox);
ChatFrame1EditBox:SetText('');
second:Click('LeftButton');
A_Admin.SetShiftKeyDown(false);
assert(not StackSplitFrame:IsVisible() and ChatFrame1EditBox:GetText():find('item:2840',1,true));
"#;

#[test]
fn original_world_map_zone_dropdown_selects_distinct_zones() {
    replay(WORLD_MAP_ZONE);
}

const WORLD_MAP_ZONE: &str = r#"
A_Admin.SetManualClock(100);
ToggleWorldMap(); A_Admin.AdvanceTime(.6);
assert(WorldMapFrame:IsVisible() and WorldMapFrame:GetMapID()==1436);
local function selectZone(current, destination, mapID)
    local zone;
    for _,f in ipairs({WorldMapFrame.navBar:GetChildren()}) do
        if f:IsVisible() and f.MenuArrowButton and f:GetText()==current then zone=f end
    end
    assert(zone and zone.MenuArrowButton:IsVisible());
    zone.MenuArrowButton:Click(); A_Admin.AdvanceTime(.6);
    local menu=assert(Menu.GetManager():GetOpenMenu(),'zone dropdown has no menu');
    for _,row in ipairs({menu:GetChildren()}) do
        if row:IsVisible() and row.fontString and row.fontString:GetText()==destination then
            row:Click(); A_Admin.AdvanceTime(.6);
            assert(WorldMapFrame:GetMapID()==mapID); return;
        end
    end
    error('missing zone row '..destination);
end
selectZone('Westfall','Elwynn Forest',1429);
selectZone('Elwynn Forest','Duskwood',1431);
"#;
