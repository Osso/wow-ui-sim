#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn replay(script: &str) {
    replay_with_initial_state("", script);
}

fn replay_with_initial_state(initial_state: &str, script: &str) {
    replay_with_setup(|env| env.exec(initial_state).unwrap(), script);
}

fn replay_with_setup(setup: impl FnOnce(&WowLuaEnv), script: &str) {
    let env = WowLuaEnv::new().unwrap();
    setup(&env);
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
A_Admin.ClearBags(); A_Admin.SetMoney(1000000); A_Admin.EquipItem(16,19168)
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
A_Admin.AddBagItem(0,5,19168,1); A_Admin.AddBagItem(0,6,19168,1)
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
    assert(C_Container.GetContainerItemInfo(0,slot).itemID==19168 and GetCursorInfo()==nil and InRepairMode())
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
            A_Admin.AddBagItem(bag,slot,19168,1)
            A_Admin.SetInventorySlotCandidates(16,false,{
                {bagID=bag,bagSlot=slot,link=select(2,C_Item.GetItemInfo(19168))}
            },{slotNames={MainHandSlot=16},carriedEnabled=true,carriedCount=4})
            A_Admin.SetMouseOverFrame(f)
            f:GetScript('OnEnter')(f)
            assert(EquipmentFlyoutFrame:IsVisible(), 'owned candidate must open flyout')
            local found = false
            for _, button in ipairs(EquipmentFlyoutFrame.buttons) do
                if button:IsShown() then
                    local d = EquipmentManager_GetLocationData(button.location)
                    if d.bag == bag and d.slot == slot then
                        assert(button.icon:GetTexture() == C_Item.GetItemIconByID(19168))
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
        A_Admin.AddBagItem(0,2,19168,1); A_Admin.SetMoney(1000000)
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
            assert(data.id == 19168 and data.repairCost == (cost > 0 and cost or nil), 'wrong individual repair quote')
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

const TRANSFER_HELPERS: &str = r#"
local function tick() A_Admin.AdvanceTime(.9) end
local function find(pred)
    local f=EnumerateFrames()
    while f do
        if f:IsVisible() and pred(f) then return f end
        f=EnumerateFrames(f)
    end
    error('missing original control')
end
local function bag(slot)
    return find(function(f) return f.GetBagID and f:GetBagID()==0 and f:GetID()==slot and f:GetScript('OnClick') end)
end
local function icon(f) return (f.icon or f.Icon or f:GetNormalTexture()):GetTexture() end
local function click(f) f:Click('LeftButton'); tick() end
"#;

#[test]
fn original_backpack_move_refreshes_both_slots() {
    replay(&format!(
        "{TRANSFER_HELPERS}{}",
        r#"
        for _, v in ipairs({{19168,1},{2840,8}}) do
            CloseBackpack(); A_Admin.ClearBags(); A_Admin.AddBagItem(0,2,v[1],v[2])
            OpenBackpack(); tick()
            local a,b=bag(2),bag(3)
            local occupied,empty=icon(a),icon(b)
            assert(occupied~=empty)
            click(a); click(b)
            local dest=C_Container.GetContainerItemInfo(0,3)
            assert(not C_Container.GetContainerItemInfo(0,2) and dest.itemID==v[1] and dest.stackCount==v[2] and not CursorHasItem())
            assert(icon(a)==empty and icon(b)==occupied,'backpack did not repaint')
        end
    "#
    ));
}

#[test]
fn original_backpack_merges_partial_stacks() {
    replay(&format!(
        "{TRANSFER_HELPERS}{}",
        r#"
        for _, v in ipairs({{8,5},{12,7}}) do
            CloseBackpack(); A_Admin.ClearBags(); A_Admin.AddBagItem(0,2,2840,v[1]); A_Admin.AddBagItem(0,3,2840,v[2])
            OpenBackpack(); tick()
            local a,b=bag(2),bag(3)
            click(a); assert(CursorHasItem()); click(b)
            local sum=v[1]+v[2]
            assert(not CursorHasItem() and C_Container.GetContainerItemInfo(0,3).stackCount==sum,'partial stacks failed to merge')
            assert(tonumber(b.Count:GetText())==sum)
        end
    "#
    ));
}

#[test]
fn original_merchant_buys_into_partial_stack_when_bags_are_full() {
    replay(&format!(
        "{TRANSFER_HELPERS}{}",
        include_str!("fixtures/forever_fix_42/merchant.lua")
    ));
}

#[test]
fn original_backpack_shows_supplied_item_cooldowns() {
    replay(&format!(
        "{TRANSFER_HELPERS}{}",
        include_str!("fixtures/forever_fix_42/cooldown.lua")
    ));
}

#[test]
fn original_inbox_hover_omits_attachment_heading_without_items() {
    replay(include_str!("fixtures/forever_fix_42/empty_mail.lua"));
}

#[test]
fn original_inbox_envelope_shows_first_attachment_stack_count() {
    replay(include_str!("fixtures/forever_fix_42/mail_count.lua"));
}

#[cfg(feature = "client-wowforever")]
fn replay_fix_44(inputs: &str, script: &str) {
    replay(&format!("{TRANSFER_HELPERS}{inputs}\n{script}"));
}

#[cfg(feature = "client-wowforever")]
fn toy_expiry(item: u32, seconds: u32) {
    let inputs = format!("local item, seconds = {item}, {seconds}");
    let script = include_str!("fixtures/forever_fix_44/toy.lua");
    replay_with_setup(
        crate::common::collection_rows::supply_toys,
        &format!("{TRANSFER_HELPERS}{inputs}\n{script}"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_toy_box_omits_expired_reflector_cooldown() {
    toy_expiry(18639, 11);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_toy_box_omits_expired_enlarger_cooldown() {
    toy_expiry(18660, 17);
}

#[cfg(feature = "client-wowforever")]
fn item_action_cooldown(item: u32, seconds: u32) {
    replay_fix_44(
        &format!("local item, seconds = {item}, {seconds}"),
        include_str!("fixtures/forever_fix_44/item_action.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_action_button_shows_hearthstone_cooldown() {
    item_action_cooldown(6948, 31);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_action_button_shows_water_cooldown() {
    item_action_cooldown(159, 47);
}

#[cfg(feature = "client-wowforever")]
fn group_loot_end(roll: u32) {
    replay_fix_44(
        &format!("local ending = {roll}"),
        include_str!("fixtures/forever_fix_44/group_loot.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_group_loot_removes_ended_sword_roll() {
    group_loot_end(77);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_group_loot_removes_ended_copper_roll() {
    group_loot_end(78);
}

#[cfg(feature = "client-wowforever")]
fn guild_bank_withdrawals(limit: i64, request: i64) {
    replay_fix_44(
        &format!("local limit, request = {limit}, {request}"),
        include_str!("fixtures/forever_fix_44/guild_bank.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_guild_bank_rejects_second_three_gold_withdrawal() {
    guild_bank_withdrawals(50_000, 30_000);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_guild_bank_rejects_second_four_gold_withdrawal() {
    guild_bank_withdrawals(50_000, 40_000);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_guild_bank_preserves_unlimited_withdrawals() {
    guild_bank_withdrawals(-1, 40_000);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_guild_bank_disallows_withdrawal_without_permission() {
    guild_bank_withdrawals(0, 30_000);
}

const JOURNAL_HELPERS: &str = r#"
local function mount(name,id)
    local box=MountJournal.ScrollBox
    local function matches(data) return data.mountID==id end
    box:ScrollToElementDataByPredicate(matches); tick()
    local row=assert(box:FindFrameByPredicate(function(_,data) return matches(data) end),name..' mount row')
    assert(row:IsVisible() and row.name:GetText()==name, name..' wrong mount row')
    click(row); assert(MountJournal.selectedMountID==id, name..' not selected')
end
"#;

/// The Lua locals of the seeded mount and companion that are not collected.
fn uncollected_rows() -> &'static str {
    if cfg!(feature = "client-wowforever") {
        "local MOUNT, MOUNT_NAME, PET, PET_NAME = \
         69, \"Rivendare's Deathcharger\", 757, 'Tiny Green Dragon'\n"
    } else {
        "local MOUNT, MOUNT_NAME, PET, PET_NAME = \
         1039, 'Mighty Caravan Brutosaur', 3247, 'Pocopoc'\n"
    }
}

#[test]
fn boolean_mount_collection_changes_original_button() {
    replay(&format!(
        "{}{TRANSFER_HELPERS}{JOURNAL_HELPERS}{}",
        uncollected_rows(),
        r#"
        A_Admin.SetMountCollected(6,false); A_Admin.SetMountCollected(MOUNT,true)
        C_MountJournal.SetCollectedFilterSetting(1,true)
        C_MountJournal.SetCollectedFilterSetting(2,true)
        C_MountJournal.SetCollectedFilterSetting(3,true)
        ToggleCollectionsJournal(1); tick()
        for _,v in ipairs({{'Brown Horse',6,false},{MOUNT_NAME,MOUNT,true}}) do
            mount(v[1],v[2]); assert(not not MountJournal.MountButton:IsEnabled()==v[3],v[1]..' wrong mount button ownership')
            assert(select(11,C_MountJournal.GetMountInfoByID(v[2]))==v[3])
        end
    "#
    ));
}

#[test]
fn boolean_pet_collection_changes_original_button() {
    replay(&format!(
        "{}{TRANSFER_HELPERS}{}",
        uncollected_rows(),
        r#"
        A_Admin.SetPetCollected(39,false); A_Admin.SetPetCollected(PET,true)
        ToggleCollectionsJournal(2); tick()
        for _,v in ipairs({{'Mechanical Squirrel',39,false},{PET_NAME,PET,true}}) do
            PetJournal.searchBox:SetText(v[1]); tick()
            local row=find(function(f) return f.speciesID==v[2] and f.dragButton and f.dragButton:IsVisible() end)
            click(row); assert(not not row.owned==v[3],v[1]..' wrong pet row ownership')
            assert(not not PetJournal.SummonButton:IsEnabled()==v[3],v[1]..' wrong pet summon enablement')
        end
    "#
    ));
}

#[test]
fn original_mount_button_tooltip_has_no_spurious_error_line() {
    replay(&format!(
        "{TRANSFER_HELPERS}{JOURNAL_HELPERS}{}",
        r#"
        ToggleCollectionsJournal(1); tick()
        for _,v in ipairs({{'Brown Horse',6},{'Swift Palomino',91}}) do
            mount(v[1],v[2]); local b=MountJournal.MountButton; assert(b:IsEnabled(),v[1]..' mount button disabled')
            GameTooltip:Hide(); GameTooltip:ClearLines(); A_Admin.SetMouseOverFrame(b)
            b:GetScript('OnEnter')(b,true); tick()
            assert(GameTooltip:IsVisible() and GameTooltip:NumLines()==2,'spurious mount tooltip error line')
            local usable,reason=C_MountJournal.GetMountUsabilityByID(v[2],true)
            assert(usable==true and reason==nil and select('#',C_MountJournal.GetMountUsabilityByID(v[2],true))==2)
            GameTooltip:Hide()
        end
        for _,id in ipairs({6,91}) do
            A_Admin.SetMountCollected(id,false)
            assert(C_MountJournal.GetMountUsabilityByID(id,true)==false)
        end
    "#
    ));
}

#[test]
fn boolean_toy_collection_changes_original_icon() {
    let script = format!(
        "{TRANSFER_HELPERS}{}",
        r#"
        A_Admin.SetToyCollected(18639,false); A_Admin.SetToyCollected(10645,true)
        C_ToyBoxInfo.ClearFanfare(10645)
        ToggleCollectionsJournal(3); tick()
        for _,v in ipairs({{18639,false},{10645,true}}) do
            ToyBox.searchBox:SetText(C_Item.GetItemNameByID(v[1])); tick()
            local button=find(function(f) return f.itemID==v[1] and f:GetParent()==ToyBox.iconsFrame end)
            assert(button.iconTexture:IsShown()==v[2] and button.iconTextureUncollected:IsShown()~=v[2], 'wrong toy ownership icon '..v[1])
        end
    "#
    );
    replay_with_setup(crate::common::collection_rows::supply_toys, &script);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_merchant_currency_hover_uses_forever_catalog() {
    replay(MERCHANT_CURRENCY_HOVER);
}

#[cfg(feature = "client-wowforever")]
const MERCHANT_CURRENCY_HOVER: &str = r#"
for _, row in ipairs({{515,456},{1792,123},{3473,6},{3498,2}}) do
    local id, quantity = unpack(row)
    A_Admin.SetCurrencyQuantityObservation(string.format('{"currencyId":%d,"quantity":%d,"maxQuantity":1000,"quantityEarnedThisWeek":0,"maxWeeklyQuantity":0,"totalEarned":0,"useTotalEarnedForMaxQty":false}', id, quantity))
    A_Admin.SetMerchantCurrencies('['..id..']')
    A_Admin.OpenMerchant(false); A_Admin.AdvanceTime(.9)
    local f = MerchantToken1
    assert(f:IsVisible() and f.currencyID == id)
    GameTooltip:Hide(); GameTooltip:ClearHandlerInfo(); GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(f); f:GetScript('OnEnter')(f)
    A_Admin.AdvanceTime(.3)
    local data=GameTooltip:GetPrimaryTooltipData()
    local info=C_CurrencyInfo.GetCurrencyInfo(id)
    assert(info.quantity == quantity)
    assert(GameTooltip:IsVisible() and GameTooltip:NumLines()>0, 'blank footer tooltip for '..id)
    assert(GameTooltip:GetLeftLine(1):GetText() == info.name, 'footer title for '..id)
    assert(data.id == id and data.type == Enum.TooltipDataType.Currency, 'currency identity for '..id)
    assert(data.lines[2] and data.lines[2].leftText == info.description, 'missing secondary text for '..id)
    assert(data.quantity ~= quantity, 'footer balance leaked into omitted tooltip amount')
    HideUIPanel(MerchantFrame)
end
for _, id in ipairs({390,1602,2245}) do
    local data=C_TooltipInfo.GetCurrencyByID(id)
    assert(not data or (not data.id and #data.lines==0), "absent Forever currency resolved")
end
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn original_repair_all_clears_broken_equipment_warning() {
    replay(REPAIR_ALL_ALERT);
}

#[cfg(feature = "client-wowforever")]
const REPAIR_ALL_ALERT: &str = r#"
A_Admin.ClearBags(); A_Admin.SetMoney(1000000)
for _, case in ipairs({{16,19168,9,DurabilityWeapon}, {1,12640,1,DurabilityHead}}) do
    local slot, item, alertIndex, icon = unpack(case)
    A_Admin.EquipItem(slot,item); A_Admin.SetEquippedItemDurability(slot,0,100)
    A_Admin.OpenMerchant(true); A_Admin.AdvanceTime(.9)
    assert(DurabilityFrame:IsVisible() and DurabilityFrame.anyItemBroken and icon:IsVisible())
    assert(GetInventoryAlertStatus(alertIndex)==2)
    A_Admin.SetMouseOverFrame(DurabilityFrame)
    DurabilityFrame:GetScript('OnEnter')(DurabilityFrame)
    assert(GameTooltip:IsVisible() and GameTooltip:NumLines()>1)
    local money, cost=GetMoney(), GetRepairAllCost()
    assert(cost>0 and MerchantRepairAllButton:IsEnabled())
    MerchantRepairAllButton:Click(); A_Admin.AdvanceTime(.9)
    assert(GetInventoryItemDurability(slot)==100 and GetMoney()==money-cost)
    assert(GetRepairAllCost()==0)
    assert(not DurabilityFrame:IsVisible() and not DurabilityFrame.anyItemBroken, 'stale broken warning')
    assert(select('#',GetInventoryAlertStatus(alertIndex))==1 and GetInventoryAlertStatus(alertIndex)==0,
           'restored slot must return one numeric zero: '..alertIndex)
    HideUIPanel(MerchantFrame)
end
"#;

#[cfg(feature = "client-wowforever")]
const REPAIR_SLOT_DURABILITY: &str = r#"
A_Admin.ClearBags(); A_Admin.SetMoney(1000000)
A_Admin.OpenMerchant(true); ToggleCharacter('PaperDollFrame'); A_Admin.AdvanceTime(.9)
MerchantRepairItemButton:Click(); assert(InRepairMode())
for _, case in ipairs({{16,19168,CharacterMainHandSlot}, {1,12640,CharacterHeadSlot}}) do
    local slot, item, button = unpack(case)
    A_Admin.EquipItem(slot,item); A_Admin.SetEquippedItemDurability(slot,0,100)
    local current, maximum = GetInventoryItemDurability(slot)
    assert(select('#',GetInventoryItemDurability(slot))==2 and current==0 and maximum==100)
    assert(PaperDollFrame:GetFirstRepairableItem()==button, 'broken item not selected: '..slot)
    A_Admin.UnequipItem(slot)
    assert(PaperDollFrame:GetFirstRepairableItem()==nil, 'empty item selected: '..slot)
    assert(select('#',GetInventoryItemDurability(slot))==0, 'empty slot returned a value: '..slot)
end
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn original_paper_doll_repair_distinguishes_broken_and_empty_slots() {
    replay(REPAIR_SLOT_DURABILITY);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_repair_hammer_repairs_equipped_items_without_pickup() {
    replay(REPAIR_EQUIPPED);
}

#[cfg(feature = "client-wowforever")]
const REPAIR_EQUIPPED: &str = r#"
A_Admin.ClearBags(); A_Admin.SetMoney(1000000)
A_Admin.EquipItem(16,19168); A_Admin.SetEquippedItemDurability(16,0,100)
A_Admin.OpenMerchant(true); ToggleCharacter('PaperDollFrame'); A_Admin.AdvanceTime(.9)
local f,b=CharacterMainHandSlot,MerchantRepairItemButton
assert(f:IsVisible() and b:IsVisible() and b:IsEnabled())
b:Click(); assert(InRepairMode())
local previous
for _, item in ipairs({19168,7005}) do
    A_Admin.EquipItem(16,item); A_Admin.SetEquippedItemDurability(16,0,100)
    local money,cost=GetMoney(),GetRepairAllCost()
    assert(cost>0 and (not previous or cost~=previous)); previous=cost
    f:Click('LeftButton'); A_Admin.AdvanceTime(.9)
    assert(GetInventoryItemID('player',16)==item, 'repair cursor picked up equipment')
    assert(GetInventoryItemDurability(16)==100 and GetMoney()==money-cost)
    assert(GetRepairAllCost()==0 and GetCursorInfo()==nil and InRepairMode())
end
b:Click(); assert(not InRepairMode())
f:Click('LeftButton'); assert(GetCursorInfo()=='item')
f:Click('LeftButton'); assert(GetCursorInfo()==nil and GetInventoryItemID('player',16)==7005)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn original_stance_cooldown_reads_resolved_spell_timer() {
    // The audit used the runtime startup (not the bare environment fixture).
    // CLI also initializes the action-bar presentation dependencies.
    let output = stance_process::output(
        90,
        std::process::Command::new(env!("CARGO_BIN_EXE_wow-sim")).args([
            "--no-addons",
            "--no-saved-vars",
            "--class",
            "Druid",
            "--exec-lua",
            STANCE_COOLDOWN,
            "lua-errors",
        ]),
    )
    .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success() && stdout.contains("STANCE_COOLDOWN_DONE"),
        "{stdout}\n{stderr}"
    );
}

#[cfg(feature = "client-wowforever")]
#[path = "common/bounded_process.rs"]
mod stance_process;

#[cfg(feature = "client-wowforever")]
const STANCE_COOLDOWN: &str = r#"
local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end
A_Admin.SetManualClock(100); A_Admin.AdvanceTime(1)
StanceBar:Update()
for _, row in ipairs({{5487,133,23},{768,172,41}}) do
    local id, override, duration=unpack(row)
    local button
    for i,f in ipairs(StanceBar.actionButtons) do
        if select(4,GetShapeshiftFormInfo(i))==id then button=f end
    end
    assert(button and button:IsVisible(), "missing visible form button "..id.." forms="..GetNumShapeshiftForms())
    A_Admin.SetSpellOverrideObservation(id,0,true,0,override)
    A_Admin.SetSpellCooldown(id,4)
    A_Admin.SetSpellCooldown(override,duration)
    local start=C_Spell.GetSpellCooldown(override).startTime
    local actualStart, actualDuration=button.cooldown:GetCooldownTimes()
    assert(button.cooldown:IsVisible() and actualDuration==duration*1000, 'stance timer did not refresh')
    assert(math.abs(actualStart-start*1000)<=1, "stance start time differs from resolved spell")
    A_Admin.AdvanceTime(duration+1)
    A_Admin.FireEvent('UPDATE_SHAPESHIFT_COOLDOWN')
    assert(not button.cooldown:IsShown(), 'expired stance cooldown still shown')
end
print('STANCE_COOLDOWN_DONE')
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn original_pet_list_species_only_rows_have_no_owned_id() {
    replay(PET_SPECIES_ROWS);
}

#[cfg(feature = "client-wowforever")]
const PET_SPECIES_ROWS: &str = r#"
SetCVar('onlyShowCollectedItemsInJournal','0')
ToggleCollectionsJournal(2); A_Admin.AdvanceTime(.6)
assert(PetJournal:IsVisible())
for _, species in ipairs({39,68}) do
    A_Admin.UncollectPet(species); PetJournal_UpdatePetList()
    local function row()
        return PetJournal.ScrollBox:GetDataProvider():FindElementDataByPredicate(function(data) return data.speciesID==species end)
    end
    assert(row() and row().petID==nil, 'species-only row retained owned ID')
    A_Admin.CollectPet(species); PetJournal_UpdatePetList()
    assert(row() and row().petID~=nil, 'owned row missing ID')
end
"#;

#[cfg(feature = "client-wowforever")]
const MOUNT_FILTER_MENU: &str = r#"
    local function tick() for i=1,3 do A_Admin.AdvanceTime(.3) end end
    SetCVar('onlyShowCollectedItemsInJournal', '0')
    C_MountJournal.SetDefaultFilters()
    ToggleCollectionsJournal(1); tick()
    assert(MountJournal:IsVisible())
    local dropdown=MountJournal.FilterDropdown
    local function menuRow(menu,label)
        for _,child in ipairs({menu:GetChildren()}) do
            if child.fontString and child.fontString:GetText()==label then return child end
        end
    end
    local function toggle(label, source)
        dropdown:GenerateMenu(); dropdown:OpenMenu()
        local menu=assert(Menu.GetManager():GetOpenMenu())
        local button
        if source then
            local submenu=assert(menuRow(menu,SOURCES))
            A_Admin.SetMouseOverFrame(submenu)
            if submenu:GetScript('OnMouseDown') then submenu:GetScript('OnMouseDown')(submenu,'LeftButton') end
            submenu:GetScript('OnEnter')(submenu); tick()
            local child=EnumerateFrames()
            while child do
                if child:IsVisible() and child.fontString and child:IsObjectType('Button') and child.fontString:GetText()==label then
                    button=child; break
                end
                child=EnumerateFrames(child)
            end
        else button=menuRow(menu,label) end
        assert(button and button:IsVisible(), 'missing '..label)
        button:Click(); tick(); dropdown:CloseMenu(); tick()
    end
    local function rows(expected)
        local actual={}
        for _,row in ipairs(MountJournal.ScrollBox:GetDataProvider():GetCollection()) do actual[#actual+1]=row.mountID end
        assert(table.concat(actual,',') == expected, 'mount rows: '..table.concat(actual,','))
    end
    local all='6,91,107,9,11,18,21,71,125,69'
    rows(all)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn original_mount_ownership_menu_filters_rows() {
    replay(&format!(
        "{MOUNT_FILTER_MENU}{}",
        r#"
        toggle(COLLECTED); assert(not MountJournal_GetCollectedFilter(), 'collected checkbox unchanged'); rows('69')
        toggle(COLLECTED); rows(all)
        toggle(NOT_COLLECTED); assert(not MountJournal_GetNotCollectedFilter(), 'not-collected checkbox unchanged'); rows('6,91,107,9,11,18,21,71,125')
        C_MountJournal.SetDefaultFilters(); tick(); rows(all)
        SetCVar('onlyShowCollectedItemsInJournal','1'); C_MountJournal.SetDefaultFilters(); tick()
        assert(MountJournal_GetCollectedFilter() and not MountJournal_GetNotCollectedFilter() and not MountJournal_GetUnusableFilter())
        rows('6,91,107,9,11,18,21,71,125')
        SetCVar('onlyShowCollectedItemsInJournal','0'); C_MountJournal.SetDefaultFilters(); tick(); rows(all)
    "#
    ));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_mount_type_menu_filters_rows() {
    replay(&format!(
        "{MOUNT_FILTER_MENU}{}",
        r#"
        toggle(MOUNT_JOURNAL_FILTER_GROUND); assert(not C_MountJournal.IsTypeChecked(1)); rows('')
        toggle(MOUNT_JOURNAL_FILTER_GROUND); rows(all)
        toggle(MOUNT_JOURNAL_FILTER_FLYING); assert(not C_MountJournal.IsTypeChecked(2)); rows(all)
        C_MountJournal.SetDefaultFilters(); tick(); rows(all)
    "#
    ));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_mount_source_menu_filters_rows() {
    replay(&format!(
        "{MOUNT_FILTER_MENU}{}",
        r#"
        toggle(BATTLE_PET_SOURCE_3,true); assert(not C_MountJournal.IsSourceChecked(3)); rows('6,91,107,11,18,21,71,125,69')
        toggle(BATTLE_PET_SOURCE_3,true); rows(all)
        toggle(BATTLE_PET_SOURCE_9,true); assert(not C_MountJournal.IsSourceChecked(9)); rows('6,91,107,9,11,18,21,71,69')
        toggle(MOUNT_JOURNAL_FILTER_GROUND); rows('')
        C_MountJournal.SetDefaultFilters(); tick(); rows(all)
    "#
    ));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_totem_icon_and_hover_share_remaining_time() {
    replay(TOTEM_REMAINING_TIME);
}

#[cfg(feature = "client-wowforever")]
const TOTEM_REMAINING_TIME: &str = r#"
        A_Admin.SetPlayerClass(7)
        for _, sample in ipairs({{1,'Searing Totem',40,2,135825,3599,18,16},{2,'Earthbind Totem',30,.5,136102,2484,50,44},{1,'Searing Totem',40,1,135825,3599,35,32}}) do
            local startTime=GetTime()
            local slot,name,duration,rate,icon,spell=unpack(sample)
            A_Admin.SetTotem(slot,{name=name,startTime=startTime,duration=duration,modRate=rate,icon=icon,spellID=spell,cannotDismiss=false})
            A_Admin.AdvanceTime(5)
            local button
            for frame in TotemFrame.totemPool:EnumerateActive() do if frame.slot==slot then button=frame end end
            assert(button and button:IsVisible(), 'missing totem button')
            local start, length=button.Icon.Cooldown:GetCooldownTimes()
            assert(start==startTime*1000 and length==duration*1000, 'cooldown must use raw times')
            A_Admin.SetMouseOverFrame(button); button:GetScript('OnEnter')(button)
            local function check(seconds)
                assert(button.Duration:GetText()==seconds..' s', 'icon remaining: '..tostring(button.Duration:GetText()))
                local found=false
                for i=1,GameTooltip:NumLines() do
                    local line=GameTooltip:GetLeftLine(i)
                    if line and line:GetText()==SPELL_TIME_REMAINING_SEC:format(seconds):gsub('|4(.-):(.-);', seconds == 1 and '%1' or '%2') then found=true end
                end
                assert(found,'tooltip missing remaining duration')
            end
            check(sample[7]); A_Admin.AdvanceTime(3); check(sample[8])
            A_Admin.AdvanceTime(duration-8); assert(not GetTotemInfo(slot), 'expired totem retained')
            GameTooltip:Hide()
        end
    "#;

#[cfg(feature = "client-wowforever")]
fn replay_fix_50(inputs: &str, script: &str) {
    replay(&format!("{inputs}\n{script}"));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_watched_bar_switches_to_stormwind() {
    replay_fix_50(
        "local selected = 2",
        include_str!("fixtures/forever_fix_50/reputation.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_watched_bar_switches_to_ironforge() {
    replay_fix_50(
        "local selected = 1",
        include_str!("fixtures/forever_fix_50/reputation.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_group_loot_expires_sword_on_deadline() {
    replay_fix_50(
        "local ending = 77",
        include_str!("fixtures/forever_fix_50/loot.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_group_loot_expires_copper_on_deadline() {
    replay_fix_50(
        "local ending = 78",
        include_str!("fixtures/forever_fix_50/loot.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_party1_portrait_follows_connection() {
    replay_fix_50(
        "local member = 1",
        include_str!("fixtures/forever_fix_50/party.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_party2_portrait_follows_connection() {
    replay_fix_50(
        "local member = 2",
        include_str!("fixtures/forever_fix_50/party.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_recap_melee_75_shows_spell_hover() {
    replay_fix_50(
        "local recap, health, damage = 102, 5, 75",
        include_str!("fixtures/forever_fix_50/recap.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_recap_melee_121_shows_spell_hover() {
    replay_fix_50(
        "local recap, health, damage = 103, 37, 121",
        include_str!("fixtures/forever_fix_50/recap.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_searing_hover_requires_totem_spell() {
    replay_fix_50(
        "local slot = 1",
        include_str!("fixtures/forever_fix_50/totem.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_earthbind_hover_requires_totem_spell() {
    replay_fix_50(
        "local slot = 2",
        include_str!("fixtures/forever_fix_50/totem.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_searing_swipe_and_duration_use_distinct_rates() {
    replay_fix_50(
        "local slot, checkDuration = 1, true",
        include_str!("fixtures/forever_fix_50/totem.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_earthbind_swipe_and_duration_use_distinct_rates() {
    replay_fix_50(
        "local slot, checkDuration = 2, true",
        include_str!("fixtures/forever_fix_50/totem.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_pet_drag_swaps_growl_onto_claw() {
    replay_fix_50(
        "local source, destination, firstID, secondID = 1, 3, 2649, 16827",
        include_str!("fixtures/forever_fix_51/pet_drag.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_pet_drag_swaps_claw_onto_growl() {
    replay_fix_50(
        "local source, destination, firstID, secondID = 2, 4, 16827, 2649",
        include_str!("fixtures/forever_fix_51/pet_drag.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
fn replay_pet_drag_control(action: &str) {
    let fixture = include_str!("fixtures/forever_fix_51/pet_drag_controls.lua");
    replay(&format!("{fixture}\n{action}\nassertUnchanged()"));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_pet_drag_requires_modifier_when_locked() {
    replay_pet_drag_control("assertLockedDrag()");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_pet_release_does_not_pick_up_an_action_from_empty_cursor() {
    replay_pet_drag_control("assertEmptyRelease()");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_pet_release_preserves_a_spell_cursor() {
    replay_pet_drag_control("assertNonPetRelease()");
}

#[cfg(feature = "client-wowforever")]
const POSSESS_INPUTS: &str = r#"
local frost = {116, [[Interface\Icons\Spell_Frost_FrostBolt02]], 135846, 'Frostbolt'}
local fire = {133, [[Interface\Icons\Spell_Fire_FlameBolt]], 135812, 'Fireball'}
"#;

#[cfg(feature = "client-wowforever")]
fn hover_possess_in_order(inputs: &str) {
    let fixture = include_str!("fixtures/forever_fix_51/possess.lua");
    replay(&format!("{POSSESS_INPUTS}\n{inputs}\n{fixture}"));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_possess_hover_replaces_frostbolt_with_fireball() {
    hover_possess_in_order("local inputs = {frost, fire}");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_possess_hover_replaces_fireball_with_frostbolt() {
    hover_possess_in_order("local inputs = {fire, frost}");
}

#[cfg(feature = "client-wowforever")]
fn replay_visible_level_change(before: u32, after: u32) {
    let fixture = include_str!("fixtures/forever_fix_51/level.lua");
    replay_with_initial_state(
        &format!("A_Admin.SetPlayerLevel({before})"),
        &format!("local before, after = {before}, {after}\n{fixture}"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_level_labels_refresh_from_17_to_18() {
    replay_visible_level_change(17, 18);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_level_labels_refresh_from_29_to_30() {
    replay_visible_level_change(29, 30);
}

#[cfg(feature = "client-wowforever")]
fn replay_portrait_rest_change(before: bool) {
    let fixture = include_str!("fixtures/forever_fix_51/rest.lua");
    replay_with_initial_state(
        &format!("A_Admin.SetResting({before})"),
        &format!("local before = {before}\n{fixture}"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_portrait_starts_rest_loop_when_entering_rest() {
    replay_portrait_rest_change(false);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_portrait_stops_rest_loop_when_leaving_rest() {
    replay_portrait_rest_change(true);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_portrait_keeps_combat_precedence_during_rest() {
    replay(include_str!("fixtures/forever_fix_51/rest_combat.lua"));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_journal_names_default_forever_pet_species() {
    let tick = "local function tick() A_Admin.AdvanceTime(.4) end";
    let pet = include_str!("fixtures/ui_fix_65/pet.lua");
    let species = include_str!("fixtures/ui_fix_65/species.lua");
    replay(&format!("{tick}\n{pet}\n{species}"));
}

#[cfg(feature = "client-wowforever")]
fn replay_pet_command(slot: usize, command: [&str; 4], active: bool) {
    let [name, texture, title, body] = command;
    let fixture = include_str!("fixtures/forever_fix_51/pet_command.lua");
    let inputs = format!(
        "local slot, nameKey, textureKey, title, body, expectedActive = {slot}, {name:?}, {texture:?}, {title:?}, {body:?}, {active}"
    );
    replay_with_setup(
        |env| {
            // `PetActionBar.lua:69` shows the bar only for a pet.
            env.exec(
                "A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 10, healthMax = 100 })",
            )
            .unwrap();
            env.state().borrow_mut().pet_actions[slot - 1] =
                wow_ui_sim::lua_api::state::PetActionSlot {
                    has_action: true,
                    name: Some(name.into()),
                    texture: Some(texture.into()),
                    is_token: true,
                    is_active: active,
                    ..Default::default()
                };
        },
        &format!("{inputs}\n{fixture}"),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_pet_follow_command_shows_localized_tooltip() {
    replay_pet_command(
        1,
        [
            "PET_ACTION_FOLLOW",
            "PET_FOLLOW_TEXTURE",
            "Follow",
            "Orders your pet to follow you.",
        ],
        true,
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_pet_stay_command_shows_localized_tooltip() {
    replay_pet_command(
        2,
        [
            "PET_ACTION_WAIT",
            "PET_WAIT_TEXTURE",
            "Stay",
            "Orders your pet to stay at its current location.",
        ],
        false,
    );
}

#[cfg(feature = "client-wowforever")]
fn replay_pet_cursor(slot: usize, spell_id: u32, action_word: u32) {
    let setup = |env: &WowLuaEnv| {
        env.exec("A_Admin.SetPet({ icon = 'icon', name = 'Wolf', level = 10, healthMax = 100 })")
            .unwrap();
        env.exec(&format!("local spell = C_Spell.GetSpellInfo({spell_id}); A_Admin.SetPetActionSlot({slot}, spell.name, tostring(spell.iconID), {spell_id})")).unwrap();
        env.state().borrow_mut().pet_actions[slot - 1].packed_action = action_word;
    };
    let fixture = include_str!("fixtures/forever_fix_51/pet_cursor.lua");
    replay_with_setup(
        setup,
        &format!(
            "local slot, actionID = {slot}, {}\n{fixture}",
            action_word & 0x00ff_ffff
        ),
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_growl_drag_publishes_four_pet_cursor_values() {
    replay_pet_cursor(1, 2649, 0x0100_0a59);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_claw_drag_publishes_four_pet_cursor_values() {
    replay_pet_cursor(2, 16827, 0xc100_41bb);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn original_stance_bar_keeps_refreshing_after_a_level_change() {
    replay_with_initial_state(
        "A_Admin.SetPlayerLevel(29); A_Admin.SetPlayerClass(1)",
        include_str!("fixtures/forever_fix_51/level_stance.lua"),
    );
}

#[cfg(feature = "client-wowforever")]
mod resource_notifications {
    use super::replay_with_initial_state;

    fn check_bar(setup: &str, apply: &str, current: i32, maximum: i32) {
        replay_with_initial_state(
            "A_Admin.SetPlayerClass(8)",
            &format!(
                r#"
            {setup}
            A_Admin.AdvanceTime(.3)
            assert(bar:IsVisible())
            local _, initialMax = bar:GetMinMaxValues()
            assert(initialMax ~= {maximum}, 'initial range must differ')
            {apply}
            A_Admin.AdvanceTime(.6)
            assert(bar:IsVisible())
            local minimum, maximum = bar:GetMinMaxValues()
            assert(minimum == 0 and maximum == {maximum}, 'stale maximum: '..maximum)
            assert(bar:GetValue() == {current}, 'wrong current value')
        "#
            ),
        );
    }

    fn focus_health(current: i32, maximum: i32) {
        check_bar(
            "A_Admin.SetFocus('Audit Observer',20,8,false); local bar = FocusFrame.healthbar",
            &format!("A_Admin.SetFocusHealth({current},{maximum})"),
            current,
            maximum,
        );
    }

    fn target_mana(current: i32, maximum: i32) {
        check_bar(
            "A_Admin.SetTarget('Audit Caster',20,8,false); local bar = TargetFrame.manabar",
            &format!("A_Admin.SetTargetPower({current},{maximum},0)"),
            current,
            maximum,
        );
    }

    #[test]
    fn focus_mana_range_and_polling() {
        replay_with_initial_state(
            "A_Admin.SetPlayerClass(8)",
            include_str!("fixtures/keep_models_76/focus.lua"),
        );
    }

    fn player_mana(current: i32, maximum: i32) {
        check_bar(
            "local bar = PlayerFrame_GetManaBar()",
            &format!("A_Admin.SetPlayerPower({current},{maximum},0)"),
            current,
            maximum,
        );
    }

    fn combo_points(count: i32) {
        replay_with_initial_state(
            "A_Admin.SetPlayerClass(4); SetCVar('comboPointLocation','1')",
            &format!(
                r#"
            A_Admin.SetTarget('Audit Training Dummy',20,1,true)
            A_Admin.AdvanceTime(.3)
            assert(not ComboFrame:IsVisible())
            assert(GetComboPoints('player','target') == 0)
            A_Admin.SetPlayerPower({count},5,4)
            A_Admin.AdvanceTime(.6)
            assert(GetComboPoints('player','target') == {count})
            assert(ComboFrame:IsVisible(), 'combo frame remains hidden')
            local filled = 0
            for _, point in ipairs(ComboFrame.ComboPoints) do
                if point:IsVisible() and point.isFull then filled = filled + 1 end
            end
            assert(filled == {count}, 'wrong displayed combo count: '..filled)
        "#
            ),
        );
    }

    #[test]
    fn focus_health_27() {
        focus_health(27, 100);
    }
    #[test]
    fn focus_health_63() {
        focus_health(63, 200);
    }
    #[test]
    fn target_mana_27() {
        target_mana(27, 100);
    }
    #[test]
    fn target_mana_63() {
        target_mana(63, 200);
    }
    #[test]
    fn player_mana_27() {
        player_mana(27, 100);
    }
    #[test]
    fn player_mana_63() {
        player_mana(63, 200);
    }
    #[test]
    fn combo_points_2() {
        combo_points(2);
    }
    #[test]
    fn combo_points_4() {
        combo_points(4);
    }
}

#[test]
fn quest_line_reader_preserves_signed_order() {
    use wow_ui_sim::lua_api::state::{QuestLogEntry, QuestScenario};
    replay_with_setup(
        |env| {
            env.supply_quest_scenario(QuestScenario {
                entries: vec![
                    QuestLogEntry::new_supplied(80101, "First quest".into(), false),
                    QuestLogEntry::new_supplied(80104, "Second quest".into(), false),
                ],
                ..QuestScenario::default()
            })
            .unwrap();
        },
        include_str!("fixtures/keep_models_76/quest_line.lua"),
    );
}
