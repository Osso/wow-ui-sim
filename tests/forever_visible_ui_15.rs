#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(env: &WowLuaEnv, script: &str) {
    env.exec("local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100)").unwrap();
    env.exec(script).unwrap();
}

prefork_full_ui_case! {
fn original_guild_news_filters_reopen_with_distinct_choices(env: &WowLuaEnv) {
    replay(env, NEWS);
}
}

const NEWS: &str = r#"
ToggleGuildFrame(); A_Admin.AdvanceTime(.3)
CommunitiesFrame.GuildInfoTab:Click(); A_Admin.AdvanceTime(.3)
local b = CommunitiesFrame.GuildDetailsFrame.News.SetFiltersButton
local f = CommunitiesGuildNewsFiltersFrame
assert(b:IsVisible() and b:IsEnabled())
b:Click(); assert(f:IsVisible())
local a, c = f.EpicItemLooted, f.LegendaryItemLooted
assert(a:IsVisible() and c:IsVisible() and a:GetChecked() and c:GetChecked())
a:Click(); b:Click(); b:Click()
assert(not a:GetChecked() and c:GetChecked())
a:Click(); c:Click(); b:Click(); b:Click()
assert(a:GetChecked() and not c:GetChecked())
A_Admin.SetEncounterGuildNewsEnabled(false); b:Click(); b:Click()
assert(not f.DungeonEncounter:IsShown())
A_Admin.SetEncounterGuildNewsEnabled(true); b:Click(); b:Click()
assert(f.DungeonEncounter:IsShown())
"#;

prefork_full_ui_case! {
fn original_tabard_vendor_opens_and_cycles_supplied_emblems(env: &WowLuaEnv) {
    replay(env, TABARD);
}
}

const TABARD: &str = r#"
A_Admin.SetMoney(100000)
A_Admin.SetGuildInfo('Audit Guild','Guild Master',3)
A_Admin.SetTarget('Tabard Designer',20,1,false)
A_Admin.SetTabardVendorScenario(true, 10000, false, 134400, 134414, 134414, 134400)
A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.GuildTabardVendor)
assert(TabardFrame:IsVisible() and TabardFrameCostFrame:IsShown())
assert(TabardFrameEmblemTopLeft:GetTexture() == 134400)
assert(TabardFrameEmblemBottomLeft:GetTexture() == 134414)
TabardFrameCustomization1RightButton:Click()
assert(TabardFrameEmblemTopLeft:GetTexture() == 134414)
assert(TabardFrameEmblemBottomLeft:GetTexture() == 134400)
TabardFrameCustomization1LeftButton:Click()
assert(TabardFrameEmblemTopLeft:GetTexture() == 134400)
assert(TabardFrameEmblemBottomLeft:GetTexture() == 134414)
"#;

prefork_full_ui_case! {
fn original_repair_all_enables_and_settles_distinct_damage(env: &WowLuaEnv) {
    replay(env, REPAIR_ALL);
}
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

prefork_full_ui_case! {
fn original_repair_hammer_repairs_bag_items_without_pickup(env: &WowLuaEnv) {
    replay(env, REPAIR_ITEM);
}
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
