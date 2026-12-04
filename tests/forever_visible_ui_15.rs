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
