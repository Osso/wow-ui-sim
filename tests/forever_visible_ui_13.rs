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
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end").unwrap();
    env.exec(script).unwrap();
}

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
local function check(label, quality, pvpEnabled)
    UnitPopup_OpenMenu('SELF',{fromPlayerFrame=true,ownerFrame=PlayerFrame,unit='player'});
    A_Admin.AdvanceTime(.6);
    assert(menuRow(label) and menuRow(quality), 'expected visible loot menu rows');
    assert(assert(menuRow(PVP_FLAG)):IsEnabled()==pvpEnabled);
    Menu.GetManager():CloseMenus();
end
assert(C_PartyInfo.SetLootMethod(Enum.LootMethod.Group));
assert(C_PartyInfo.GetLootMethod()==Enum.LootMethod.Group);
check(LOOT_GROUP_LOOT,ITEM_QUALITY2_DESC,true);
assert(C_PartyInfo.SetLootMethod(Enum.LootMethod.Freeforall));
assert(C_PartyInfo.GetLootMethod()==Enum.LootMethod.Freeforall);
SetLootThreshold(4);
A_Admin.SetWarModeObservation(false,true,false);
check(LOOT_FREE_FOR_ALL,ITEM_QUALITY4_DESC,false);
"#;

#[test]
fn original_open_all_mail_claims_money_and_distinct_stacks() {
    replay(MAIL_OPEN_ALL);
}

const MAIL_OPEN_ALL: &str = r#"
A_Admin.SetManualClock(100);
A_Admin.ClearBags(); A_Admin.SetMoney(100000); A_Admin.ClearInbox();
A_Admin.AddMail('Audit Sender','Audit supplies','Audit body',12345,{{item_id=19168,count=1},{item_id=2840,count=8}},12);
A_Admin.AddMail('Second Sender','More supplies','Audit body',400,{{item_id=2840,count=3}},12);
A_Admin.OpenMailbox(); A_Admin.AdvanceTime(.6);
assert(OpenAllMail:IsVisible() and OpenAllMail:IsEnabled());
local sawPending=false;
OpenAllMail:HookScript('OnEvent',function(_,event)
    if event=='MAIL_INBOX_UPDATE' and C_Mail.IsCommandPending() then sawPending=true end
end);
OpenAllMail:Click();
assert(not OpenAllMail:IsEnabled() and OpenAllMail:GetText()==OPEN_ALL_MAIL_BUTTON_OPENING);
for i=1,8 do A_Admin.AdvanceTime(1) end;
assert(GetMoney()==112745 and C_Item.GetItemCount(19168)==1 and C_Item.GetItemCount(2840)==11);
assert(OpenAllMail:IsEnabled() and OpenAllMail:GetText()==OPEN_ALL_MAIL_BUTTON);
assert(sawPending and not C_Mail.IsCommandPending());
A_Admin.AddMail('Third sender','Cancel retrieval','Audit body',200,{{item_id=2840,count=4}},12);
OpenAllMail:Click();
assert(not OpenAllMail:IsEnabled() and GetMoney()==112945);
A_Admin.FireEvent('MAIL_OPEN_ALL_CANCELED');
A_Admin.AdvanceTime(1);
assert(OpenAllMail:IsEnabled() and C_Item.GetItemCount(2840)==11);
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
A_Admin.SetShiftKeyDown(false);
StackSplitFrame.RightButton:Click(); StackSplitFrame.RightButton:Click();
StackSplitFrame.OkayButton:Click();
A_Admin.AdvanceTime(.6);
-- The held part stays in its slot, which is locked (VERIFIED, clean-room answer 172). The full count
-- while it is held is INFERRED there.
local held=C_Container.GetContainerItemInfo(0,5);
assert(held.stackCount==8 and held.isLocked and GetCursorInfo()=='item');
assert(bagButton(7)):Click('LeftButton');
A_Admin.AdvanceTime(.6);
assert(C_Container.GetContainerItemInfo(0,5).stackCount==5);
assert(C_Container.GetContainerItemInfo(0,7).stackCount==3);
ChatFrameUtil.ActivateChat(ChatFrame1EditBox);
ChatFrame1EditBox:SetText('');
A_Admin.SetShiftKeyDown(true);
second:Click('RightButton');
assert(StackSplitFrame:IsVisible() and StackSplitFrame.maxStack==5 and ChatFrame1EditBox:GetText()=='');
StackSplitFrame:Hide();
ChatFrameUtil.ActivateChat(ChatFrame1EditBox);
second:Click('LeftButton');
A_Admin.SetShiftKeyDown(false);
assert(not StackSplitFrame:IsVisible() and ChatFrame1EditBox:GetText():find('item:2840',1,true));
assert(C_TradeSkillUI.GetSkillLineForGear(C_Container.GetContainerItemLink(0,5))==nil);
-- The Skinning Knife is a weapon on Forever (clean-room answer 271).
assert(select('#',C_TradeSkillUI.GetSkillLineForGear(7005))==1 and C_TradeSkillUI.GetSkillLineForGear(7005)==nil);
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
    zone.MenuArrowButton:OpenMenu(); A_Admin.AdvanceTime(.6);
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
