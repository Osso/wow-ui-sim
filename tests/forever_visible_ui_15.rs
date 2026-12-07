#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(script: &str) {
    let env = WowLuaEnv::new().unwrap();
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env.set_screen_size(1600.0, 1200.0);
    env.fire_event("DISPLAY_SIZE_CHANGED").unwrap();
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env.exec(script).unwrap();
}

#[test]
fn original_guild_news_filters_reopen_with_distinct_choices() {
    let supports_reshow = cfg!(feature = "client-wowforever");
    replay(&format!("local supportsReshow = {supports_reshow}\n{NEWS}"));
}

const NEWS: &str = r#"
A_Admin.SetPlayerBattleNetInfo("Uther#1234",42,nil,nil,nil,nil,nil,true,true)
assert(BNConnected())
A_Admin.SetGuildInfo("Audit Guild", "Guild Master", 3)
ToggleGuildFrame(); A_Admin.AdvanceTime(.3)
CommunitiesFrame.GuildInfoTab:Click(); A_Admin.AdvanceTime(.3)
local b = CommunitiesFrame.GuildDetailsFrame.News.SetFiltersButton
local f = CommunitiesGuildNewsFiltersFrame
assert(b:IsVisible() and b:IsEnabled())
A_Admin.SetEncounterGuildNewsEnabled(true)
b:Click(); assert(f:IsVisible() and f.DungeonEncounter:IsShown())
local a, c = f.EpicItemLooted, f.LegendaryItemLooted
assert(a:IsVisible() and c:IsVisible() and a:GetChecked() and c:GetChecked())
a:Click(); f.CloseButton:Click(); b:Click()
assert(not a:GetChecked() and c:GetChecked())
a:Click(); c:Click(); f.CloseButton:Click(); b:Click()
assert(a:GetChecked() and not c:GetChecked())
-- Native numeric nonzero selects a bit; the original pane reads it on reopen.
local updates = 0
CommunitiesFrame.GuildDetailsFrame.News:HookScript('OnEvent', function(_, event)
    if event == 'GUILD_NEWS_UPDATE' then updates = updates + 1 end
end)
SetGuildNewsFilter(c:GetID(), -2)
assert(updates == 1)
SetGuildNewsFilter(c:GetID(), 2)
assert(updates == 1)
f.CloseButton:Click(); b:Click()
assert(a:GetChecked() and c:GetChecked())
SetGuildNewsFilter(a:GetID(), 0)
f.CloseButton:Click(); b:Click()
assert(not a:GetChecked() and c:GetChecked())
A_Admin.SetEncounterGuildNewsEnabled(false); f.CloseButton:Click(); b:Click()
assert(not f.DungeonEncounter:IsShown())
A_Admin.SetEncounterGuildNewsEnabled(true); f.CloseButton:Click(); b:Click()
assert(C_GuildInfo.IsEncounterGuildNewsEnabled())
-- Retail only hides invalid rows, while Forever sets visibility on every open.
assert(f.DungeonEncounter:IsShown() == supportsReshow)
"#;

#[test]
fn original_tabard_vendor_opens_and_cycles_supplied_emblems() {
    replay(TABARD);
}

const TABARD: &str = r#"
A_Admin.SetMoney(100000)
A_Admin.SetGuildInfo('Audit Guild','Guild Master',3)
A_Admin.SetTarget('Tabard Designer',20,1,false)
A_Admin.SetTabardVendorScenario(true, false, 134400, 134414, 134414, 134400)
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.GuildTabardVendor)
assert(TabardFrame:IsVisible() and TabardFrameCostFrame:IsShown())
assert(TabardFrameCostMoneyFrame.staticMoney == 100000 and GetTabardCreationCost() == 100000)
assert(TabardFrameEmblemTopLeft:GetTexture() == 134400)
assert(TabardFrameEmblemBottomLeft:GetTexture() == 134414)
TabardFrameCustomization1RightButton:Click()
assert(TabardFrameEmblemTopLeft:GetTexture() == 134414)
assert(TabardFrameEmblemBottomLeft:GetTexture() == 134400)
TabardFrameCustomization1LeftButton:Click()
assert(TabardFrameEmblemTopLeft:GetTexture() == 134400)
assert(TabardFrameEmblemBottomLeft:GetTexture() == 134414)
"#;

#[test]
fn original_repair_all_enables_and_settles_distinct_damage() {
    replay(REPAIR_ALL);
}

const REPAIR_ALL: &str = r#"
A_Admin.ClearBags(); A_Admin.SetMoney(1000000); A_Admin.EquipItem(16,1728)
local prev
for _, current in ipairs({25,80}) do
    A_Admin.SetEquippedItemDurability(16,current,100)
    A_Admin.OpenMerchant(true); A_Admin.AdvanceTime(.6)
    local b=MerchantRepairAllButton
    local cost, canRepair=GetRepairAllCost()
    local money=GetMoney()
    assert(b:IsVisible() and b:IsEnabled() and cost>0 and canRepair)
    assert(not prev or cost<prev); prev=cost
    b:Click(); A_Admin.AdvanceTime(.6)
    assert(GetInventoryItemDurability(16)==100 and GetMoney()==money-cost)
    assert(not b:IsEnabled() and GetRepairAllCost()==0)
    HideUIPanel(MerchantFrame); A_Admin.AdvanceTime(.6)
end
"#;

#[test]
fn original_repair_hammer_repairs_bag_items_without_pickup() {
    replay(REPAIR_ITEM);
}

const REPAIR_ITEM: &str = r#"
A_Admin.SetMoney(1000000); A_Admin.ClearBags()
A_Admin.AddBagItem(0,5,1728,1); A_Admin.AddBagItem(0,6,1728,1)
A_Admin.SetBagItemDurability(0,5,25,100); A_Admin.SetBagItemDurability(0,6,80,100)
A_Admin.OpenMerchant(true); OpenBackpack(); A_Admin.AdvanceTime(.6)
local function button(slot)
    local b=EnumerateFrames()
    while b do
        if b:IsVisible() and b.GetItemLocation and b.GetBagID and b:GetBagID()==0 and b:GetID()==slot then return b end
        b=EnumerateFrames(b)
    end
    error('missing original bag button')
end
local b=MerchantRepairItemButton
assert(b:IsVisible() and b:IsEnabled())
b:Click(); assert(InRepairMode())
local previous
for _, slot in ipairs({5,6}) do
    local money=GetMoney(); local quote=GetRepairAllCost()
    button(slot):Click('LeftButton'); A_Admin.AdvanceTime(.6)
    local cost=money-GetMoney()
    assert(cost>0 and (not previous or cost<previous)); previous=cost
    assert(GetRepairAllCost()==quote-cost)
    assert(C_Container.GetContainerItemDurability(0,slot)==100)
    assert(C_Container.GetContainerItemInfo(0,slot).itemID==1728 and GetCursorInfo()==nil and InRepairMode())
end
b:Click(); assert(not InRepairMode())
button(5):Click('LeftButton'); assert(GetCursorInfo()=='item')
button(5):Click('LeftButton'); assert(GetCursorInfo()==nil)
"#;

#[test]
fn original_raid_drag_moves_and_swaps_members_between_groups() {
    replay(RAID);
}

const RAID: &str = r#"
A_Admin.SetPartySize(3)
A_Admin.SetPartyMember(1,'Brakka',1,20)
A_Admin.SetPartyMember(2,'Jaina',8,20)
A_Admin.SetPartyMember(3,'Elwyn',5,20)
C_PartyInfo.ConvertToRaid(); A_Admin.FireEvent('GROUP_ROSTER_UPDATE')
A_Admin.AdvanceTime(.6); ToggleRaidFrame(); A_Admin.AdvanceTime(.6)
assert(RaidFrame:IsVisible() and UnitIsGroupLeader('player'))
local function member(name)
    for i=1,GetNumGroupMembers() do
        if GetRaidRosterInfo(i)==name then return _G['RaidGroupButton'..i] end
    end
    error('missing raid member '..name)
end
local function drag(source, destination)
    assert(source:IsVisible() and destination:IsVisible())
    source:GetScript('OnDragStart')(source)
    A_Admin.SetMouseOverFrame(destination)
    RaidFrame:GetScript("OnUpdate")(.1)
    assert(TARGET_RAID_SLOT==destination)
    source:GetScript('OnDragStop')(source)
    A_Admin.AdvanceTime(.6)
end
local b,j=member('Brakka'),member('Jaina')
assert(b.subgroup==1 and j.subgroup==1 and not RaidGroup2Slot1.button and not RaidGroup3Slot1.button)
drag(b,RaidGroup2Slot1)
assert(select(3,GetRaidRosterInfo(b:GetID()))==2 and b.subgroup==2 and RaidGroup2Slot1.button==b:GetName())
drag(j,RaidGroup3Slot1)
assert(select(3,GetRaidRosterInfo(j:GetID()))==3 and j.subgroup==3 and RaidGroup3Slot1.button==j:GetName())
drag(b,RaidGroup3Slot1)
assert(b.subgroup==3 and j.subgroup==2 and GetNumGroupMembers()==4)
"#;

#[test]
fn original_equipment_flyout_opens_for_owned_bag_candidates() {
    replay(BAG_CANDIDATES);
}

const BAG_CANDIDATES: &str = r#"
        ToggleCharacter('PaperDollFrame'); A_Admin.AdvanceTime(.9)
        SetModifiedClick('SHOWITEMFLYOUT','SHIFT'); A_Admin.SetShiftKeyDown(true)
        local f = CharacterMainHandSlot
        assert(f:IsVisible())
        for _, case in ipairs({{1,3},{2,4},{4,5},{0,2}}) do
            local bag, slot = unpack(case)
            A_Admin.ClearBags(); A_Admin.UnequipItem(16)
            A_Admin.AddBagItem(bag,slot,1728,1)
            A_Admin.SetInventorySlotCandidates(16,false,{
                {bagID=bag,bagSlot=slot,link=select(2,C_Item.GetItemInfo(1728))}
            },{slotNames={MainHandSlot=16},carriedEnabled=true,carriedCount=4})
            A_Admin.SetMouseOverFrame(f)
            f:GetScript('OnEnter')(f)
            assert(EquipmentFlyoutFrame:IsVisible(), 'owned candidate must open flyout')
            local found = false
            for _, button in ipairs(EquipmentFlyoutFrame.buttons) do
                if button:IsShown() then
                    local d = EquipmentManager_GetLocationData(button.location)
                    if d.bag == bag and d.slot == slot then
                        assert(button.icon:GetTexture() == C_Item.GetItemIconByID(1728))
                        found = true
                    end
                end
            end
            assert(found, 'flyout must show the supplied owned location')
            EquipmentFlyoutFrame:Hide()
        end
    "#;

#[test]
fn original_bag_tooltip_displays_modeled_repair_quote() {
    replay(REPAIR_QUOTE);
}

const REPAIR_QUOTE: &str = r#"
        A_Admin.ClearBags(); for i=1,19 do A_Admin.UnequipItem(i) end
        A_Admin.AddBagItem(0,2,1728,1); A_Admin.SetMoney(1000000)
        A_Admin.SetBagItemDurability(0,2,25,100)
        A_Admin.OpenMerchant(true); OpenBackpack(); A_Admin.AdvanceTime(.9)
        assert(MerchantRepairItemButton:IsVisible() and MerchantRepairItemButton:IsEnabled())
        MerchantRepairItemButton:Click(); assert(InRepairMode())
        local before
        for _, current in ipairs({25,75,100}) do
            A_Admin.SetBagItemDurability(0,2,current,100)
            local cost = GetRepairAllCost()
            assert(not before or cost < before); before = cost
            GameTooltip:SetOwner(UIParent,'ANCHOR_NONE')
            GameTooltip:SetBagItem(0,2)
            local data = GameTooltip:GetPrimaryTooltipData()
            assert(data.id == 1728 and data.repairCost == (cost > 0 and cost or nil), 'wrong individual repair quote')
            local found = false
            for i=1,GameTooltip:NumLines() do
                local line = GameTooltip:GetLeftLine(i)
                if line and line:GetText() == REPAIR_COST then
                    assert(cost > 0)
                    assert(GameTooltip:GetLeftLine(i+1):GetText() == MoneyFormatterUtil.FormatMoney(cost,GameTooltipMoneyFormat))
                    found = true
                end
            end
            assert(found == (cost > 0), 'repair cost line must match damage')
            GameTooltip:Hide()
        end
    "#;
